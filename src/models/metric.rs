//! Metric model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Metric
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Metric {
    /// The value of this metric at the timestamp.
    #[serde(rename = "value")]
    #[serde(default = "default_value")]
    pub value: i64,
    /// The date at which this metric was aggregated in ISO 8601 format.
    #[serde(rename = "date")]
    #[serde(default = "default_date")]
    pub date: String,
}

fn default_value() -> i64 {
    -1
}

fn default_date() -> String {
    "".to_string()
}

impl Metric {
    /// Get value
    pub fn value(&self) -> &i64 {
        &self.value
    }

    /// Get date
    pub fn date(&self) -> &String {
        &self.date
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metric_creation() {
        let _model = <Metric as Default>::default();
        let _ = _model.value();
        let _ = _model.date();
    }

    #[test]
    fn test_metric_serialization() {
        let model = <Metric as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Metric, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
