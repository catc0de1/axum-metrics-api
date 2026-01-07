use axum::{extract::State, Json};
use crate::{models::Metric, state::AppState};

pub async fn ingest_metric(
  State(state): State<AppState>,
  Json(metric): Json<Metric>,
) -> &'static str {
  let _ = state.metric_tx.send(metric).await;
  "ok"
}
