//! FunctionFramework model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Function Framework
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct FunctionFramework {
    /// Framework key.
    #[serde(rename = "key")]
    #[serde(default = "default_key")]
    pub key: String,
    /// Framework name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Runtimes the framework can run on.
    #[serde(rename = "runtimes")]
    #[serde(default = "default_runtimes")]
    pub runtimes: Vec<String>,
    /// Default entrypoint: the file that starts the app.
    #[serde(rename = "entrypoint")]
    #[serde(default = "default_entrypoint")]
    pub entrypoint: String,
    /// Default build command.
    #[serde(rename = "installCommand")]
    #[serde(default = "default_install_command")]
    pub install_command: String,
}

fn default_key() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_runtimes() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_entrypoint() -> String {
    "".to_string()
}

fn default_install_command() -> String {
    "".to_string()
}

impl FunctionFramework {
    /// Get key
    pub fn key(&self) -> &String {
        &self.key
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get runtimes
    pub fn runtimes(&self) -> &Vec<String> {
        &self.runtimes
    }

    /// Get entrypoint
    pub fn entrypoint(&self) -> &String {
        &self.entrypoint
    }

    /// Get install_command
    pub fn install_command(&self) -> &String {
        &self.install_command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_framework_creation() {
        let _model = <FunctionFramework as Default>::default();
        let _ = _model.key();
        let _ = _model.name();
        let _ = _model.runtimes();
        let _ = _model.entrypoint();
        let _ = _model.install_command();
    }

    #[test]
    fn test_function_framework_serialization() {
        let model = <FunctionFramework as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<FunctionFramework, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
