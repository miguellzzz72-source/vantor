use crate::api::state::AppState;
use axum::Router;
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
            components.add_security_scheme(
                "bearer_token",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Vantor API",
        version = "1.0.0",
        description = "ML observability and drift monitoring platform"
    ),
    paths(
        // health
        crate::api::routes::health::route::health_check,
        // auth
        crate::api::routes::auth::route::api_login_handler,
        crate::api::routes::auth::route::api_refresh_token_handler,
        crate::api::routes::auth::route::validate_jwt_token,
        // profile
        crate::api::routes::profile::route::insert_drift_profile,
        crate::api::routes::profile::route::update_drift_profile,
        crate::api::routes::profile::route::get_profile,
        crate::api::routes::profile::route::list_profiles,
        crate::api::routes::profile::route::update_drift_profile_status,
        // drift
        crate::api::routes::drift::route::get_spc_drift,
        crate::api::routes::drift::route::get_psi_drift,
        crate::api::routes::drift::route::get_custom_drift,
        crate::api::routes::drift::route::get_agent_task_metrics,
        crate::api::routes::drift::route::get_agent_workflow_metrics,
        crate::api::routes::drift::route::insert_drift,
        // alerts
        crate::api::routes::alerts::route::drift_alerts,
        crate::api::routes::alerts::route::update_alert_status,
        // users
        crate::api::routes::user::route::create_user,
        crate::api::routes::user::route::get_user,
        crate::api::routes::user::route::list_users,
        crate::api::routes::user::route::update_user,
        crate::api::routes::user::route::delete_user,
        // observability
        crate::api::routes::observability::route::get_observability_metrics,
        // tags
        crate::api::routes::tags::route::get_tags,
        crate::api::routes::tags::route::insert_tags,
        crate::api::routes::tags::route::entity_id_from_tags,
        // trace
        crate::api::routes::trace::route::get_trace_baggage,
        crate::api::routes::trace::route::paginated_traces,
        crate::api::routes::trace::route::get_trace_spans_by_id,
        crate::api::routes::trace::route::get_trace_spans,
        crate::api::routes::trace::route::query_trace_spans_from_tags,
        crate::api::routes::trace::route::trace_metrics,
        crate::api::routes::trace::route::query_spans_from_filters,
        crate::api::routes::trace::route::v1_otel_traces,
        crate::api::routes::trace::route::search_traces,
        // message
        crate::api::routes::message::route::insert_message,
        // agent
        crate::api::routes::agent::route::query_agent_eval_records,
        crate::api::routes::agent::route::query_agent_eval_workflow,
        crate::api::routes::agent::route::get_agent_tasks,
        // dataset
        crate::api::routes::dataset::route::register_dataset,
        crate::api::routes::dataset::route::insert_batch,
        crate::api::routes::dataset::route::query_dataset,
        crate::api::routes::dataset::route::list_datasets_handler,
        crate::api::routes::dataset::route::get_dataset_info,
        crate::api::routes::dataset::route::list_catalogs,
        crate::api::routes::dataset::route::list_schemas,
        crate::api::routes::dataset::route::list_tables,
        crate::api::routes::dataset::route::get_table_detail,
        crate::api::routes::dataset::route::preview_table,
        crate::api::routes::dataset::route::execute_query,
        crate::api::routes::dataset::route::cancel_query,
        crate::api::routes::dataset::route::explain_query,
        // genai
        crate::api::routes::trace::genai::get_token_metrics,
        crate::api::routes::trace::genai::get_operation_breakdown,
        crate::api::routes::trace::genai::get_model_usage,
        crate::api::routes::trace::genai::get_agent_activity,
        crate::api::routes::trace::genai::get_tool_activity,
        crate::api::routes::trace::genai::get_error_breakdown,
        crate::api::routes::trace::genai::get_genai_spans,
        crate::api::routes::trace::genai::get_conversation_spans,
        crate::api::routes::trace::genai::get_agent_dashboard,
        crate::api::routes::trace::genai::get_tool_dashboard,
        crate::api::routes::trace::genai::get_genai_trace_metrics,
        crate::api::routes::trace::genai::get_genai_dashboard,
        // service map
        crate::api::routes::service_map::route::get_service_graph,
        // eval scenarios
        crate::api::routes::eval_scenarios::route::get_eval_scenarios,
        // capabilities
        crate::api::routes::capabilities::route::capabilities,
        // docs
        crate::api::routes::docs::route::list_docs,
        crate::api::routes::docs::route::search_docs,
        crate::api::routes::docs::route::get_doc,
    ),
    components(schemas(
        // vantor_types contracts
        vantor_types::contracts::VantorServerError,
        vantor_types::contracts::VantorResponse,
        vantor_types::contracts::ListProfilesRequest,
        vantor_types::contracts::ListedProfile,
        vantor_types::contracts::GetProfileRequest,
        vantor_types::contracts::ProfileRequest,
        vantor_types::contracts::ProfileStatusRequest,
        vantor_types::contracts::RegisteredProfileResponse,
        vantor_types::contracts::DriftAlertPaginationRequest,
        vantor_types::contracts::DriftAlertPaginationResponse,
        vantor_types::contracts::RecordCursor,
        vantor_types::contracts::UpdateAlertStatus,
        vantor_types::contracts::UpdateAlertResponse,
        vantor_types::contracts::AgentEvalTaskRequest,
        vantor_types::contracts::AgentEvalTaskResponse,
        vantor_types::contracts::EvalRecordPaginationRequest,
        vantor_types::contracts::EvalRecordPaginationResponse,
        vantor_types::contracts::AgentEvalWorkflowPaginationResponse,
        vantor_types::contracts::TagsRequest,
        vantor_types::contracts::InsertTagsRequest,
        vantor_types::contracts::EntityIdTagsRequest,
        vantor_types::contracts::TagsResponse,
        vantor_types::contracts::EntityIdTagsResponse,
        vantor_types::contracts::SpansFromTagsRequest,
        vantor_types::contracts::TraceMetricsRequest,
        vantor_types::contracts::TraceBaggageResponse,
        vantor_types::contracts::TracePaginationResponse,
        vantor_types::contracts::TraceSpansResponse,
        vantor_types::contracts::TraceMetricsResponse,
        vantor_types::contracts::TraceReceivedResponse,
        vantor_types::contracts::TraceCursor,
        vantor_types::trace::query::FilterClause,
        vantor_types::contracts::BinnedMetrics,
        vantor_types::contracts::BinnedMetric,
        vantor_types::contracts::BinnedMetricStats,
        vantor_types::JwtToken,
        vantor_types::trace::sql::TraceFilters,
        vantor_types::psi::BinnedPsiFeatureMetrics,
        vantor_types::spc::SpcDriftFeatures,
        // local server types
        crate::api::routes::health::route::Alive,
        crate::api::routes::auth::schema::Authenticated,
        crate::api::routes::auth::schema::AuthError,
        crate::api::routes::user::schema::CreateUserRequest,
        crate::api::routes::user::schema::UpdateUserRequest,
        crate::api::routes::user::schema::UserResponse,
        crate::api::routes::user::schema::UserListResponse,
        crate::api::routes::user::schema::CreateUserResponse,
        // capabilities
        crate::api::routes::capabilities::route::CapabilitiesResponse,
        crate::api::routes::capabilities::route::FeaturesInfo,
        crate::api::routes::capabilities::route::EndpointsInfo,
        crate::api::routes::capabilities::route::AuthInfo,
        // docs
        crate::api::routes::docs::route::DocListResponse,
        crate::api::routes::docs::route::DocSummary,
        crate::api::routes::docs::route::DocResponse,
        crate::api::routes::docs::route::DocSearchResponse,
        crate::api::routes::docs::route::DocSearchResult,
        // genai
        vantor_types::trace::genai::GenAiMetricsRequest,
        vantor_types::trace::genai::GenAiSpanFilters,
        vantor_types::trace::genai::GenAiTokenBucket,
        vantor_types::trace::genai::GenAiTokenMetricsResponse,
        vantor_types::trace::genai::GenAiOperationBreakdown,
        vantor_types::trace::genai::GenAiOperationBreakdownResponse,
        vantor_types::trace::genai::GenAiModelUsage,
        vantor_types::trace::genai::GenAiModelUsageResponse,
        vantor_types::trace::genai::GenAiAgentActivity,
        vantor_types::trace::genai::GenAiAgentActivityResponse,
        vantor_types::trace::genai::GenAiToolActivity,
        vantor_types::trace::genai::GenAiToolActivityResponse,
        vantor_types::trace::genai::GenAiErrorCount,
        vantor_types::trace::genai::GenAiErrorBreakdownResponse,
        vantor_types::trace::genai::GenAiEvalResult,
        vantor_types::trace::genai::GenAiSpanRecord,
        vantor_types::trace::genai::GenAiSpansResponse,
        vantor_types::trace::TraceId,
        vantor_types::trace::SpanId,
        vantor_types::trace::genai::ModelPricing,
        vantor_types::trace::genai::AgentDashboardRequest,
        vantor_types::trace::genai::AgentMetricBucket,
        vantor_types::trace::genai::ModelCostBreakdown,
        vantor_types::trace::genai::AgentDashboardSummary,
        vantor_types::trace::genai::AgentDashboardResponse,
        vantor_types::trace::genai::ToolDashboardRequest,
        vantor_types::trace::genai::ToolTimeBucket,
        vantor_types::trace::genai::ToolDashboardResponse,
        vantor_types::trace::genai::GenAiTraceMetricsRequest,
        vantor_types::trace::genai::GenAiTraceMetricsResponse,
        vantor_types::trace::genai::GenAiDashboardRequest,
        vantor_types::trace::genai::GenAiDashboardResponse,
        vantor_types::trace::genai::AppliedFilters,
        vantor_types::trace::genai::AvailableFilters,
        vantor_types::trace::genai::DashboardMetadata,
    )),
    tags(
        (name = "health", description = "Health check endpoints"),
        (name = "auth", description = "Authentication endpoints"),
        (name = "drift", description = "Drift detection endpoints"),
        (name = "profile", description = "Drift profile management endpoints"),
        (name = "alerts", description = "Alert management endpoints"),
        (name = "users", description = "User management endpoints"),
        (name = "tags", description = "Tag management endpoints"),
        (name = "traces", description = "Distributed tracing endpoints"),
        (name = "messages", description = "Message ingestion endpoints"),
        (name = "observability", description = "Observability metrics endpoints"),
        (name = "agent", description = "Agent evaluation endpoints"),
        (name = "datasets", description = "Dataset management endpoints"),
        (name = "eval", description = "Evaluation scenario endpoints"),
        (name = "capabilities", description = "Server capabilities and discovery"),
        (name = "docs", description = "Embedded documentation and search"),
        (name = "service_map", description = "Service dependency map endpoints"),
        (name = "genai", description = "GenAI semantics observability endpoints"),
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

pub fn openapi_router() -> Router<Arc<AppState>> {
    SwaggerUi::new("/vantor/api/v1/docs/ui")
        .url("/vantor/api/v1/openapi.json", ApiDoc::openapi())
        .into()
}
