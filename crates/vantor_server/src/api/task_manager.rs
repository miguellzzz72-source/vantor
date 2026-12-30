use std::future::Future;
use std::time::Duration;
use tokio::sync::{Mutex, watch};
use tokio::task::JoinSet;
use tokio::time::timeout;
use tracing::warn;

pub struct TaskManager {
    tasks: Mutex<JoinSet<()>>,
    shutdown_tx: watch::Sender<()>,
}

impl TaskManager {
    pub fn new() -> Self {
        let (shutdown_tx, _) = watch::channel(());
        Self {
            tasks: Mutex::new(JoinSet::new()),
            shutdown_tx,
        }
    }

    pub fn get_shutdown_receiver(&self) -> watch::Receiver<()> {
        self.shutdown_tx.subscribe()
    }

    pub fn spawn<F>(&mut self, future: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.tasks.get_mut().spawn(future);
    }

    pub async fn shutdown(&self) {
        let mut tasks = self.tasks.lock().await;
        let _ = self.shutdown_tx.send(());
        let drain = async {
            while let Some(result) = tasks.join_next().await {
                if let Err(error) = result {
                    warn!(%error, "Background worker exited unexpectedly");
                }
            }
        };
        if timeout(Duration::from_secs(5), drain).await.is_err() {
            warn!(
                remaining = tasks.len(),
                "Stopping workers after drain timeout"
            );
            tasks.shutdown().await;
        }
    }
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn shutdown_returns_as_soon_as_workers_finish() {
        let mut manager = TaskManager::new();
        let mut shutdown = manager.get_shutdown_receiver();
        let (done, finished) = tokio::sync::oneshot::channel();
        manager.spawn(async move {
            shutdown.changed().await.unwrap();
            done.send(()).unwrap();
        });
        timeout(Duration::from_secs(2), manager.shutdown())
            .await
            .unwrap();
        finished.await.unwrap();
    }
}
