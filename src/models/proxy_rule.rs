//! ProxyRule model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Rule
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ProxyRule {
    /// Rule ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Rule creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Rule update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Domain name.
    #[serde(rename = "domain")]
    #[serde(default = "default_domain")]
    pub domain: String,
    /// Action definition for the rule. Possible values are "api", "deployment", or
    /// "redirect"
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Defines how the rule was created. Possible values are "manual" or
    /// "deployment"
    #[serde(rename = "trigger")]
    #[serde(default = "default_trigger")]
    pub trigger: String,
    /// URL to redirect to. Used if type is "redirect"
    #[serde(rename = "redirectUrl")]
    #[serde(default = "default_redirect_url")]
    pub redirect_url: String,
    /// Status code to apply during redirect. Used if type is "redirect"
    #[serde(rename = "redirectStatusCode")]
    #[serde(default = "default_redirect_status_code")]
    pub redirect_status_code: i64,
    /// ID of deployment. Used if type is "deployment"
    #[serde(rename = "deploymentId")]
    #[serde(default = "default_deployment_id")]
    pub deployment_id: String,
    /// Type of deployment resource: function, site, dedicatedDatabase, or sandbox.
    #[serde(rename = "deploymentResourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployment_resource_type: Option<crate::enums::ProxyRuleDeploymentResourceType>,
    /// ID of deployment's resource (site or function ID). Used if type is
    /// "deployment"
    #[serde(rename = "deploymentResourceId")]
    #[serde(default = "default_deployment_resource_id")]
    pub deployment_resource_id: String,
    /// Name of Git branch that updates rule. Used if type is "deployment"
    #[serde(rename = "deploymentVcsProviderBranch")]
    #[serde(default = "default_deployment_vcs_provider_branch")]
    pub deployment_vcs_provider_branch: String,
    /// Domain verification status. Possible values are "unverified", "verifying",
    /// "verified"
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: crate::enums::ProxyRuleStatus,
    /// Logs from rule verification or certificate generation. Certificate
    /// generation logs are prioritized if both are available.
    #[serde(rename = "logs")]
    #[serde(default = "default_logs")]
    pub logs: String,
    /// Certificate auto-renewal date in ISO 8601 format.
    #[serde(rename = "renewAt")]
    pub renew_at: String,
    /// Certificate expiry date in ISO 8601 format. Empty when unknown or not
    /// checked yet.
    #[serde(rename = "expireAt")]
    #[serde(default = "default_expire_at")]
    pub expire_at: String,
    /// Certificate status, as last reported by the certificate provider. Possible
    /// values are "pending", "processing", "issued", "renewing", "expiring",
    /// "blocked", "failed", or "unknown". "expiring" means the certificate expires
    /// soon, or has already expired, and the provider has not renewed it yet,
    /// "blocked" means the provider waits on a DNS record from the domain owner,
    /// and "failed" means the provider stopped trying or the last issuance or
    /// renewal attempt failed. Empty until the certificate is next checked.
    #[serde(rename = "certificateStatus")]
    #[serde(default = "default_certificate_status")]
    pub certificate_status: String,
    /// DNS records the domain was last verified against, with what DNS returned
    /// for each. The CAA record, when listed, is required. CNAME, A and AAAA
    /// records are alternatives: the domain is verified when any one of them is. A
    /// TXT ownership record is listed once another project tried to add the
    /// domain: while it is required, the domain verifies only when the TXT record
    /// also resolves to this project. Empty until the domain is first checked.
    #[serde(rename = "records")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<crate::models::ProxyRuleRecord>>,
    /// Ingress protocol for the rule.
    #[serde(rename = "protocol")]
    #[serde(default = "default_protocol")]
    pub protocol: crate::enums::ProxyRuleProtocol,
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

fn default_domain() -> String {
    "".to_string()
}

fn default_type() -> String {
    "".to_string()
}

fn default_trigger() -> String {
    "".to_string()
}

fn default_redirect_url() -> String {
    "".to_string()
}

fn default_redirect_status_code() -> i64 {
    301
}

fn default_deployment_id() -> String {
    "".to_string()
}

fn default_deployment_resource_id() -> String {
    "".to_string()
}

fn default_deployment_vcs_provider_branch() -> String {
    "".to_string()
}

fn default_status() -> crate::enums::ProxyRuleStatus {
    serde_json::from_value(serde_json::json!("unverified")).unwrap()
}

fn default_logs() -> String {
    "".to_string()
}

fn default_expire_at() -> String {
    "".to_string()
}

fn default_certificate_status() -> String {
    "".to_string()
}

fn default_protocol() -> crate::enums::ProxyRuleProtocol {
    serde_json::from_value(serde_json::json!("http")).unwrap()
}

impl ProxyRule {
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

    /// Get domain
    pub fn domain(&self) -> &String {
        &self.domain
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get trigger
    pub fn trigger(&self) -> &String {
        &self.trigger
    }

    /// Get redirect_url
    pub fn redirect_url(&self) -> &String {
        &self.redirect_url
    }

    /// Get redirect_status_code
    pub fn redirect_status_code(&self) -> &i64 {
        &self.redirect_status_code
    }

    /// Get deployment_id
    pub fn deployment_id(&self) -> &String {
        &self.deployment_id
    }

    /// Set deployment_resource_type
    pub fn set_deployment_resource_type(
        mut self,
        deployment_resource_type: crate::enums::ProxyRuleDeploymentResourceType,
    ) -> Self {
        self.deployment_resource_type = Some(deployment_resource_type);
        self
    }

    /// Get deployment_resource_type
    pub fn deployment_resource_type(
        &self,
    ) -> Option<&crate::enums::ProxyRuleDeploymentResourceType> {
        self.deployment_resource_type.as_ref()
    }

    /// Get deployment_resource_id
    pub fn deployment_resource_id(&self) -> &String {
        &self.deployment_resource_id
    }

    /// Get deployment_vcs_provider_branch
    pub fn deployment_vcs_provider_branch(&self) -> &String {
        &self.deployment_vcs_provider_branch
    }

    /// Get status
    pub fn status(&self) -> &crate::enums::ProxyRuleStatus {
        &self.status
    }

    /// Get logs
    pub fn logs(&self) -> &String {
        &self.logs
    }

    /// Get renew_at
    pub fn renew_at(&self) -> &String {
        &self.renew_at
    }

    /// Get expire_at
    pub fn expire_at(&self) -> &String {
        &self.expire_at
    }

    /// Get certificate_status
    pub fn certificate_status(&self) -> &String {
        &self.certificate_status
    }

    /// Set records
    pub fn set_records(mut self, records: Vec<crate::models::ProxyRuleRecord>) -> Self {
        self.records = Some(records);
        self
    }

    /// Get records
    pub fn records(&self) -> Option<&Vec<crate::models::ProxyRuleRecord>> {
        self.records.as_ref()
    }

    /// Get protocol
    pub fn protocol(&self) -> &crate::enums::ProxyRuleProtocol {
        &self.protocol
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proxy_rule_creation() {
        let _model = <ProxyRule as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.domain();
        let _ = _model.r#type();
        let _ = _model.trigger();
        let _ = _model.redirect_url();
        let _ = _model.redirect_status_code();
        let _ = _model.deployment_id();
        let _ = _model.deployment_resource_id();
        let _ = _model.deployment_vcs_provider_branch();
        let _ = _model.status();
        let _ = _model.logs();
        let _ = _model.renew_at();
        let _ = _model.expire_at();
        let _ = _model.certificate_status();
        let _ = _model.protocol();
    }

    #[test]
    fn test_proxy_rule_serialization() {
        let model = <ProxyRule as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ProxyRule, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
