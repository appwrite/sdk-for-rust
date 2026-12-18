//! SandboxFile model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox file
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxFile {
    /// File or directory name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Entry type. Possible values: file, directory.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// File size in bytes.
    #[serde(rename = "size")]
    #[serde(default = "default_size")]
    pub size: i64,
}

fn default_name() -> String {
    "".to_string()
}

fn default_type() -> String {
    "file".to_string()
}

fn default_size() -> i64 {
    0
}

impl SandboxFile {
    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get size
    pub fn size(&self) -> &i64 {
        &self.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_file_creation() {
        let _model = <SandboxFile as Default>::default();
        let _ = _model.name();
        let _ = _model.r#type();
        let _ = _model.size();
    }

    #[test]
    fn test_sandbox_file_serialization() {
        let model = <SandboxFile as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxFile, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
