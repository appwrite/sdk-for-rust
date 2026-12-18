//! QrToken model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// QR Token
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct QrToken {
    /// QR token ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// QR token creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// QR token secret. Only included when the token is created. Keep it on the
    /// device that is signing in: it reads the token status and, once the token is
    /// approved, it is exchanged for a session with the create session endpoint.
    #[serde(rename = "secret")]
    #[serde(default = "default_secret")]
    pub secret: String,
    /// URL to show as a QR code. It is the URL the token was created with, with
    /// the token ID added as the `tokenId` query parameter.
    #[serde(rename = "url")]
    #[serde(default = "default_url")]
    pub url: String,
    /// Security phrase of the token. Empty if a security phrase was not requested
    /// when creating the token. Show it on both devices so the user can confirm
    /// they match before approving.
    #[serde(rename = "phrase")]
    #[serde(default = "default_phrase")]
    pub phrase: String,
    /// QR token status. Possible values are: `pending`, `approved`, `rejected`, or
    /// `expired`.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// QR token expiration date in ISO 8601 format.
    #[serde(rename = "expire")]
    #[serde(default = "default_expire")]
    pub expire: String,
    /// IP in use when the token was created: the IP of the device that is signing
    /// in.
    #[serde(rename = "ip")]
    #[serde(default = "default_ip")]
    pub ip: String,
    /// Operating system code name. View list of [available
    /// options](https://github.com/appwrite/appwrite/blob/master/docs/lists/os.json).
    #[serde(rename = "osCode")]
    #[serde(default = "default_os_code")]
    pub os_code: String,
    /// Operating system name.
    #[serde(rename = "osName")]
    #[serde(default = "default_os_name")]
    pub os_name: String,
    /// Operating system version.
    #[serde(rename = "osVersion")]
    #[serde(default = "default_os_version")]
    pub os_version: String,
    /// Client type.
    #[serde(rename = "clientType")]
    #[serde(default = "default_client_type")]
    pub client_type: String,
    /// Client code name. View list of [available
    /// options](https://github.com/appwrite/appwrite/blob/master/docs/lists/clients.json).
    #[serde(rename = "clientCode")]
    #[serde(default = "default_client_code")]
    pub client_code: String,
    /// Client name.
    #[serde(rename = "clientName")]
    #[serde(default = "default_client_name")]
    pub client_name: String,
    /// Client version.
    #[serde(rename = "clientVersion")]
    #[serde(default = "default_client_version")]
    pub client_version: String,
    /// Client engine name.
    #[serde(rename = "clientEngine")]
    #[serde(default = "default_client_engine")]
    pub client_engine: String,
    /// Client engine version.
    #[serde(rename = "clientEngineVersion")]
    #[serde(default = "default_client_engine_version")]
    pub client_engine_version: String,
    /// Device name.
    #[serde(rename = "deviceName")]
    #[serde(default = "default_device_name")]
    pub device_name: String,
    /// Device brand name.
    #[serde(rename = "deviceBrand")]
    #[serde(default = "default_device_brand")]
    pub device_brand: String,
    /// Device model name.
    #[serde(rename = "deviceModel")]
    #[serde(default = "default_device_model")]
    pub device_model: String,
    /// Country two-character ISO 3166-1 alpha code.
    #[serde(rename = "countryCode")]
    #[serde(default = "default_country_code")]
    pub country_code: String,
    /// Country name.
    #[serde(rename = "countryName")]
    #[serde(default = "default_country_name")]
    pub country_name: String,
}

fn default_id() -> String {
    "".to_string()
}

fn default_created_at() -> String {
    "".to_string()
}

fn default_secret() -> String {
    "".to_string()
}

fn default_url() -> String {
    "".to_string()
}

fn default_phrase() -> String {
    "".to_string()
}

fn default_status() -> String {
    "pending".to_string()
}

fn default_expire() -> String {
    "".to_string()
}

fn default_ip() -> String {
    "".to_string()
}

fn default_os_code() -> String {
    "".to_string()
}

fn default_os_name() -> String {
    "".to_string()
}

fn default_os_version() -> String {
    "".to_string()
}

fn default_client_type() -> String {
    "".to_string()
}

fn default_client_code() -> String {
    "".to_string()
}

fn default_client_name() -> String {
    "".to_string()
}

fn default_client_version() -> String {
    "".to_string()
}

fn default_client_engine() -> String {
    "".to_string()
}

fn default_client_engine_version() -> String {
    "".to_string()
}

fn default_device_name() -> String {
    "".to_string()
}

fn default_device_brand() -> String {
    "".to_string()
}

fn default_device_model() -> String {
    "".to_string()
}

fn default_country_code() -> String {
    "".to_string()
}

fn default_country_name() -> String {
    "".to_string()
}

impl QrToken {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get created_at
    pub fn created_at(&self) -> &String {
        &self.created_at
    }

    /// Get secret
    pub fn secret(&self) -> &String {
        &self.secret
    }

    /// Get url
    pub fn url(&self) -> &String {
        &self.url
    }

    /// Get phrase
    pub fn phrase(&self) -> &String {
        &self.phrase
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get expire
    pub fn expire(&self) -> &String {
        &self.expire
    }

    /// Get ip
    pub fn ip(&self) -> &String {
        &self.ip
    }

    /// Get os_code
    pub fn os_code(&self) -> &String {
        &self.os_code
    }

    /// Get os_name
    pub fn os_name(&self) -> &String {
        &self.os_name
    }

    /// Get os_version
    pub fn os_version(&self) -> &String {
        &self.os_version
    }

    /// Get client_type
    pub fn client_type(&self) -> &String {
        &self.client_type
    }

    /// Get client_code
    pub fn client_code(&self) -> &String {
        &self.client_code
    }

    /// Get client_name
    pub fn client_name(&self) -> &String {
        &self.client_name
    }

    /// Get client_version
    pub fn client_version(&self) -> &String {
        &self.client_version
    }

    /// Get client_engine
    pub fn client_engine(&self) -> &String {
        &self.client_engine
    }

    /// Get client_engine_version
    pub fn client_engine_version(&self) -> &String {
        &self.client_engine_version
    }

    /// Get device_name
    pub fn device_name(&self) -> &String {
        &self.device_name
    }

    /// Get device_brand
    pub fn device_brand(&self) -> &String {
        &self.device_brand
    }

    /// Get device_model
    pub fn device_model(&self) -> &String {
        &self.device_model
    }

    /// Get country_code
    pub fn country_code(&self) -> &String {
        &self.country_code
    }

    /// Get country_name
    pub fn country_name(&self) -> &String {
        &self.country_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qr_token_creation() {
        let _model = <QrToken as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.secret();
        let _ = _model.url();
        let _ = _model.phrase();
        let _ = _model.status();
        let _ = _model.expire();
        let _ = _model.ip();
        let _ = _model.os_code();
        let _ = _model.os_name();
        let _ = _model.os_version();
        let _ = _model.client_type();
        let _ = _model.client_code();
        let _ = _model.client_name();
        let _ = _model.client_version();
        let _ = _model.client_engine();
        let _ = _model.client_engine_version();
        let _ = _model.device_name();
        let _ = _model.device_brand();
        let _ = _model.device_model();
        let _ = _model.country_code();
        let _ = _model.country_name();
    }

    #[test]
    fn test_qr_token_serialization() {
        let model = <QrToken as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<QrToken, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
