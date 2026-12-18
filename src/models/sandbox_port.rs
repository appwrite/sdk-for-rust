//! SandboxPort model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox port
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxPort {
    /// TCP port in the sandbox.
    #[serde(rename = "port")]
    #[serde(default = "default_port")]
    pub port: i64,
    /// Whether something in the sandbox listens on the port, such as a dev server.
    /// Reported when ports are listed; false when a port is exposed.
    #[serde(rename = "listening")]
    #[serde(default = "default_listening")]
    pub listening: bool,
    /// Whether the port is reachable from the internet at its URL.
    #[serde(rename = "exposed")]
    #[serde(default = "default_exposed")]
    pub exposed: bool,
    /// Public URL of an exposed port. Anyone with it can open the port, and only
    /// this port: it never grants access to commands in the sandbox. Empty when
    /// the port is not exposed.
    #[serde(rename = "url")]
    #[serde(default = "default_url")]
    pub url: String,
}

fn default_port() -> i64 {
    0
}

fn default_listening() -> bool {
    false
}

fn default_exposed() -> bool {
    false
}

fn default_url() -> String {
    "".to_string()
}

impl SandboxPort {
    /// Get port
    pub fn port(&self) -> &i64 {
        &self.port
    }

    /// Get listening
    pub fn listening(&self) -> &bool {
        &self.listening
    }

    /// Get exposed
    pub fn exposed(&self) -> &bool {
        &self.exposed
    }

    /// Get url
    pub fn url(&self) -> &String {
        &self.url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_port_creation() {
        let _model = <SandboxPort as Default>::default();
        let _ = _model.port();
        let _ = _model.listening();
        let _ = _model.exposed();
        let _ = _model.url();
    }

    #[test]
    fn test_sandbox_port_serialization() {
        let model = <SandboxPort as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxPort, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
