//! SsoDomain model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// SSODomain
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SsoDomain {
    /// Domain ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Domain creation time in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Domain update time in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// ID of the team that claimed the domain.
    #[serde(rename = "teamId")]
    #[serde(default = "default_team_id")]
    pub team_id: String,
    /// Domain, for example `example.com`.
    #[serde(rename = "domain")]
    #[serde(default = "default_domain")]
    pub domain: String,
    /// Whether the TXT record proved the team owns the domain: `unverified` or
    /// `verified`.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: crate::enums::SsoDomainStatus,
    /// Name of the TXT record that proves ownership of the domain.
    #[serde(rename = "recordName")]
    #[serde(default = "default_record_name")]
    pub record_name: String,
    /// Value of the TXT record that proves ownership of the domain.
    #[serde(rename = "recordValue")]
    #[serde(default = "default_record_value")]
    pub record_value: String,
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

fn default_team_id() -> String {
    "".to_string()
}

fn default_domain() -> String {
    "".to_string()
}

fn default_status() -> crate::enums::SsoDomainStatus {
    serde_json::from_value(serde_json::json!("unverified")).unwrap()
}

fn default_record_name() -> String {
    "".to_string()
}

fn default_record_value() -> String {
    "".to_string()
}

impl SsoDomain {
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

    /// Get team_id
    pub fn team_id(&self) -> &String {
        &self.team_id
    }

    /// Get domain
    pub fn domain(&self) -> &String {
        &self.domain
    }

    /// Get status
    pub fn status(&self) -> &crate::enums::SsoDomainStatus {
        &self.status
    }

    /// Get record_name
    pub fn record_name(&self) -> &String {
        &self.record_name
    }

    /// Get record_value
    pub fn record_value(&self) -> &String {
        &self.record_value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sso_domain_creation() {
        let _model = <SsoDomain as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.team_id();
        let _ = _model.domain();
        let _ = _model.status();
        let _ = _model.record_name();
        let _ = _model.record_value();
    }

    #[test]
    fn test_sso_domain_serialization() {
        let model = <SsoDomain as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SsoDomain, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
