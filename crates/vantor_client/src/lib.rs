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
pub use vantor_settings::{HttpConfig, grpc::GrpcConfig};
pub use vantor_types::dataset::{
    fingerprint_from_json_schema, inject_system_columns, json_schema_to_arrow,
};
pub use vantor_types::{
    AgentActivityQuery, AgentBucketRow, AgentDashboardRequest, AgentDashboardResponse,
    AgentDashboardSummary, AgentEvalTaskRequest, AgentEvalTaskResponse,
    AgentEvalWorkflowPaginationResponse, AgentEvalWorkflowResult, AgentMetricBucket,
    AlertCondition, AlertDispatchType, AlertThreshold, Attribute, BinnedMetric, BinnedMetricStats,
    BinnedMetrics, ConsoleDispatchConfig, ConversationQuery, CustomMetricRecord, DataType, Doane,
    DocumentMedia, DriftAlertPaginationRequest, DriftAlertPaginationResponse, DriftProfile,
    DriftRequest, DriftType, EntityIdTagsRequest, EntityIdTagsResponse, EntityType,
    EqualWidthBinning, EvalMedia, EvalMediaKind, EvalMediaSource, EvalRecord,
    EvalRecordPaginationRequest, EvalRecordPaginationResponse, EvalTaskResult, Feature, FeatureMap,
    Features, FilterClause, FreedmanDiaconis, GEN_AI_AGENT_ID, GEN_AI_AGENT_NAME,
    GEN_AI_CONVERSATION_ID, GEN_AI_EMBEDDINGS_DIMENSION_COUNT, GEN_AI_ERROR_TYPE,
    GEN_AI_OPERATION_NAME, GEN_AI_OUTPUT_TYPE, GEN_AI_PROMPT_NAME, GEN_AI_PROVIDER_NAME,
    GEN_AI_REQUEST_ENCODING_FORMATS, GEN_AI_REQUEST_MAX_TOKENS, GEN_AI_REQUEST_MODEL,
    GEN_AI_REQUEST_STREAM, GEN_AI_REQUEST_TEMPERATURE, GEN_AI_REQUEST_TOP_K, GEN_AI_REQUEST_TOP_P,
    GEN_AI_RESPONSE_FINISH_REASONS, GEN_AI_RESPONSE_ID, GEN_AI_RESPONSE_MODEL,
    GEN_AI_RESPONSE_TIME_TO_FIRST_CHUNK, GEN_AI_RETRIEVAL_DOCUMENTS, GEN_AI_RETRIEVAL_QUERY_TEXT,
    GEN_AI_TOOL_CALL_ARGUMENTS, GEN_AI_TOOL_CALL_ID, GEN_AI_TOOL_CALL_RESULT,
    GEN_AI_TOOL_DESCRIPTION, GEN_AI_TOOL_NAME, GEN_AI_TOOL_TYPE,
    GEN_AI_USAGE_CACHE_CREATION_INPUT_TOKENS, GEN_AI_USAGE_CACHE_READ_INPUT_TOKENS,
    GEN_AI_USAGE_INPUT_TOKENS, GEN_AI_USAGE_OUTPUT_TOKENS, GEN_AI_USAGE_REASONING_OUTPUT_TOKENS,
    GEN_AI_WORKFLOW_NAME, GenAiAgentActivity, GenAiAgentActivityResponse, GenAiDashboardRequest,
    GenAiDashboardResponse, GenAiErrorBreakdownResponse, GenAiErrorCount, GenAiEvalResult,
    GenAiMetricsRequest, GenAiModelUsage, GenAiModelUsageResponse, GenAiOperationBreakdown,
    GenAiOperationBreakdownResponse, GenAiSpanFilters, GenAiSpanRecord, GenAiSpansResponse,
    GenAiTokenBucket, GenAiTokenMetricsResponse, GenAiToolActivity, GenAiToolActivityResponse,
    GenAiTraceMetricsRequest, GenAiTraceMetricsResponse, GetProfileRequest, ImageMedia,
    LatencyMetrics, ListProfilesRequest, ListedProfile, Manual, Metric, Metrics,
    ModelCostBreakdown, ModelPricing, OPENAI_API_TYPE, OPENAI_SERVICE_TIER, ObservabilityMetrics,
    OpsGenieDispatchConfig, ProfileRequest, ProfileStatusRequest, PsiRecord, QuantileBinning,
    RecordType, RegisteredProfileResponse, Rice, RouteMetrics, VANTOR_ENTITY, VANTOR_TAG_PREFIX,
    Scott, VantorResponse, VantorServerError, ServerRecord, ServerRecords, SlackDispatchConfig,
    SpanEvent, SpanLink, SpcRecord, SquareRoot, Sturges, TagRecord, TagsResponse, TerrellScott,
    TimeInterval, ToolDashboardRequest, ToolDashboardResponse, ToolTimeBucket, TraceBaggageRecord,
    TraceBaggageResponse, TraceFacetDimension, TraceFacetsResponse, TraceMetricsRequest,
    TraceMetricsResponse, TracePaginationResponse, TraceRecord, TraceRequest, TraceSpanRecord,
    TraceSpansResponse, UpdateAlertResponse, UpdateAlertStatus, VersionRequest,
    agent::{
        AgentAlertConfig, AgentAssertion, AgentAssertionTask, AgentEvalConfig, AgentEvalProfile,
        AggregationType, AssertionResult, AssertionResults, AssertionTask, AttributeFilterTask,
        ComparisonOperator, EvalResultSet, EvalScenario, EvalSet, EvaluationTaskType, LLMJudgeTask,
        MultiResponseMode, SpanFilter, SpanStatus, TasksFile, TokenUsage, ToolCall, TraceAssertion,
        TraceAssertionTask, utils::AssertionTasks,
    },
    alert::{Alert, Alerts, CompressionType},
    create_feature_map,
    cron::*,
    custom::{CustomDriftProfile, CustomMetric, CustomMetricAlertConfig, CustomMetricDriftConfig},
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
};

pub use crate::http::{PyVantorClient, VantorClient};

pub use vantor_drift::{
    psi::PsiMonitor,
    spc::{SpcDriftMap, SpcFeatureDrift, SpcMonitor, generate_alerts},
    utils::CategoricalFeatureHelpers,
};
pub use vantor_events::error::PyEventError;
pub use vantor_events::producer::{
    kafka::KafkaConfig, mock::MockConfig, rabbitmq::RabbitMQConfig, redis::RedisConfig,
};
pub use vantor_events::queue::bus::{Flushable, TaskState};
pub use vantor_events::queue::{
    QueueBus, VantorQueue, agent::EvalRecordQueue, custom::CustomMetricFeatureQueue,
    psi::PsiFeatureQueue, spc::SpcFeatureQueue,
};

pub use vantor_observability::Observer;
pub use vantor_profile::{
    CharStats, DataProfile, Distinct, FeatureProfile, Histogram, NumProfiler, NumericStats,
    Quantiles, StringProfiler, StringStats, WordStats, compute_feature_correlations,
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
    GrpcSpanExporter, HttpSpanExporter, StdoutSpanExporter, TestSpanExporter,
    processor::BatchConfig,
};
pub use vantor_tracing::resource::VantorResourceConfig;
pub use vantor_tracing::tracer::*;
pub use vantor_tracing::utils::{
    FunctionType, OtelExportConfig, OtelProtocol, SpanKind, get_current_active_span,
    get_function_type,
};

pub mod potato_head {
    pub use ::potato_head::prelude;
}
