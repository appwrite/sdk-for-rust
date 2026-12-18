//! SandboxExecution model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox execution
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxExecution {
    /// Exit code of the command. 124 when the timeout killed it.
    #[serde(rename = "exitCode")]
    #[serde(default = "default_exit_code")]
    pub exit_code: i64,
    /// Standard output of the command, up to 1 MiB.
    #[serde(rename = "stdout")]
    #[serde(default = "default_stdout")]
    pub stdout: String,
    /// Standard error of the command, up to 1 MiB.
    #[serde(rename = "stderr")]
    #[serde(default = "default_stderr")]
    pub stderr: String,
    /// Whether stdout or stderr went past 1 MiB and was cut. Write large output to
    /// a file, or run the command as a process and read its output.
    #[serde(rename = "truncated")]
    #[serde(default = "default_truncated")]
    pub truncated: bool,
    /// How long the command ran, in seconds.
    #[serde(rename = "duration")]
    #[serde(default = "default_duration")]
    pub duration: f64,
}

fn default_exit_code() -> i64 {
    0
}

fn default_stdout() -> String {
    "".to_string()
}

fn default_stderr() -> String {
    "".to_string()
}

fn default_truncated() -> bool {
    false
}

fn default_duration() -> f64 {
    0.0
}

impl SandboxExecution {
    /// Get exit_code
    pub fn exit_code(&self) -> &i64 {
        &self.exit_code
    }

    /// Get stdout
    pub fn stdout(&self) -> &String {
        &self.stdout
    }

    /// Get stderr
    pub fn stderr(&self) -> &String {
        &self.stderr
    }

    /// Get truncated
    pub fn truncated(&self) -> &bool {
        &self.truncated
    }

    /// Get duration
    pub fn duration(&self) -> &f64 {
        &self.duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_execution_creation() {
        let _model = <SandboxExecution as Default>::default();
        let _ = _model.exit_code();
        let _ = _model.stdout();
        let _ = _model.stderr();
        let _ = _model.truncated();
        let _ = _model.duration();
    }

    #[test]
    fn test_sandbox_execution_serialization() {
        let model = <SandboxExecution as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxExecution, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
