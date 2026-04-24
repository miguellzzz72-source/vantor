pub mod data_utils;
pub mod dataset;
pub mod drifter;
pub mod error;
pub mod http;
pub mod profiler;

pub use dataset::client::DatasetProducer;
pub use dataset::config::{TableConfig, WriteConfig};
pub use dataset::error::DatasetClientError;
pub use dataset::query_result::QueryResult;
pub use dataset::reader::DatasetClient;
pub use drifter::vantor::PyDrifter;
pub use profiler::vantor::DataProfiler;
pub use vantor_settings::{grpc::GrpcConfig, HttpConfig};
pub use vantor_types::dataset::{
    fingerprint_from_json_schema, inject_system_columns, json_schema_to_arrow,
};
pub use vantor_types::{
    agent::{
        utils::AssertionTasks, AgentAlertConfig, AgentAssertion, AgentAssertionTask,
        AgentEvalConfig, AgentEvalProfile, AggregationType, AssertionResult, AssertionResults,
        AssertionTask, AttributeFilterTask, ComparisonOperator, EvalResultSet, EvalScenario,
        EvalSet, EvaluationTaskType, LLMJudgeTask, MultiResponseMode, SpanFilter, SpanStatus,
        TasksFile, TokenUsage, ToolCall, TraceAssertion, TraceAssertionTask,
    },
    alert::{Alert, Alerts, CompressionType},
    create_feature_map,
    cron::*,
    custom::{CustomDriftProfile, CustomMetric, CustomMetricAlertConfig, CustomMetricDriftConfig},
    genai::*,
    is_pydantic_basemodel,
    psi::{
        Bin, BinnedPsiFeatureMetrics, BinnedPsiMetric, PsiAlertConfig, PsiChiSquareThreshold,
        PsiDriftConfig, PsiDriftMap, PsiDriftProfile, PsiFeatureDriftProfile, PsiFixedThreshold,
        PsiNormalThreshold,
    },
    spc::{
        AlertZone, SpcAlert, SpcAlertConfig, SpcAlertRule, SpcAlertType, SpcDriftConfig,
        SpcDriftFeature, SpcDriftFeatures, SpcDriftProfile, SpcFeatureAlert, SpcFeatureAlerts,
        SpcFeatureDriftProfile,
    },
    sql::{TraceFilters, TraceListItem, TraceMetricBucket, TraceSpan},
    AgentEvalTaskRequest, AgentEvalTaskResponse, AgentEvalWorkflowPaginationResponse,
    AgentEvalWorkflowResult, AlertCondition, AlertDispatchType, AlertThreshold, Attribute,
    BinnedMetric, BinnedMetricStats, BinnedMetrics, ConsoleDispatchConfig, CustomMetricRecord,
    DataType, Doane, DriftAlertPaginationRequest, DriftAlertPaginationResponse, DriftProfile,
    DriftRequest, DriftType, EntityIdTagsRequest, EntityIdTagsResponse, EntityType,
    EqualWidthBinning, EvalRecord, EvalRecordPaginationRequest, EvalRecordPaginationResponse,
    EvalTaskResult, Feature, FeatureMap, Features, FreedmanDiaconis, GetProfileRequest,
    LatencyMetrics, Manual, Metric, Metrics, ObservabilityMetrics, OpsGenieDispatchConfig,
    ProfileRequest, ProfileStatusRequest, PsiRecord, QuantileBinning, RecordType,
    RegisteredProfileResponse, Rice, RouteMetrics, Scott, VantorResponse, VantorServerError,
    ServerRecord, ServerRecords, SlackDispatchConfig, SpanEvent, SpanLink, SpcRecord, SquareRoot,
    Sturges, TagRecord, TagsResponse, TerrellScott, TimeInterval, TraceBaggageRecord,
    TraceBaggageResponse, TraceMetricsRequest, TraceMetricsResponse, TracePaginationResponse,
    TraceRecord, TraceRequest, TraceSpanRecord, TraceSpansResponse, UpdateAlertResponse,
    UpdateAlertStatus, VersionRequest, VANTOR_ENTITY, VANTOR_TAG_PREFIX,
};

pub use crate::http::{PyVantorClient, VantorClient};

pub use vantor_drift::{
    psi::PsiMonitor,
    spc::{generate_alerts, SpcDriftMap, SpcFeatureDrift, SpcMonitor},
    utils::CategoricalFeatureHelpers,
};
pub use vantor_events::error::PyEventError;
pub use vantor_events::producer::{
    kafka::KafkaConfig, mock::MockConfig, rabbitmq::RabbitMQConfig, redis::RedisConfig,
};
pub use vantor_events::queue::bus::{Flushable, TaskState};
pub use vantor_events::queue::{
    agent::EvalRecordQueue, custom::CustomMetricFeatureQueue, psi::PsiFeatureQueue,
    spc::SpcFeatureQueue, QueueBus, VantorQueue,
};

pub use vantor_observability::Observer;
pub use vantor_profile::{
    compute_feature_correlations, CharStats, DataProfile, Distinct, FeatureProfile, Histogram,
    NumProfiler, NumericStats, Quantiles, StringProfiler, StringStats, WordStats,
};

// exposing errors
pub use vantor_drift::error::DriftError;
pub use vantor_events::error::EventError;
pub use vantor_http::error::ClientError;
pub use vantor_profile::error::DataProfileError;
pub use vantor_types::error::{ContractError, ProfileError, RecordError, TypeError, UtilError};

pub use vantor_dataframe::{extract_trace_id, infer_schema, normalize_endpoint};
pub use vantor_evaluate::{
    agent::EvalDataset,
    error::EvaluationError,
    evaluate::scenario_results::{
        EvalMetrics, ScenarioComparisonResults, ScenarioDelta, ScenarioEvalResults, ScenarioResult,
        TaskSummary,
    },
    evaluate::types::{
        AlignedEvalResult, ComparisonResults, EvalResults, EvaluationConfig, MissingTask,
        TaskComparison, WorkflowComparison,
    },
    runner::EvalRunner,
    scenario::EvalScenarios,
    tasks::agent::execute_agent_assertion_tasks,
    tasks::trace::execute_trace_assertion_tasks,
};
pub use vantor_tracing::error::TraceError;
pub use vantor_tracing::exporter::{
    processor::BatchConfig, GrpcSpanExporter, HttpSpanExporter, StdoutSpanExporter,
    TestSpanExporter,
};
pub use vantor_tracing::tracer::*;
pub use vantor_tracing::utils::{
    get_current_active_span, get_function_type, FunctionType, OtelExportConfig, OtelProtocol,
    SpanKind,
};

pub mod potato_head {
    pub use ::potato_head::prelude;
}
