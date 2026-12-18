//! AnalyticsGoalList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Analytics goals list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AnalyticsGoalList {
    /// Total number of goals that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of goals.
    #[serde(rename = "goals")]
    #[serde(default = "default_goals")]
    pub goals: Vec<crate::models::AnalyticsGoal>,
}

fn default_total() -> i64 {
    0
}

fn default_goals() -> Vec<crate::models::AnalyticsGoal> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl AnalyticsGoalList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get goals
    pub fn goals(&self) -> &Vec<crate::models::AnalyticsGoal> {
        &self.goals
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analytics_goal_list_creation() {
        let _model = <AnalyticsGoalList as Default>::default();
        let _ = _model.total();
        let _ = _model.goals();
    }

    #[test]
    fn test_analytics_goal_list_serialization() {
        let model = <AnalyticsGoalList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AnalyticsGoalList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
