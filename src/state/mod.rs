use tokio::sync::mpsc;

use crate::models::Metric;

#[derive(Clone)]
pub struct AppState {
  pub metric_tx: mpsc::Sender<Metric>,
}

impl AppState {
  pub fn new() -> Self {
    let (tx, mut rx) = mpsc::channel::<Metric>(10_000);

    tokio::spawn(async move {
      while let Some(metric) = rx.recv().await {
        tracing::info!(
          service = %metric.service,
          metric = %metric.name,
          value = metric.value,
          "metric received"
        );
      }
    });

    Self { metric_tx: tx }
  }
}
