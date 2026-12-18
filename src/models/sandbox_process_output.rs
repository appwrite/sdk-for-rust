//! SandboxProcessOutput model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox process output
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxProcessOutput {
    /// Output written since `offset`, stdout and stderr in the order written. For
    /// a terminal, the raw screen output including escape sequences.
    #[serde(rename = "data")]
    #[serde(default = "default_data")]
    pub data: String,
    /// Byte offset `data` starts at. Later than the offset asked for when that
    /// output is no longer kept: a sandbox keeps the last 1 MiB of each process's
    /// output.
    #[serde(rename = "offset")]
    #[serde(default = "default_offset")]
    pub offset: i64,
    /// Byte offset to read from next.
    #[serde(rename = "nextOffset")]
    #[serde(default = "default_next_offset")]
    pub next_offset: i64,
    /// Whether the process is still running. Once false and `data` is empty, all
    /// output has been read.
    #[serde(rename = "running")]
    #[serde(default = "default_running")]
    pub running: bool,
    /// Exit code once the process has exited. Null while it runs.
    #[serde(rename = "exitCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
}

fn default_data() -> String {
    "".to_string()
}

fn default_offset() -> i64 {
    0
}

fn default_next_offset() -> i64 {
    0
}

fn default_running() -> bool {
    false
}

impl SandboxProcessOutput {
    /// Get data
    pub fn data(&self) -> &String {
        &self.data
    }

    /// Get offset
    pub fn offset(&self) -> &i64 {
        &self.offset
    }

    /// Get next_offset
    pub fn next_offset(&self) -> &i64 {
        &self.next_offset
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_process_output_creation() {
        let _model = <SandboxProcessOutput as Default>::default();
        let _ = _model.data();
        let _ = _model.offset();
        let _ = _model.next_offset();
        let _ = _model.running();
    }

    #[test]
    fn test_sandbox_process_output_serialization() {
        let model = <SandboxProcessOutput as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxProcessOutput, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
