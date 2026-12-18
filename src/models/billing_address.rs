//! BillingAddress model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Address
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct BillingAddress {
    /// Region ID
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// User ID
    #[serde(rename = "userId")]
    #[serde(default = "default_user_id")]
    pub user_id: String,
    /// Street address
    #[serde(rename = "streetAddress")]
    #[serde(default = "default_street_address")]
    pub street_address: String,
    /// Address line 2
    #[serde(rename = "addressLine2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line2: Option<String>,
    /// Address country
    #[serde(rename = "country")]
    #[serde(default = "default_country")]
    pub country: String,
    /// city
    #[serde(rename = "city")]
    #[serde(default = "default_city")]
    pub city: String,
    /// state
    #[serde(rename = "state")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// postal code
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_user_id() -> String {
    "".to_string()
}

fn default_street_address() -> String {
    "".to_string()
}

fn default_country() -> String {
    "".to_string()
}

fn default_city() -> String {
    "".to_string()
}

impl BillingAddress {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get user_id
    pub fn user_id(&self) -> &String {
        &self.user_id
    }

    /// Get street_address
    pub fn street_address(&self) -> &String {
        &self.street_address
    }

    /// Set address_line2
    pub fn set_address_line2(mut self, address_line2: String) -> Self {
        self.address_line2 = Some(address_line2);
        self
    }

    /// Get address_line2
    pub fn address_line2(&self) -> Option<&String> {
        self.address_line2.as_ref()
    }

    /// Get country
    pub fn country(&self) -> &String {
        &self.country
    }

    /// Get city
    pub fn city(&self) -> &String {
        &self.city
    }

    /// Set state
    pub fn set_state(mut self, state: String) -> Self {
        self.state = Some(state);
        self
    }

    /// Get state
    pub fn state(&self) -> Option<&String> {
        self.state.as_ref()
    }

    /// Set postal_code
    pub fn set_postal_code(mut self, postal_code: String) -> Self {
        self.postal_code = Some(postal_code);
        self
    }

    /// Get postal_code
    pub fn postal_code(&self) -> Option<&String> {
        self.postal_code.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_billing_address_creation() {
        let _model = <BillingAddress as Default>::default();
        let _ = _model.id();
        let _ = _model.user_id();
        let _ = _model.street_address();
        let _ = _model.country();
        let _ = _model.city();
    }

    #[test]
    fn test_billing_address_serialization() {
        let model = <BillingAddress as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<BillingAddress, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
