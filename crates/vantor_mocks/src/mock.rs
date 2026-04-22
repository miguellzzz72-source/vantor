// add test logic
use potato_head::mock::LLMTestServer;
use pyo3::prelude::*;
use std::path::PathBuf;
use thiserror::Error;
use tracing::instrument;

#[cfg(feature = "server")]
use vantor_server::{start_server_in_background, stop_server};
#[cfg(feature = "server")]
use vantor_settings::DatabaseSettings;
#[cfg(feature = "server")]
use vantor_tonic::GrpcClient;
#[cfg(feature = "server")]
use sqlx::postgres::PgPoolOptions;
#[cfg(feature = "server")]
use std::net::TcpListener as StdTcpListener;
#[cfg(feature = "server")]
use std::sync::Arc;
#[cfg(feature = "server")]
use std::thread::sleep;
#[cfg(feature = "server")]
use std::time::Duration;
#[cfg(feature = "server")]
use tokio::{runtime::Runtime, sync::Mutex, task::JoinHandle};
#[cfg(feature = "server")]
use tracing::debug;

#[derive(Error, Debug)]
pub enum TestServerError {
    #[error("Failed to find port")]
    PortError,

    #[error("Failed to start server")]
    StartServerError,

    #[error("Server feature not enabled")]
    FeatureNotEnabled,

    #[error("{0}")]
    RuntimeError(String),
}

impl From<TestServerError> for PyErr {
    fn from(err: TestServerError) -> PyErr {
        pyo3::exceptions::PyRuntimeError::new_err(err.to_string())
    }
}

impl From<PyErr> for TestServerError {
    fn from(err: PyErr) -> TestServerError {
        TestServerError::RuntimeError(err.to_string())
    }
}

#[pyclass(skip_from_py_object)]
#[allow(dead_code)]
pub struct VantorTestServer {
    #[cfg(feature = "server")]
    handle: Arc<Mutex<Option<JoinHandle<()>>>>,
    #[cfg(feature = "server")]
    runtime: Arc<Runtime>,
    openai_server: Option<LLMTestServer>,
    cleanup: bool,
    base_path: Option<PathBuf>,
    rabbit_mq: bool,
    kafka: bool,
    openai: bool,
}

impl VantorTestServer {
    #[cfg(feature = "server")]
    fn storage_dir(&self) -> PathBuf {
        self.base_path
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap().join("vantor_storage"))
    }

    #[cfg(feature = "server")]
    async fn cleanup_database(&self) -> Result<(), TestServerError> {
        let database_settings = DatabaseSettings::default();
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(&database_settings.connection_uri)
            .await
            .map_err(|e| {
                TestServerError::RuntimeError(format!("Failed to connect to database: {e}"))
            })?;

        sqlx::raw_sql(
            r#"
            DO $$
            BEGIN
                IF to_regclass('vantor.agent_eval_task') IS NOT NULL THEN
                    TRUNCATE TABLE
                        vantor.agent_eval_task,
                        vantor.agent_eval_workflow,
                        vantor.agent_eval_record,
                        vantor.trace_entities,
                        vantor.trace_baggage,
                        vantor.tags,
                        vantor.drift_alert,
                        vantor.spc_drift,
                        vantor.observability_metric,
                        vantor.custom_drift,
                        vantor.psi_drift,
                        vantor.drift_profile,
                        vantor.drift_entities,
                        vantor.user
                    RESTART IDENTITY CASCADE;
                END IF;
            END $$;
            "#,
        )
        .execute(&pool)
        .await
        .map_err(|e| TestServerError::RuntimeError(format!("Failed to cleanup database: {e}")))?;

        pool.close().await;
        Ok(())
    }
}

#[pymethods]
impl VantorTestServer {
    #[new]
    #[pyo3(signature = (cleanup = true, rabbit_mq = false, kafka = false, openai = false, base_path = None))]
    fn new(
        cleanup: bool,
        rabbit_mq: bool,
        kafka: bool,
        openai: bool,
        base_path: Option<PathBuf>,
    ) -> Self {
        VantorTestServer {
            #[cfg(feature = "server")]
            handle: Arc::new(Mutex::new(None)),
            #[cfg(feature = "server")]
            runtime: Arc::new(Runtime::new().unwrap()),
            openai_server: None,
            cleanup,
            base_path,
            rabbit_mq,
            kafka,
            openai,
        }
    }

    #[cfg(feature = "server")]
    pub fn set_env_vars_for_client(
        &self,
        http_port: u16,
        grpc_port: u16,
    ) -> Result<(), TestServerError> {
        unsafe {
            std::env::set_var(
                "VANTOR_SERVER_URI",
                format!("http://localhost:{http_port}"),
            );
            std::env::set_var("VANTOR_GRPC_URI", format!("http://localhost:{grpc_port}"));
            std::env::set_var("APP_ENV", "dev_client");
        }
        Ok(())
    }

    #[instrument(name = "start_mock_server", skip_all)]
    fn start_server(&mut self) -> Result<(), TestServerError> {
        #[cfg(feature = "server")]
        {
            println!("Starting Vantor Server...");
            self.cleanup()?;

            // set server env vars
            unsafe {
                std::env::set_var("APP_ENV", "dev_server");
                // Ensure fast trace flushing for tests (override production defaults
                // of 30s/15s which are too slow for integration tests that sleep 5s)
                std::env::set_var("TRACE_STALE_THRESHOLD_SECONDS", "1");
                std::env::set_var("TRACE_FLUSH_INTERVAL_SECONDS", "1");
                std::env::set_var("VANTOR_TRACE_FLUSH_INTERVAL_SECS", "1");
                // Pin storage to a test-owned absolute path so each fixture can
                // isolate Delta tables while still sharing Docker backends.
                let storage_path = self.storage_dir();
                std::env::set_var("VANTOR_STORAGE_URI", storage_path.to_str().unwrap());
            }

            if self.rabbit_mq {
                unsafe {
                    std::env::set_var("RABBITMQ_ADDR", "amqp://guest:guest@127.0.0.1:5672/%2f");
                }
            }

            if self.kafka {
                unsafe {
                    std::env::set_var("KAFKA_BROKERS", "localhost:9092");
                }
            }

            if self.openai {
                let mut server = LLMTestServer::new();
                server.start_server().unwrap();
                self.openai_server = Some(server);

                println!("Started OpenAI Test Server");
                // print env vars for OpenAI
                println!(
                    "OpenAI API Key: {}",
                    std::env::var("OPENAI_API_KEY").unwrap_or_else(|_| "Not set".to_string())
                );
                println!(
                    "OpenAI API URL: {}",
                    std::env::var("OPENAI_API_URL").unwrap_or_else(|_| "Not set".to_string())
                );
            }

            let handle = self.handle.clone();
            let runtime = self.runtime.clone();

            let http_port = (3000..3010)
                .find(|port| StdTcpListener::bind(("127.0.0.1", *port)).is_ok())
                .ok_or(TestServerError::PortError)?;

            let grpc_port = (50051..50061)
                .find(|port| StdTcpListener::bind(("127.0.0.1", *port)).is_ok())
                .ok_or(TestServerError::PortError)?;

            debug!("Found ports - HTTP: {}, gRPC: {}", http_port, grpc_port);

            unsafe {
                std::env::set_var("VANTOR_SERVER_PORT", http_port.to_string());
                std::env::set_var("VANTOR_GRPC_PORT", grpc_port.to_string());
            }

            runtime.spawn(async move {
                let server_handle = start_server_in_background();
                *handle.lock().await = server_handle.lock().await.take();
            });

            let client = reqwest::blocking::Client::new();
            let runtime_clone = self.runtime.clone();
            let mut attempts = 0;
            let max_attempts = 50; // Increased timeout

            while attempts < max_attempts {
                println!(
                    "🔍 Checking servers (attempt {}/{}): HTTP:{}, gRPC:{}",
                    attempts + 1,
                    max_attempts,
                    http_port,
                    grpc_port
                );

                // Check HTTP health
                let http_ready = client
                    .get(format!("http://localhost:{http_port}/vantor/healthcheck"))
                    .timeout(Duration::from_secs(2))
                    .send()
                    .map(|r| r.status().is_success())
                    .unwrap_or(false);

                // Check gRPC health using standard health service
                let grpc_ready = runtime_clone.block_on(async {
                    let config = vantor_client::GrpcConfig::new(
                        Some(format!("http://127.0.0.1:{grpc_port}")),
                        Some("guest".to_string()),
                        Some("guest".to_string()),
                        None,
                        None,
                        None,
                        None,
                        None,
                    );

                    // Use the health check method
                    match GrpcClient::new(config).await {
                        Ok(client) => client.health_check().await.unwrap_or(false),
                        Err(_) => false,
                    }
                });

                if http_ready && grpc_ready {
                    self.set_env_vars_for_client(http_port, grpc_port)?;
                    println!(
                        "✅ Both servers ready! HTTP:{}, gRPC:{}",
                        http_port, grpc_port
                    );
                    return Ok(());
                }

                println!(
                    "  ⏳ HTTP: {}, gRPC: {}",
                    if http_ready { "✓" } else { "✗" },
                    if grpc_ready { "✓" } else { "✗" }
                );

                attempts += 1;
                sleep(Duration::from_millis(100 + (attempts * 20)));
            }

            Err(TestServerError::StartServerError)
        }
        #[cfg(not(feature = "server"))]
        {
            Err(TestServerError::FeatureNotEnabled)
        }
    }

    fn stop_server(&mut self) -> Result<(), TestServerError> {
        #[cfg(feature = "server")]
        {
            let handle = self.handle.clone();
            let runtime = self.runtime.clone();
            // Block until the server has fully stopped before touching the
            // filesystem. Using spawn+fire-and-forget here causes a race where
            // cleanup() deletes vantor_storage while the server's Delta Lake
            // writer is still flushing, which leads to concurrent-writer
            // corruption when the next test spins up a fresh server on the
            // same path.
            runtime.block_on(async move {
                stop_server(handle).await;
            });

            if self.openai {
                debug!("Stopping OpenAI Test Server...");
                if let Some(server) = &mut self.openai_server {
                    server.stop_server().unwrap();
                }
                debug!("OpenAI Test Server stopped");
            }

            if self.cleanup {
                self.cleanup()?;
            }

            Ok(())
        }
        #[cfg(not(feature = "server"))]
        {
            Err(TestServerError::FeatureNotEnabled)
        }
    }

    pub fn remove_env_vars_for_client(&self) -> PyResult<()> {
        unsafe {
            std::env::remove_var("APP_ENV");
            std::env::remove_var("VANTOR_SERVER_URI");
            std::env::remove_var("VANTOR_SERVER_PORT");
            std::env::remove_var("VANTOR_GRPC_URI");
            std::env::remove_var("VANTOR_STORAGE_URI");
            std::env::remove_var("KAFKA_BROKERS");
            std::env::remove_var("RABBITMQ_ADDR");
        }
        Ok(())
    }

    fn cleanup(&self) -> PyResult<()> {
        // unset env vars
        self.remove_env_vars_for_client()?;

        #[cfg(feature = "server")]
        {
            let storage_dir = self.storage_dir();

            self.runtime
                .block_on(self.cleanup_database())
                .map_err(PyErr::from)?;

            if storage_dir.exists() {
                std::fs::remove_dir_all(&storage_dir).map_err(|e| {
                    PyErr::from(TestServerError::RuntimeError(format!(
                        "Failed to remove storage dir {}: {e}",
                        storage_dir.display()
                    )))
                })?;
            }
        }

        Ok(())
    }

    fn __enter__(mut self_: PyRefMut<Self>) -> Result<PyRefMut<Self>, TestServerError> {
        self_.start_server()?;
        Ok(self_)
    }

    fn __exit__(
        &mut self,
        _exc_type: Py<PyAny>,
        _exc_value: Py<PyAny>,
        _traceback: Py<PyAny>,
    ) -> Result<(), TestServerError> {
        self.stop_server()
    }
}
