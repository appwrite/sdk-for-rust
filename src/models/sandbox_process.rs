//! SandboxProcess model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox process
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxProcess {
    /// Process ID, unique within its sandbox.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Command the process runs. Empty for a terminal running an interactive
    /// shell.
    #[serde(rename = "command")]
    #[serde(default = "default_command")]
    pub command: String,
    /// Whether the process runs on a terminal.
    #[serde(rename = "pty")]
    #[serde(default = "default_pty")]
    pub pty: bool,
    /// Whether the process is still running.
    #[serde(rename = "running")]
    #[serde(default = "default_running")]
    pub running: bool,
    /// Exit code once the process has exited, 128 plus the signal number when a
    /// signal killed it. Null while it runs.
    #[serde(rename = "exitCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
    /// Terminal width in columns. 0 without a terminal.
    #[serde(rename = "cols")]
    #[serde(default = "default_cols")]
    pub cols: i64,
    /// Terminal height in rows. 0 without a terminal.
    #[serde(rename = "rows")]
    #[serde(default = "default_rows")]
    pub rows: i64,
    /// Process start date in ISO 8601 format.
    #[serde(rename = "startedAt")]
    #[serde(default = "default_started_at")]
    pub started_at: String,
    /// Process exit date in ISO 8601 format. Null while it runs.
    #[serde(rename = "endedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_command() -> String {
    "".to_string()
}

fn default_pty() -> bool {
    false
}

fn default_running() -> bool {
    false
}

fn default_cols() -> i64 {
    0
}

fn default_rows() -> i64 {
    0
}

fn default_started_at() -> String {
    "".to_string()
}

impl SandboxProcess {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get command
    pub fn command(&self) -> &String {
        &self.command
    }

    /// Get pty
    pub fn pty(&self) -> &bool {
        &self.pty
    }

    /// Get running
    pub fn running(&self) -> &bool {
        &self.running
    }

    /// Set exit_code
    pub fn set_exit_code(mut self, exit_code: i64) -> Self {
        self.exit_code = Some(exit_code);
        self
    }

    /// Get exit_code
    pub fn exit_code(&self) -> Option<&i64> {
        self.exit_code.as_ref()
    }

    /// Get cols
    pub fn cols(&self) -> &i64 {
        &self.cols
    }

    /// Get rows
    pub fn rows(&self) -> &i64 {
        &self.rows
    }

    /// Get started_at
    pub fn started_at(&self) -> &String {
        &self.started_at
    }

    /// Set ended_at
    pub fn set_ended_at(mut self, ended_at: String) -> Self {
        self.ended_at = Some(ended_at);
        self
    }

    /// Get ended_at
    pub fn ended_at(&self) -> Option<&String> {
        self.ended_at.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_process_creation() {
        let _model = <SandboxProcess as Default>::default();
        let _ = _model.id();
        let _ = _model.command();
        let _ = _model.pty();
        let _ = _model.running();
        let _ = _model.cols();
        let _ = _model.rows();
        let _ = _model.started_at();
    }

    #[test]
    fn test_sandbox_process_serialization() {
        let model = <SandboxProcess as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxProcess, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
