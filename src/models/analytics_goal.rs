//! AnalyticsGoal model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// AnalyticsGoal
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AnalyticsGoal {
    /// Goal ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Goal creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Goal update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// ID of the analytics property the goal belongs to.
    #[serde(rename = "propertyId")]
    #[serde(default = "default_property_id")]
    pub property_id: String,
    /// Goal name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Goal type: `event` or `page`.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: crate::enums::AnalyticsGoalType,
    /// Custom event name an `event` goal completes on. Empty for a `page` goal.
    #[serde(rename = "eventName")]
    #[serde(default = "default_event_name")]
    pub event_name: String,
    /// Path a `page` goal completes on. Empty for an `event` goal.
    #[serde(rename = "pagePath")]
    #[serde(default = "default_page_path")]
    pub page_path: String,
    /// Custom prop filters the completing event must also match.
    #[serde(rename = "queries")]
    #[serde(default = "default_queries")]
    pub queries: Vec<String>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_created_at() -> String {
    "".to_string()
}

fn default_updated_at() -> String {
    "".to_string()
}

fn default_property_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_type() -> crate::enums::AnalyticsGoalType {
    serde_json::from_value(serde_json::json!("event")).unwrap()
}

fn default_event_name() -> String {
    "".to_string()
}

fn default_page_path() -> String {
    "".to_string()
}

fn default_queries() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl AnalyticsGoal {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get created_at
    pub fn created_at(&self) -> &String {
        &self.created_at
    }

    /// Get updated_at
    pub fn updated_at(&self) -> &String {
        &self.updated_at
    }

    /// Get property_id
    pub fn property_id(&self) -> &String {
        &self.property_id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get r#type
    pub fn r#type(&self) -> &crate::enums::AnalyticsGoalType {
        &self.r#type
    }

    /// Get event_name
    pub fn event_name(&self) -> &String {
        &self.event_name
    }

    /// Get page_path
    pub fn page_path(&self) -> &String {
        &self.page_path
    }

    /// Get queries
    pub fn queries(&self) -> &Vec<String> {
        &self.queries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analytics_goal_creation() {
        let _model = <AnalyticsGoal as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.property_id();
        let _ = _model.name();
        let _ = _model.r#type();
        let _ = _model.event_name();
        let _ = _model.page_path();
        let _ = _model.queries();
    }

    #[test]
    fn test_analytics_goal_serialization() {
        let model = <AnalyticsGoal as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AnalyticsGoal, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
