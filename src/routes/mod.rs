use axum::{routing::post, Router};

use crate::{handlers, state::AppState};

pub fn create_router() -> Router<AppState> {
  Router::new()
    .route("/metrics", post(handlers::ingest_metric))
}
