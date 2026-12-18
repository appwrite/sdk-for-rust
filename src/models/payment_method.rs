//! PaymentMethod model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// paymentMethod
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PaymentMethod {
    /// Payment Method ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Payment method creation time in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Payment method update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Payment method permissions. [Learn more about
    /// permissions](/docs/permissions).
    #[serde(rename = "$permissions")]
    #[serde(default = "default_permissions")]
    pub permissions: Vec<String>,
    /// Payment method ID from the payment provider
    #[serde(rename = "providerMethodId")]
    #[serde(default = "default_provider_method_id")]
    pub provider_method_id: String,
    /// Client secret hash for payment setup
    #[serde(rename = "clientSecret")]
    #[serde(default = "default_client_secret")]
    pub client_secret: String,
    /// User ID from the payment provider.
    #[serde(rename = "providerUserId")]
    #[serde(default = "default_provider_user_id")]
    pub provider_user_id: String,
    /// ID of the Team.
    #[serde(rename = "userId")]
    #[serde(default = "default_user_id")]
    pub user_id: String,
    /// Expiry month of the payment method.
    #[serde(rename = "expiryMonth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_month: Option<i64>,
    /// Expiry year of the payment method.
    #[serde(rename = "expiryYear")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_year: Option<i64>,
    /// Last 4 digit of the payment method
    #[serde(rename = "last4")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last4: Option<String>,
    /// Payment method brand
    #[serde(rename = "brand")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    /// Name of the owner
    #[serde(rename = "name")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Mandate ID of the payment method
    #[serde(rename = "mandateId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandate_id: Option<String>,
    /// Country of the payment method
    #[serde(rename = "country")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// State of the payment method
    #[serde(rename = "state")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Billing address of the payment method: the one Appwrite stores for it, or
    /// else the one at the payment provider. Only returned when getting a single
    /// payment method; null when it has none, and always null when listing.
    #[serde(rename = "billingAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<crate::models::BillingAddress>,
    /// Last payment error associated with the payment method.
    #[serde(rename = "lastError")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    /// True when it's the default payment method.
    #[serde(rename = "default")]
    #[serde(default = "default_default")]
    pub default: bool,
    /// True when payment method has expired.
    #[serde(rename = "expired")]
    pub expired: bool,
    /// True when payment method has failed to process multiple times.
    #[serde(rename = "failed")]
    pub failed: bool,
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

fn default_permissions() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_provider_method_id() -> String {
    "".to_string()
}

fn default_client_secret() -> String {
    "".to_string()
}

fn default_provider_user_id() -> String {
    "".to_string()
}

fn default_user_id() -> String {
    "".to_string()
}

fn default_default() -> bool {
    false
}

impl PaymentMethod {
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

    /// Get permissions
    pub fn permissions(&self) -> &Vec<String> {
        &self.permissions
    }

    /// Get provider_method_id
    pub fn provider_method_id(&self) -> &String {
        &self.provider_method_id
    }

    /// Get client_secret
    pub fn client_secret(&self) -> &String {
        &self.client_secret
    }

    /// Get provider_user_id
    pub fn provider_user_id(&self) -> &String {
        &self.provider_user_id
    }

    /// Get user_id
    pub fn user_id(&self) -> &String {
        &self.user_id
    }

    /// Set expiry_month
    pub fn set_expiry_month(mut self, expiry_month: i64) -> Self {
        self.expiry_month = Some(expiry_month);
        self
    }

    /// Get expiry_month
    pub fn expiry_month(&self) -> Option<&i64> {
        self.expiry_month.as_ref()
    }

    /// Set expiry_year
    pub fn set_expiry_year(mut self, expiry_year: i64) -> Self {
        self.expiry_year = Some(expiry_year);
        self
    }

    /// Get expiry_year
    pub fn expiry_year(&self) -> Option<&i64> {
        self.expiry_year.as_ref()
    }

    /// Set last4
    pub fn set_last4(mut self, last4: String) -> Self {
        self.last4 = Some(last4);
        self
    }

    /// Get last4
    pub fn last4(&self) -> Option<&String> {
        self.last4.as_ref()
    }

    /// Set brand
    pub fn set_brand(mut self, brand: String) -> Self {
        self.brand = Some(brand);
        self
    }

    /// Get brand
    pub fn brand(&self) -> Option<&String> {
        self.brand.as_ref()
    }

    /// Set name
    pub fn set_name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    /// Get name
    pub fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }

    /// Set mandate_id
    pub fn set_mandate_id(mut self, mandate_id: String) -> Self {
        self.mandate_id = Some(mandate_id);
        self
    }

    /// Get mandate_id
    pub fn mandate_id(&self) -> Option<&String> {
        self.mandate_id.as_ref()
    }

    /// Set country
    pub fn set_country(mut self, country: String) -> Self {
        self.country = Some(country);
        self
    }

    /// Get country
    pub fn country(&self) -> Option<&String> {
        self.country.as_ref()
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

    /// Set billing_address
    pub fn set_billing_address(mut self, billing_address: crate::models::BillingAddress) -> Self {
        self.billing_address = Some(billing_address);
        self
    }

    /// Get billing_address
    pub fn billing_address(&self) -> Option<&crate::models::BillingAddress> {
        self.billing_address.as_ref()
    }

    /// Set last_error
    pub fn set_last_error(mut self, last_error: String) -> Self {
        self.last_error = Some(last_error);
        self
    }

    /// Get last_error
    pub fn last_error(&self) -> Option<&String> {
        self.last_error.as_ref()
    }

    /// Get default
    pub fn default(&self) -> &bool {
        &self.default
    }

    /// Get expired
    pub fn expired(&self) -> &bool {
        &self.expired
    }

    /// Get failed
    pub fn failed(&self) -> &bool {
        &self.failed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_method_creation() {
        let _model = <PaymentMethod as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.permissions();
        let _ = _model.provider_method_id();
        let _ = _model.client_secret();
        let _ = _model.provider_user_id();
        let _ = _model.user_id();
        let _ = _model.default();
        let _ = _model.expired();
        let _ = _model.failed();
    }

    #[test]
    fn test_payment_method_serialization() {
        let model = <PaymentMethod as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PaymentMethod, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
