use super::{
    EvalScenarioService, GenAiSpanService, TraceCommitAnchor, TraceDispatchService,
    TraceSpanService, TraceSummaryService, VantorServerConfig, VantorSetupComponents,
};
use anyhow::{Context, Result as AnyhowResult};
use std::sync::Arc;
use tracing::{info, instrument};
use vantor_dataframe::parquet::tracing::service::init_trace_span_service;

pub(super) struct TraceServices {
    pub(super) trace_service: Arc<TraceSpanService>,
    pub(super) trace_summary_service: Arc<TraceSummaryService>,
    pub(super) trace_dispatch_service: Arc<TraceDispatchService>,
    pub(super) genai_service: Arc<GenAiSpanService>,
    pub(super) commit_rx: tokio::sync::mpsc::Receiver<Vec<TraceCommitAnchor>>,
}
impl VantorSetupComponents {
    #[instrument(skip_all)]
    pub(super) async fn start_trace_services(
        config: &Arc<VantorServerConfig>,
    ) -> AnyhowResult<TraceServices> {
        let compaction_hours = config.storage_settings.trace_compaction_interval_hours;
        let flush_secs = config.storage_settings.trace_flush_interval_secs;
        let refresh_secs = config.storage_settings.trace_refresh_interval_secs;

        let retention_days = Some(config.database_settings.trace_retention_period as u32);
        let (commit_tx, commit_rx) = tokio::sync::mpsc::channel::<Vec<TraceCommitAnchor>>(1024);
        let trace_service = init_trace_span_service(
            &config.storage_settings,
            compaction_hours,
            Some(flush_secs),
            retention_days,
            refresh_secs,
            Some(commit_tx),
        )
        .await
        .context("❌ Failed to initialize TraceSpanService")?;

        let trace_summary_service = Arc::new(
            TraceSummaryService::new(
                &trace_service.object_store,
                compaction_hours,
                trace_service.ctx.clone(),
                trace_service.catalog.clone(),
                refresh_secs,
            )
            .await
            .context("❌ Failed to initialize TraceSummaryService")?,
        );
        vantor_sql::sql::aggregator::init_trace_summary_service(trace_summary_service.clone())
            .context("❌ Failed to register TraceSummaryService")?;

        let trace_dispatch_service = Arc::new(
            TraceDispatchService::new(
                &trace_service.object_store,
                trace_service.ctx.clone(),
                trace_service.catalog.clone(),
            )
            .await
            .context("❌ Failed to initialize TraceDispatchService")?,
        );
        let genai_service = Arc::new(
            GenAiSpanService::new(
                &trace_service.object_store,
                compaction_hours,
                trace_service.ctx.clone(),
                trace_service.catalog.clone(),
                refresh_secs,
                retention_days,
            )
            .await
            .context("❌ Failed to initialize GenAiSpanService")?,
        );
        trace_service.register_genai_tx(genai_service.engine_tx.clone());
        info!("✅ Started GenAiSpanService");

        Ok(TraceServices {
            trace_service,
            trace_summary_service,
            trace_dispatch_service,
            genai_service,
            commit_rx,
        })
    }
    #[instrument(skip_all)]
    pub(super) async fn start_eval_scenario_service(
        config: &Arc<VantorServerConfig>,
    ) -> AnyhowResult<Arc<EvalScenarioService>> {
        let service = EvalScenarioService::new(&config.storage_settings)
            .await
            .context("❌ Failed to initialize EvalScenarioService")?;
        info!("✅ Started EvalScenarioService");
        Ok(Arc::new(service))
    }
}
