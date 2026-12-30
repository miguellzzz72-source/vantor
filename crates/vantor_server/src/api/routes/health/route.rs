use crate::api::state::AppState;
use anyhow::Result;
use axum::Json;
use axum::response::IntoResponse;
use axum::{Router, routing::get};
/// file containing schema for health module
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Serialize, Deserialize, utoipa::ToSchema)]
pub struct Alive {
    pub alive: bool,
    pub version: String,
}

impl Default for Alive {
    fn default() -> Self {
        Self {
            alive: true,
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

// Implement IntoResponse for Alive
impl IntoResponse for Alive {
    fn into_response(self) -> axum::response::Response {
        Json(self).into_response()
    }
}

#[utoipa::path(
    get,
    path = "/vantor/healthcheck",
    responses(
        (status = 200, description = "Server is healthy", body = Alive),
    ),
    tag = "health"
)]
pub async fn health_check() -> Alive {
    Alive::default()
}

pub async fn get_health_router(prefix: &str) -> Result<Router<Arc<AppState>>> {
    super::super::build_routes("health", || {
        Router::new().route(&format!("{prefix}/healthcheck"), get(health_check))
    })
}
