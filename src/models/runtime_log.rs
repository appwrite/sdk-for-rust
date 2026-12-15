//! RuntimeLog model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// RuntimeLog
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct RuntimeLog {
    /// Log ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Resource type: functions, sites or databases.
    #[serde(rename = "resourceType")]
    #[serde(default = "default_resource_type")]
    pub resource_type: String,
    /// Resource ID.
    #[serde(rename = "resourceId")]
    #[serde(default = "default_resource_id")]
    pub resource_id: String,
    /// Resource internal ID.
    #[serde(rename = "resourceInternalId")]
    #[serde(default = "default_resource_internal_id")]
    pub resource_internal_id: String,
    /// Deployment ID. Empty for databases, which have no deployments.
    #[serde(rename = "deploymentId")]
    #[serde(default = "default_deployment_id")]
    pub deployment_id: String,
    /// Region the runtime ran in when it wrote the log.
    #[serde(rename = "region")]
    #[serde(default = "default_region")]
    pub region: String,
    /// Log timestamp.
    #[serde(rename = "timestamp")]
    #[serde(default = "default_timestamp")]
    pub timestamp: String,
    /// Log stream.
    #[serde(rename = "stream")]
    #[serde(default = "default_stream")]
    pub stream: String,
    /// Log message.
    #[serde(rename = "message")]
    #[serde(default = "default_message")]
    pub message: String,
}

fn default_id() -> String {
    "".to_string()
}

fn default_resource_type() -> String {
    "".to_string()
}

fn default_resource_id() -> String {
    "".to_string()
}

fn default_resource_internal_id() -> String {
    "".to_string()
}

fn default_deployment_id() -> String {
    "".to_string()
}

fn default_region() -> String {
    "".to_string()
}

fn default_timestamp() -> String {
    "".to_string()
}

fn default_stream() -> String {
    "".to_string()
}

fn default_message() -> String {
    "".to_string()
}

impl RuntimeLog {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get resource_type
    pub fn resource_type(&self) -> &String {
        &self.resource_type
    }

    /// Get resource_id
    pub fn resource_id(&self) -> &String {
        &self.resource_id
    }

    /// Get resource_internal_id
    pub fn resource_internal_id(&self) -> &String {
        &self.resource_internal_id
    }

    /// Get deployment_id
    pub fn deployment_id(&self) -> &String {
        &self.deployment_id
    }

    /// Get region
    pub fn region(&self) -> &String {
        &self.region
    }

    /// Get timestamp
    pub fn timestamp(&self) -> &String {
        &self.timestamp
    }

    /// Get stream
    pub fn stream(&self) -> &String {
        &self.stream
    }

    /// Get message
    pub fn message(&self) -> &String {
        &self.message
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runtime_log_creation() {
        let _model = <RuntimeLog as Default>::default();
        let _ = _model.id();
        let _ = _model.resource_type();
        let _ = _model.resource_id();
        let _ = _model.resource_internal_id();
        let _ = _model.deployment_id();
        let _ = _model.region();
        let _ = _model.timestamp();
        let _ = _model.stream();
        let _ = _model.message();
    }

    #[test]
    fn test_runtime_log_serialization() {
        let model = <RuntimeLog as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<RuntimeLog, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
