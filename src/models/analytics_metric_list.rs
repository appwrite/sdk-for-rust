//! AnalyticsMetricList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// AnalyticsMetricList
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AnalyticsMetricList {
    /// Total number of metric rows returned.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// Metric rows: one per time bucket, one per dimension value, or a single row
    /// for the flat aggregate.
    #[serde(rename = "metrics")]
    #[serde(default = "default_metrics")]
    pub metrics: Vec<crate::models::AnalyticsMetric>,
    /// Start of the window read, in ISO 8601. Later than requested when the range
    /// reached past the plan's data retention.
    #[serde(rename = "startAt")]
    #[serde(default = "default_start_at")]
    pub start_at: String,
    /// End of the window read, in ISO 8601.
    #[serde(rename = "endAt")]
    #[serde(default = "default_end_at")]
    pub end_at: String,
}

fn default_total() -> i64 {
    0
}

fn default_metrics() -> Vec<crate::models::AnalyticsMetric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_start_at() -> String {
    "".to_string()
}

fn default_end_at() -> String {
    "".to_string()
}

impl AnalyticsMetricList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get metrics
    pub fn metrics(&self) -> &Vec<crate::models::AnalyticsMetric> {
        &self.metrics
    }

    /// Get start_at
    pub fn start_at(&self) -> &String {
        &self.start_at
    }

    /// Get end_at
    pub fn end_at(&self) -> &String {
        &self.end_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analytics_metric_list_creation() {
        let _model = <AnalyticsMetricList as Default>::default();
        let _ = _model.total();
        let _ = _model.metrics();
        let _ = _model.start_at();
        let _ = _model.end_at();
    }

    #[test]
    fn test_analytics_metric_list_serialization() {
        let model = <AnalyticsMetricList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AnalyticsMetricList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
