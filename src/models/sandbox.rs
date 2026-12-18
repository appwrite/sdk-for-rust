//! Sandbox model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Sandbox {
    /// Sandbox ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Sandbox creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Sandbox update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Image the sandbox runs.
    #[serde(rename = "image")]
    #[serde(default = "default_image")]
    pub image: String,
    /// CPU and memory size of the sandbox.
    #[serde(rename = "specification")]
    #[serde(default = "default_specification")]
    pub specification: String,
    /// Sandbox status. Possible values: creating, ready, failed, stopping,
    /// stopped, starting, deleting. A stopped sandbox keeps its files and starts
    /// again on the next call that uses it.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// URL the sandbox serves its own exec, files and processes API on, for direct
    /// access without going through Appwrite. Anyone holding it can run commands
    /// in the sandbox, so treat it as a secret. Empty in lists, and until the
    /// sandbox is ready.
    #[serde(rename = "url")]
    #[serde(default = "default_url")]
    pub url: String,
    /// Maximum duration of one request to the sandbox URL, in seconds. 0 means no
    /// limit.
    #[serde(rename = "timeout")]
    #[serde(default = "default_timeout")]
    pub timeout: i64,
    /// Seconds without traffic after which the sandbox is stopped.
    #[serde(rename = "idleTimeout")]
    #[serde(default = "default_idle_timeout")]
    pub idle_timeout: i64,
    /// When the sandbox was last stopped, in ISO 8601 format. Empty while it runs.
    #[serde(rename = "stoppedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped_at: Option<String>,
    /// Size in bytes of the files the sandbox saved when it last stopped.
    #[serde(rename = "storage")]
    #[serde(default = "default_storage")]
    pub storage: i64,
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

fn default_image() -> String {
    "".to_string()
}

fn default_specification() -> String {
    "".to_string()
}

fn default_status() -> String {
    "".to_string()
}

fn default_url() -> String {
    "".to_string()
}

fn default_timeout() -> i64 {
    0
}

fn default_idle_timeout() -> i64 {
    0
}

fn default_storage() -> i64 {
    0
}

impl Sandbox {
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

    /// Get image
    pub fn image(&self) -> &String {
        &self.image
    }

    /// Get specification
    pub fn specification(&self) -> &String {
        &self.specification
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get url
    pub fn url(&self) -> &String {
        &self.url
    }

    /// Get timeout
    pub fn timeout(&self) -> &i64 {
        &self.timeout
    }

    /// Get idle_timeout
    pub fn idle_timeout(&self) -> &i64 {
        &self.idle_timeout
    }

    /// Set stopped_at
    pub fn set_stopped_at(mut self, stopped_at: String) -> Self {
        self.stopped_at = Some(stopped_at);
        self
    }

    /// Get stopped_at
    pub fn stopped_at(&self) -> Option<&String> {
        self.stopped_at.as_ref()
    }

    /// Get storage
    pub fn storage(&self) -> &i64 {
        &self.storage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_creation() {
        let _model = <Sandbox as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.image();
        let _ = _model.specification();
        let _ = _model.status();
        let _ = _model.url();
        let _ = _model.timeout();
        let _ = _model.idle_timeout();
        let _ = _model.storage();
    }

    #[test]
    fn test_sandbox_serialization() {
        let model = <Sandbox as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Sandbox, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
