use crate::api::state::AppState;

use anyhow::{Context, Result};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use vantor_sql::sql::traits::TagSqlLogic;
use vantor_sql::PostgresClient;
use vantor_types::{
    contracts::VantorServerError, EntityIdTagsResponse, InsertTagsRequest, VantorResponse,
    TagsResponse,
};
use vantor_types::{EntityIdTagsRequest, TagsRequest};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use tracing::{debug, error, instrument};

#[utoipa::path(
    get,
    path = "/vantor/tags",
    params(TagsRequest),
    responses(
        (status = 200, description = "Tags for entity", body = TagsResponse),
        (status = 500, description = "Internal server error", body = VantorServerError),
    ),
    tag = "tags",
    security(("bearer_token" = []))
)]
#[instrument(skip_all)]
pub async fn get_tags(
    State(data): State<Arc<AppState>>,
    Query(params): Query<TagsRequest>,
) -> Result<Json<TagsResponse>, (StatusCode, Json<VantorServerError>)> {
    if params.entity_id.len() > 200 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(VantorServerError {
                error: "Query parameter exceeds 200 character limit".to_string(),
                code: "BAD_REQUEST".to_string(),
                suggested_action: None,
                retry: Some(false),
            }),
        ));
    }

    let tags = PostgresClient::get_tags(&data.db_pool, &params.entity_type, &params.entity_id)
        .await
        .map_err(|e| {
            error!("Failed to query tags: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(VantorServerError::query_tags_error(e)),
            )
        })?;

    Ok(Json(TagsResponse { tags }))
}

#[utoipa::path(
    post,
    path = "/vantor/tags",
    request_body = InsertTagsRequest,
    responses(
        (status = 200, description = "Tags inserted", body = VantorResponse),
        (status = 500, description = "Internal server error", body = VantorServerError),
    ),
    tag = "tags",
    security(("bearer_token" = []))
)]
#[instrument(skip_all)]
pub async fn insert_tags(
    State(data): State<Arc<AppState>>,
    Json(body): Json<InsertTagsRequest>,
) -> Result<Json<VantorResponse>, (StatusCode, Json<VantorServerError>)> {
    let tags = PostgresClient::insert_tag_batch(&data.db_pool, &body.tags)
        .await
        .map_err(|e| {
            error!("Failed to insert tags: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(VantorServerError::insert_tags_error(e)),
            )
        })?;

    Ok(Json(VantorResponse {
        status: "success".to_string(),
        message: format!("Inserted {} tags", tags.rows_affected()),
    }))
}

#[utoipa::path(
    post,
    path = "/vantor/tags/entity",
    request_body = EntityIdTagsRequest,
    responses(
        (status = 200, description = "Entity IDs matching tags", body = EntityIdTagsResponse),
        (status = 500, description = "Internal server error", body = VantorServerError),
    ),
    tag = "tags",
    security(("bearer_token" = []))
)]
#[instrument(skip_all)]
pub async fn entity_id_from_tags(
    State(data): State<Arc<AppState>>,
    Json(body): Json<EntityIdTagsRequest>,
) -> Result<Json<EntityIdTagsResponse>, (StatusCode, Json<VantorServerError>)> {
    debug!("Params: {:?}", body);
    let entity_id = PostgresClient::get_entity_id_by_tags(
        &data.db_pool,
        &body.entity_type,
        &body.tags,
        body.match_all,
    )
    .await
    .map_err(|e| {
        error!("Failed to get entity IDs by tags: {:?}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(VantorServerError::get_entity_id_by_tags_error(e)),
        )
    })?;

    Ok(Json(EntityIdTagsResponse { entity_id }))
}

#[instrument(skip_all)]
pub async fn get_tag_router(prefix: &str) -> Result<Router<Arc<AppState>>> {
    let result = catch_unwind(AssertUnwindSafe(|| {
        Router::new()
            .route(&format!("{prefix}/tags"), get(get_tags).post(insert_tags))
            .route(&format!("{prefix}/tags/entity"), post(entity_id_from_tags))
    }));

    match result {
        Ok(router) => Ok(router),
        Err(_) => {
            // panic
            Err(anyhow::anyhow!("Failed to create tag router"))
                .context("Panic occurred while creating the router")
        }
    }
}
