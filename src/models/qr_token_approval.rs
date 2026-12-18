//! QrTokenApproval model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// QR Token Approval
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct QrTokenApproval {
    /// QR token ID.
    #[serde(rename = "tokenId")]
    #[serde(default = "default_token_id")]
    pub token_id: String,
    /// QR token status. Possible values are: `pending`, `approved`, `rejected`, or
    /// `expired`.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// ID of the user who approved the token. Empty unless the token is approved.
    #[serde(rename = "userId")]
    #[serde(default = "default_user_id")]
    pub user_id: String,
}

fn default_token_id() -> String {
    "".to_string()
}

fn default_status() -> String {
    "pending".to_string()
}

fn default_user_id() -> String {
    "".to_string()
}

impl QrTokenApproval {
    /// Get token_id
    pub fn token_id(&self) -> &String {
        &self.token_id
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get user_id
    pub fn user_id(&self) -> &String {
        &self.user_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qr_token_approval_creation() {
        let _model = <QrTokenApproval as Default>::default();
        let _ = _model.token_id();
        let _ = _model.status();
        let _ = _model.user_id();
    }

    #[test]
    fn test_qr_token_approval_serialization() {
        let model = <QrTokenApproval as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<QrTokenApproval, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
