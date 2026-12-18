//! UsageApp model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// UsageApp
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageApp {
    /// Time range of the usage stats.
    #[serde(rename = "range")]
    #[serde(default = "default_range")]
    pub range: String,
    /// Current number of teams that have the application installed.
    #[serde(rename = "installationsTotal")]
    #[serde(default = "default_installations_total")]
    pub installations_total: i64,
    /// Current number of users who have authorized the application.
    #[serde(rename = "usersTotal")]
    #[serde(default = "default_users_total")]
    pub users_total: i64,
    /// Number of installations at the end of each period.
    #[serde(rename = "installations")]
    #[serde(default = "default_installations")]
    pub installations: Vec<crate::models::Metric>,
    /// Number of authorized users at the end of each period.
    #[serde(rename = "users")]
    #[serde(default = "default_users")]
    pub users: Vec<crate::models::Metric>,
}

fn default_range() -> String {
    "".to_string()
}

fn default_installations_total() -> i64 {
    0
}

fn default_users_total() -> i64 {
    0
}

fn default_installations() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_users() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl UsageApp {
    /// Get range
    pub fn range(&self) -> &String {
        &self.range
    }

    /// Get installations_total
    pub fn installations_total(&self) -> &i64 {
        &self.installations_total
    }

    /// Get users_total
    pub fn users_total(&self) -> &i64 {
        &self.users_total
    }

    /// Get installations
    pub fn installations(&self) -> &Vec<crate::models::Metric> {
        &self.installations
    }

    /// Get users
    pub fn users(&self) -> &Vec<crate::models::Metric> {
        &self.users
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_app_creation() {
        let _model = <UsageApp as Default>::default();
        let _ = _model.range();
        let _ = _model.installations_total();
        let _ = _model.users_total();
        let _ = _model.installations();
        let _ = _model.users();
    }

    #[test]
    fn test_usage_app_serialization() {
        let model = <UsageApp as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageApp, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
