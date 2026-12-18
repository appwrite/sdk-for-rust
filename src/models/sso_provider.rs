//! SsoProvider model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// SSOProvider
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SsoProvider {
    /// Identity provider ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Identity provider creation time in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Identity provider update time in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// ID of the team the identity provider signs people in to.
    #[serde(rename = "teamId")]
    #[serde(default = "default_team_id")]
    pub team_id: String,
    /// Protocol the identity provider speaks.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: crate::enums::SsoProviderType,
    /// Name people see when they choose how to sign in.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Roles people get when they join the team through this identity provider.
    #[serde(rename = "roles")]
    #[serde(default = "default_roles")]
    pub roles: Vec<String>,
    /// Whether people can sign in through the identity provider.
    #[serde(rename = "enabled")]
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Client ID of the OpenID Connect application registered at the identity
    /// provider.
    #[serde(rename = "oidcClientId")]
    #[serde(default = "default_oidc_client_id")]
    pub oidc_client_id: String,
    /// Whether an OpenID Connect client secret is stored. The secret itself is
    /// never returned.
    #[serde(rename = "oidcClientSecretSet")]
    #[serde(default = "default_oidc_client_secret_set")]
    pub oidc_client_secret_set: bool,
    /// OpenID Connect discovery URL.
    #[serde(rename = "oidcWellKnownURL")]
    #[serde(default = "default_oidc_well_known_url")]
    pub oidc_well_known_url: String,
    /// OpenID Connect authorization endpoint, overriding the one from the
    /// discovery URL.
    #[serde(rename = "oidcAuthorizationURL")]
    #[serde(default = "default_oidc_authorization_url")]
    pub oidc_authorization_url: String,
    /// OpenID Connect token endpoint, overriding the one from the discovery URL.
    #[serde(rename = "oidcTokenURL")]
    #[serde(default = "default_oidc_token_url")]
    pub oidc_token_url: String,
    /// OpenID Connect user info endpoint, overriding the one from the discovery
    /// URL.
    #[serde(rename = "oidcUserInfoURL")]
    #[serde(default = "default_oidc_user_info_url")]
    pub oidc_user_info_url: String,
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

fn default_type() -> crate::enums::SsoProviderType {
    serde_json::from_value(serde_json::json!("oidc")).unwrap()
}

fn default_name() -> String {
    "".to_string()
}

fn default_roles() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_enabled() -> bool {
    false
}

fn default_oidc_client_id() -> String {
    "".to_string()
}

fn default_oidc_client_secret_set() -> bool {
    false
}

fn default_oidc_well_known_url() -> String {
    "".to_string()
}

fn default_oidc_authorization_url() -> String {
    "".to_string()
}

fn default_oidc_token_url() -> String {
    "".to_string()
}

fn default_oidc_user_info_url() -> String {
    "".to_string()
}

impl SsoProvider {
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

    /// Get r#type
    pub fn r#type(&self) -> &crate::enums::SsoProviderType {
        &self.r#type
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get roles
    pub fn roles(&self) -> &Vec<String> {
        &self.roles
    }

    /// Get enabled
    pub fn enabled(&self) -> &bool {
        &self.enabled
    }

    /// Get oidc_client_id
    pub fn oidc_client_id(&self) -> &String {
        &self.oidc_client_id
    }

    /// Get oidc_client_secret_set
    pub fn oidc_client_secret_set(&self) -> &bool {
        &self.oidc_client_secret_set
    }

    /// Get oidc_well_known_url
    pub fn oidc_well_known_url(&self) -> &String {
        &self.oidc_well_known_url
    }

    /// Get oidc_authorization_url
    pub fn oidc_authorization_url(&self) -> &String {
        &self.oidc_authorization_url
    }

    /// Get oidc_token_url
    pub fn oidc_token_url(&self) -> &String {
        &self.oidc_token_url
    }

    /// Get oidc_user_info_url
    pub fn oidc_user_info_url(&self) -> &String {
        &self.oidc_user_info_url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sso_provider_creation() {
        let _model = <SsoProvider as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.team_id();
        let _ = _model.r#type();
        let _ = _model.name();
        let _ = _model.roles();
        let _ = _model.enabled();
        let _ = _model.oidc_client_id();
        let _ = _model.oidc_client_secret_set();
        let _ = _model.oidc_well_known_url();
        let _ = _model.oidc_authorization_url();
        let _ = _model.oidc_token_url();
        let _ = _model.oidc_user_info_url();
    }

    #[test]
    fn test_sso_provider_serialization() {
        let model = <SsoProvider as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SsoProvider, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
