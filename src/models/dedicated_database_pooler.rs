//! DedicatedDatabasePooler model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// PoolerConfig
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DedicatedDatabasePooler {
    /// Whether connection pooling is enabled.
    #[serde(rename = "enabled")]
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Connection pool mode. Possible values: transaction (releases connections
    /// back to pool after each transaction), session (holds connections for the
    /// entire client session).
    #[serde(rename = "mode")]
    #[serde(default = "default_mode")]
    pub mode: String,
    /// Client-connection ceiling the pooler accepts. Enforced on MySQL and
    /// MariaDB; on PostgreSQL the pooler has no client cap, so this reports the
    /// database's advertised networkMaxConnections and cannot be set here.
    #[serde(rename = "maxConnections")]
    #[serde(default = "default_max_connections")]
    pub max_connections: i64,
    /// Default pool size per user.
    #[serde(rename = "defaultPoolSize")]
    #[serde(default = "default_default_pool_size")]
    pub default_pool_size: i64,
    /// Pooler listening port.
    #[serde(rename = "port")]
    #[serde(default = "default_port")]
    pub port: i64,
    /// Whether SELECTs are routed to HA replicas while writes and locked reads
    /// stay on the primary. Active only when HA is enabled.
    #[serde(rename = "readWriteSplitting")]
    #[serde(default = "default_read_write_splitting")]
    pub read_write_splitting: bool,
}

fn default_enabled() -> bool {
    false
}

fn default_mode() -> String {
    "transaction".to_string()
}

fn default_max_connections() -> i64 {
    100
}

fn default_default_pool_size() -> i64 {
    20
}

fn default_port() -> i64 {
    6432
}

fn default_read_write_splitting() -> bool {
    false
}

impl DedicatedDatabasePooler {
    /// Get enabled
    pub fn enabled(&self) -> &bool {
        &self.enabled
    }

    /// Get mode
    pub fn mode(&self) -> &String {
        &self.mode
    }

    /// Get max_connections
    pub fn max_connections(&self) -> &i64 {
        &self.max_connections
    }

    /// Get default_pool_size
    pub fn default_pool_size(&self) -> &i64 {
        &self.default_pool_size
    }

    /// Get port
    pub fn port(&self) -> &i64 {
        &self.port
    }

    /// Get read_write_splitting
    pub fn read_write_splitting(&self) -> &bool {
        &self.read_write_splitting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dedicated_database_pooler_creation() {
        let _model = <DedicatedDatabasePooler as Default>::default();
        let _ = _model.enabled();
        let _ = _model.mode();
        let _ = _model.max_connections();
        let _ = _model.default_pool_size();
        let _ = _model.port();
        let _ = _model.read_write_splitting();
    }

    #[test]
    fn test_dedicated_database_pooler_serialization() {
        let model = <DedicatedDatabasePooler as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DedicatedDatabasePooler, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
