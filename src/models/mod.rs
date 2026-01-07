use serde::Deserialize;
// use chrono::{DateTime, Utc};

#[derive(Debug, Deserialize)]
pub struct Metric {
  pub service: String,
  pub name: String,
  pub value: f64,
  // pub timestamp: Option<DateTime<Utc>>,
}
