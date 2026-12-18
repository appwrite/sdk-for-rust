//! Account service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Account service allows you to authenticate and manage a user account.
#[derive(Debug, Clone)]
pub struct Account {
    client: Client,
}

impl Account {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Get the currently logged in user.
    pub async fn get(&self) -> crate::error::Result<crate::models::User> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to allow a new user to register a new account in your
    /// project. After the user registration completes successfully, you can use
    /// the
    /// [/account/verfication](https://appwrite.io/docs/references/cloud/client-web/account#createVerification)
    /// route to start verifying the user email address. To allow the new user to
    /// login to their new account, you need to create a new [account
    /// session](https://appwrite.io/docs/references/cloud/client-web/account#createEmailSession).
    pub async fn create(
        &self,
        user_id: impl Into<String>,
        email: impl Into<String>,
        password: impl Into<String>,
        name: Option<&str>,
    ) -> crate::error::Result<crate::models::User> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("email".to_string(), json!(email.into()));
        params.insert("password".to_string(), json!(password.into()));
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of the OAuth2 consents the current user has given to third-party
    /// apps.
    pub async fn list_consents(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::Oauth2ConsentList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/consents".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get an OAuth2 consent the current user has given to a third-party app by
    /// its unique ID.
    pub async fn get_consent(
        &self,
        consent_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Oauth2Consent> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let consent_id = consent_id.into();
        if consent_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"consentId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/consents/{consentId}"
            .to_string()
            .replace("{consentId}", &Client::encode_path(&consent_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete an OAuth2 consent by its unique ID. All token families issued under
    /// the consent are revoked, and the app must ask for consent again to regain
    /// access.
    pub async fn delete_consent(&self, consent_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let consent_id = consent_id.into();
        if consent_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"consentId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/consents/{consentId}"
            .to_string()
            .replace("{consentId}", &Client::encode_path(&consent_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of the token families issued under an OAuth2 consent. Each entry
    /// represents one authorized device or session; the token secrets themselves
    /// are never returned.
    pub async fn list_consent_tokens(
        &self,
        consent_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::Oauth2ConsentTokenList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let consent_id = consent_id.into();
        if consent_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"consentId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/consents/{consentId}/tokens"
            .to_string()
            .replace("{consentId}", &Client::encode_path(&consent_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a token family issued under an OAuth2 consent by its unique ID. The
    /// token secrets themselves are never returned.
    pub async fn get_consent_token(
        &self,
        consent_id: impl Into<String>,
        token_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Oauth2ConsentToken> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let consent_id = consent_id.into();
        if consent_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"consentId\"",
                None,
                String::new(),
            ));
        }

        let token_id = token_id.into();
        if token_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"tokenId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/consents/{consentId}/tokens/{tokenId}"
            .to_string()
            .replace("{consentId}", &Client::encode_path(&consent_id))
            .replace("{tokenId}", &Client::encode_path(&token_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a token family issued under an OAuth2 consent by its unique ID. The
    /// access and refresh tokens of the family stop working immediately; other
    /// token families and the consent itself are unaffected.
    pub async fn delete_consent_token(
        &self,
        consent_id: impl Into<String>,
        token_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let consent_id = consent_id.into();
        if consent_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"consentId\"",
                None,
                String::new(),
            ));
        }

        let token_id = token_id.into();
        if token_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"tokenId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/consents/{consentId}/tokens/{tokenId}"
            .to_string()
            .replace("{consentId}", &Client::encode_path(&consent_id))
            .replace("{tokenId}", &Client::encode_path(&token_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create an account switching device. A device is a container, scoped to one
    /// browser or app install, that holds multiple sessions and tracks which one
    /// is active. Once a device exists, session creation endpoints attach the new
    /// session to it automatically, so a single browser can stay signed in to
    /// several accounts and switch between them. A device holds at most one
    /// session per user: signing in again as a user it already holds replaces that
    /// user's session. The device lives as long as its newest session.
    ///
    /// The device secret is returned in a cookie. Run this on app start: if the
    /// browser already has a valid device, the existing one is returned with the
    /// same status code instead of an error, so it is always safe to call.
    ///
    /// Every session that joins the device rotates the device secret and re-issues
    /// the cookie, so an earlier copy of the secret stops working. A client that
    /// keeps the secret itself, rather than relying on the cookie, must replace it
    /// from each session response.
    pub async fn create_device(&self) -> crate::error::Result<crate::models::Device> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/devices".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the account switching device for the current browser, including every
    /// session it holds, the name of the user each session belongs to, and the ID
    /// of the active session. Use the string 'current' to reference the current
    /// browser's device.
    pub async fn get_device(
        &self,
        device_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Device> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let device_id = device_id.into();
        if device_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"deviceId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/devices/{deviceId}"
            .to_string()
            .replace("{deviceId}", &Client::encode_path(&device_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete the account switching device for the current browser. Every session
    /// the device holds is signed out, each firing its own session delete event,
    /// the device is removed, and both the device and session cookies are cleared.
    /// Use the string 'current' to reference the current browser's device.
    pub async fn delete_device(&self, device_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let device_id = device_id.into();
        if device_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"deviceId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/devices/{deviceId}"
            .to_string()
            .replace("{deviceId}", &Client::encode_path(&device_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Switch the active account on an account switching device to one of the
    /// sessions it holds. The chosen session becomes active and its secret is
    /// written to the browser's session cookie, so subsequent requests
    /// authenticate as that account. Use the string 'current' to reference the
    /// current browser's device.
    ///
    /// Switching rotates the chosen session's secret. Any other holder of that
    /// session, such as a copy kept elsewhere, stops working, so a session should
    /// not be shared across devices.
    pub async fn update_device_session(
        &self,
        device_id: impl Into<String>,
        session_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Session> {
        let mut params = HashMap::new();
        params.insert("sessionId".to_string(), json!(session_id.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let device_id = device_id.into();
        if device_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"deviceId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/devices/{deviceId}/session"
            .to_string()
            .replace("{deviceId}", &Client::encode_path(&device_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update currently logged in user account email address. After changing user
    /// address, the user confirmation status will get reset. A new confirmation
    /// email is not sent automatically however you can use the send confirmation
    /// email endpoint again to send the confirmation email. For security measures,
    /// user password is required to complete this request.
    /// This endpoint can also be used to convert an anonymous account to a normal
    /// one, by passing an email address and a new password.
    pub async fn update_email(
        &self,
        email: impl Into<String>,
        password: impl Into<String>,
    ) -> crate::error::Result<crate::models::User> {
        let mut params = HashMap::new();
        params.insert("email".to_string(), json!(email.into()));
        params.insert("password".to_string(), json!(password.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/email".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the list of identities for the currently logged in user.
    pub async fn list_identities(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::IdentityList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/identities".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete an identity by its unique ID.
    pub async fn delete_identity(
        &self,
        identity_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let identity_id = identity_id.into();
        if identity_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"identityId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/identities/{identityId}"
            .to_string()
            .replace("{identityId}", &Client::encode_path(&identity_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the team memberships of the currently logged in user.
    pub async fn list_memberships(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::MembershipList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/memberships".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Enable or disable MFA on an account.
    pub async fn update_mfa(&self, mfa: bool) -> crate::error::Result<crate::models::User> {
        let mut params = HashMap::new();
        params.insert("mfa".to_string(), json!(mfa));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Add an authenticator app to be used as an MFA factor. Verify the
    /// authenticator using the [verify
    /// authenticator](/docs/references/cloud/client-web/account#updateMfaAuthenticator)
    /// method.
    pub async fn create_mfa_authenticator(
        &self,
        r#type: crate::enums::AuthenticatorType,
    ) -> crate::error::Result<crate::models::MfaType> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/authenticators/{type}"
            .to_string()
            .replace("{type}", &Client::encode_path(&r#type.to_string()));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Verify an authenticator app after adding it using the [add
    /// authenticator](/docs/references/cloud/client-web/account#createMfaAuthenticator)
    /// method.
    pub async fn update_mfa_authenticator(
        &self,
        r#type: crate::enums::AuthenticatorType,
        otp: impl Into<String>,
    ) -> crate::error::Result<crate::models::User> {
        let mut params = HashMap::new();
        params.insert("otp".to_string(), json!(otp.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/authenticators/{type}"
            .to_string()
            .replace("{type}", &Client::encode_path(&r#type.to_string()));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete an authenticator for a user by ID.
    pub async fn delete_mfa_authenticator(
        &self,
        r#type: crate::enums::AuthenticatorType,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/authenticators/{type}"
            .to_string()
            .replace("{type}", &Client::encode_path(&r#type.to_string()));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Begin the process of MFA verification after sign-in. Finish the flow with
    /// [updateMfaChallenge](/docs/references/cloud/client-web/account#updateMfaChallenge)
    /// method.
    pub async fn create_mfa_challenge(
        &self,
        factor: crate::enums::AuthenticationFactor,
    ) -> crate::error::Result<crate::models::MfaChallenge> {
        let mut params = HashMap::new();
        params.insert("factor".to_string(), json!(factor));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/challenges".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Complete the MFA challenge by providing the one-time password. Finish the
    /// process of MFA verification by providing the one-time password. To begin
    /// the flow, use
    /// [createMfaChallenge](/docs/references/cloud/client-web/account#createMfaChallenge)
    /// method.
    pub async fn update_mfa_challenge(
        &self,
        challenge_id: impl Into<String>,
        otp: impl Into<String>,
    ) -> crate::error::Result<crate::models::Session> {
        let mut params = HashMap::new();
        params.insert("challengeId".to_string(), json!(challenge_id.into()));
        params.insert("otp".to_string(), json!(otp.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/challenges".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// List the factors available on the account to be used as a MFA challange.
    pub async fn list_mfa_factors(&self) -> crate::error::Result<crate::models::MfaFactors> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/factors".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get recovery codes that can be used as backup for MFA flow. Before getting
    /// codes, they must be generated using
    /// [createMfaRecoveryCodes](/docs/references/cloud/client-web/account#createMfaRecoveryCodes)
    /// method. An OTP challenge is required to read recovery codes.
    pub async fn get_mfa_recovery_codes(
        &self,
    ) -> crate::error::Result<crate::models::MfaRecoveryCodes> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/recovery-codes".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Generate recovery codes as backup for MFA flow. It's recommended to
    /// generate and show them immediately after the user successfully adds their
    /// authenticator. Once MFA is enabled on the account, a recent MFA challenge
    /// is required to generate them. Recovery codes can be used as a MFA
    /// verification type in
    /// [createMfaChallenge](/docs/references/cloud/client-web/account#createMfaChallenge)
    /// method.
    pub async fn create_mfa_recovery_codes(
        &self,
    ) -> crate::error::Result<crate::models::MfaRecoveryCodes> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/recovery-codes".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Regenerate recovery codes that can be used as backup for MFA flow. Before
    /// regenerating codes, they must be first generated using
    /// [createMfaRecoveryCodes](/docs/references/cloud/client-web/account#createMfaRecoveryCodes)
    /// method. An OTP challenge is required to regenreate recovery codes.
    pub async fn update_mfa_recovery_codes(
        &self,
    ) -> crate::error::Result<crate::models::MfaRecoveryCodes> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/mfa/recovery-codes".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update currently logged in user account name.
    pub async fn update_name(
        &self,
        name: impl Into<String>,
    ) -> crate::error::Result<crate::models::User> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/name".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the list of verified passkeys registered by the currently logged in
    /// user.
    pub async fn list_passkeys(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::PasskeyList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/passkeys".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Start registering a passkey for the currently logged in user. The session
    /// must have signed in or completed an MFA challenge within the last 10
    /// minutes. Pass the returned `publicKey` options to
    /// `navigator.credentials.create()`, then complete the registration with
    /// [Update passkey
    /// verification](/docs/references/cloud/client-web/account#updatePasskeyVerification).
    /// The passkey stays pending until verified, and the challenge expires after 5
    /// minutes.
    pub async fn create_passkey(
        &self,
        passkey_id: Option<&str>,
        name: Option<&str>,
    ) -> crate::error::Result<crate::models::PasskeyChallenge> {
        let mut params = HashMap::new();
        if let Some(value) = passkey_id {
            params.insert("passkeyId".to_string(), json!(value));
        }
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/passkeys".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a verified passkey of the currently logged in user by its unique ID.
    pub async fn get_passkey(
        &self,
        passkey_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Passkey> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let passkey_id = passkey_id.into();
        if passkey_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"passkeyId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/passkeys/{passkeyId}"
            .to_string()
            .replace("{passkeyId}", &Client::encode_path(&passkey_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Rename a passkey of the currently logged in user.
    pub async fn update_passkey(
        &self,
        passkey_id: impl Into<String>,
        name: impl Into<String>,
    ) -> crate::error::Result<crate::models::Passkey> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let passkey_id = passkey_id.into();
        if passkey_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"passkeyId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/passkeys/{passkeyId}"
            .to_string()
            .replace("{passkeyId}", &Client::encode_path(&passkey_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a passkey from the currently logged in user. The passkey can no
    /// longer be used to sign in, although it may remain stored on the user's
    /// device. The session must have signed in or completed an MFA challenge
    /// within the last 10 minutes.
    pub async fn delete_passkey(&self, passkey_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let passkey_id = passkey_id.into();
        if passkey_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"passkeyId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/passkeys/{passkeyId}"
            .to_string()
            .replace("{passkeyId}", &Client::encode_path(&passkey_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Complete a passkey registration started with [Create
    /// passkey](/docs/references/cloud/client-web/account#createPasskey). Pass the
    /// JSON form of the credential returned by `navigator.credentials.create()`,
    /// for example `credential.toJSON()`. Each registration can be verified once;
    /// a failed attempt requires starting it again.
    pub async fn update_passkey_verification(
        &self,
        passkey_id: impl Into<String>,
        credential: serde_json::Value,
    ) -> crate::error::Result<crate::models::Passkey> {
        let mut params = HashMap::new();
        params.insert("credential".to_string(), json!(credential));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let passkey_id = passkey_id.into();
        if passkey_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"passkeyId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/passkeys/{passkeyId}/verification"
            .to_string()
            .replace("{passkeyId}", &Client::encode_path(&passkey_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update currently logged in user password. For validation, user is required
    /// to pass in the new password, and the old password. For users created with
    /// OAuth, Team Invites and Magic URL, oldPassword is optional.
    pub async fn update_password(
        &self,
        password: impl Into<String>,
        old_password: Option<&str>,
    ) -> crate::error::Result<crate::models::User> {
        let mut params = HashMap::new();
        params.insert("password".to_string(), json!(password.into()));
        if let Some(value) = old_password {
            params.insert("oldPassword".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/password".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the currently logged in user's phone number. After updating the
    /// phone number, the phone verification status will be reset. A confirmation
    /// SMS is not sent automatically, however you can use the [POST
    /// /account/verification/phone](https://appwrite.io/docs/references/cloud/client-web/account#createPhoneVerification)
    /// endpoint to send a confirmation SMS.
    pub async fn update_phone(
        &self,
        phone: impl Into<String>,
        password: impl Into<String>,
    ) -> crate::error::Result<crate::models::User> {
        let mut params = HashMap::new();
        params.insert("phone".to_string(), json!(phone.into()));
        params.insert("password".to_string(), json!(password.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/phone".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the preferences as a key-value object for the currently logged in user.
    pub async fn get_prefs(&self) -> crate::error::Result<crate::models::Preferences> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/prefs".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update currently logged in user account preferences. The object you pass is
    /// stored as is, and replaces any previous value. The maximum allowed prefs
    /// size is 64kB and throws error if exceeded.
    pub async fn update_prefs(
        &self,
        prefs: serde_json::Value,
    ) -> crate::error::Result<crate::models::User> {
        let mut params = HashMap::new();
        params.insert("prefs".to_string(), json!(prefs));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/prefs".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Sends the user an email with a temporary secret key for password reset.
    /// When the user clicks the confirmation link he is redirected back to your
    /// app password reset URL with the secret key and email address values
    /// attached to the URL query string. Use the query string params to submit a
    /// request to the [PUT
    /// /account/recovery](https://appwrite.io/docs/references/cloud/client-web/account#updateRecovery)
    /// endpoint to complete the process. The verification link sent to the user's
    /// email address is valid for 1 hour.
    pub async fn create_recovery(
        &self,
        email: impl Into<String>,
        url: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("email".to_string(), json!(email.into()));
        params.insert("url".to_string(), json!(url.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/recovery".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to complete the user account password reset. Both the
    /// **userId** and **secret** arguments will be passed as query parameters to
    /// the redirect URL you have provided when sending your request to the [POST
    /// /account/recovery](https://appwrite.io/docs/references/cloud/client-web/account#createRecovery)
    /// endpoint.
    ///
    /// Please note that in order to avoid a [Redirect
    /// Attack](https://github.com/OWASP/CheatSheetSeries/blob/master/cheatsheets/Unvalidated_Redirects_and_Forwards_Cheat_Sheet.md)
    /// the only valid redirect URLs are the ones from domains you have set when
    /// adding your platforms in the console interface.
    ///
    /// The new password must satisfy the project's enabled password policies,
    /// including custom deny lists. Dictionary entries match the entire password
    /// case-sensitively; personal-data terms match substrings case-insensitively.
    /// Personal-data validation runs after token verification against the
    /// recovered user's ID, name, email, and phone, closing the previous recovery
    /// gap for profile-based checks. A rejected password leaves the existing
    /// credentials unchanged and the recovery token usable.
    pub async fn update_recovery(
        &self,
        user_id: impl Into<String>,
        secret: impl Into<String>,
        password: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        params.insert("password".to_string(), json!(password.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/recovery".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to send a 6-digit password recovery code to the user's
    /// email address. Unlike
    /// [createRecovery](https://appwrite.io/docs/references/cloud/client-web/account#createRecovery),
    /// this method requires no redirect URL, which makes it suitable for mobile
    /// and desktop apps that cannot host a recovery page. Learn more about how to
    /// [complete the recovery
    /// process](https://appwrite.io/docs/references/cloud/client-web/account#updateRecoveryOTP).
    /// The code sent to the user's email address is valid for 15 minutes.
    ///
    /// Enable the **phrase** parameter to include a randomly generated security
    /// phrase in both the email and the response. Showing that phrase in your app
    /// lets the user confirm the email genuinely came from your request, which
    /// helps protect against phishing.
    pub async fn create_recovery_otp(
        &self,
        email: impl Into<String>,
        phrase: Option<bool>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("email".to_string(), json!(email.into()));
        if let Some(value) = phrase {
            params.insert("phrase".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/recovery/otp".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to complete the user password recovery process using the
    /// 6-digit code that was emailed by
    /// [createRecoveryOTP](https://appwrite.io/docs/references/cloud/client-web/account#createRecoveryOTP).
    /// Pass the token's `$id` that createRecoveryOTP returned as **tokenId**,
    /// along with the **secret** code from the email and the new **password** to
    /// set. If confirmed, this route will return a 200 status code, the code is
    /// consumed and the user's password is updated.
    ///
    /// The new password must satisfy the project's enabled password policies,
    /// including custom deny lists. Dictionary entries match the entire password
    /// case-sensitively; personal-data terms match substrings case-insensitively.
    /// Personal-data validation runs after token verification against the
    /// recovered user's ID, name, email, and phone, closing the previous recovery
    /// gap for profile-based checks. A rejected password leaves the existing
    /// credentials unchanged and the recovery token usable.
    pub async fn update_recovery_otp(
        &self,
        token_id: impl Into<String>,
        secret: impl Into<String>,
        password: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("tokenId".to_string(), json!(token_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        params.insert("password".to_string(), json!(password.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/recovery/otp".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the list of active sessions across different devices for the currently
    /// logged in user.
    pub async fn list_sessions(
        &self,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::SessionList> {
        let mut params = HashMap::new();
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete all sessions from the user account and remove any sessions cookies
    /// from the end client. Pass `current` as false to keep the session making the
    /// request and sign out of every other session.
    pub async fn delete_sessions(&self, current: Option<bool>) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        if let Some(value) = current {
            params.insert("current".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions".to_string();

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to allow a new user to register an anonymous account in
    /// your project. This route will also create a new session for the user. To
    /// allow the new user to convert an anonymous account to a normal account, you
    /// need to update its [email and
    /// password](https://appwrite.io/docs/references/cloud/client-web/account#updateEmail)
    /// or create an [OAuth2
    /// session](https://appwrite.io/docs/references/cloud/client-web/account#CreateOAuth2Session).
    pub async fn create_anonymous_session(&self) -> crate::error::Result<crate::models::Session> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions/anonymous".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Allow the user to login into their account by providing a valid email and
    /// password combination. This route will create a new session for the user.
    /// Use the optional `duration` parameter to create a shorter session, for
    /// example when the user doesn't choose "remember me". It must be at least 60
    /// seconds and cannot exceed the project maximum session length.
    ///
    /// A user is limited to 10 active sessions at a time by default. [Learn more
    /// about session
    /// limits](https://appwrite.io/docs/authentication-security#limits).
    pub async fn create_email_password_session(
        &self,
        email: impl Into<String>,
        password: impl Into<String>,
        duration: Option<i64>,
    ) -> crate::error::Result<crate::models::Session> {
        let mut params = HashMap::new();
        params.insert("email".to_string(), json!(email.into()));
        params.insert("password".to_string(), json!(password.into()));
        if let Some(value) = duration {
            params.insert("duration".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions/email".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Allow the user to login to their account using an OpenID Connect ID token
    /// obtained natively from the OAuth2 provider, for example via Google
    /// Credential Manager on Android or Sign in with Apple on iOS. No browser or
    /// redirect is involved: the ID token is verified against the provider's
    /// published signing keys and a session is created in a single request.
    ///
    /// Native sign-in is switched on per provider with its nativeEnabled setting.
    /// It is independent of the browser-based flow's enabled setting, which has no
    /// effect on this endpoint. The token's audience must match the provider's
    /// configured client ID or one of its native client IDs; tokens issued for any
    /// other client ID are rejected. For Sign in with Apple, register your app's
    /// bundle ID as a native client ID. For Google, the web client ID used by
    /// Credential Manager is usually the configured client ID; add your Android
    /// and iOS client IDs as native client IDs if your app requests tokens for
    /// them.
    ///
    /// Pass the raw nonce used when requesting the ID token so it can be validated
    /// against the token's nonce claim. When signing in with Apple, the nonce is
    /// required: hash it with SHA-256 before passing it to the Apple SDK, and send
    /// the raw value here - Apple tokens requested without a nonce are rejected.
    /// For Google the nonce is optional: it is validated whenever the token
    /// carries one, and ignored when the provider issued the token without one.
    /// Apple only returns the user's name on the first authorization, and never
    /// inside the ID token - capture it on the client and pass it via the name
    /// parameter.
    ///
    /// If there is already an active session, the new session will be attached to
    /// the logged-in account. If there are no active sessions, the server will
    /// attempt to look for a user with the same email address as the verified
    /// email received from the provider and attach the new session to the existing
    /// user. If no matching user is found - the server will create a new user.
    ///
    /// This flow does not return provider refresh tokens. You may pass an access
    /// token the provider handed your client, along with its lifetime, to store it
    /// on the session - but Appwrite cannot renew it once it expires. If your app
    /// needs long-lived access to provider APIs, use the browser-based OAuth2 flow
    /// instead.
    ///
    /// A user is limited to 10 active sessions at a time by default. [Learn more
    /// about session
    /// limits](https://appwrite.io/docs/authentication-security#limits).
    pub async fn create_id_token_session(
        &self,
        provider: crate::enums::IdTokenProvider,
        id_token: impl Into<String>,
        nonce: Option<&str>,
        access_token: Option<&str>,
        access_token_expiry: Option<i64>,
        name: Option<&str>,
    ) -> crate::error::Result<crate::models::Session> {
        let mut params = HashMap::new();
        params.insert("provider".to_string(), json!(provider));
        params.insert("idToken".to_string(), json!(id_token.into()));
        if let Some(value) = nonce {
            params.insert("nonce".to_string(), json!(value));
        }
        if let Some(value) = access_token {
            params.insert("accessToken".to_string(), json!(value));
        }
        if let Some(value) = access_token_expiry {
            params.insert("accessTokenExpiry".to_string(), json!(value));
        }
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions/id-token".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Allow the user to login into their account by providing the username and
    /// password they use in the project's LDAP directory. The directory verifies
    /// the password; on the first sign-in an account is created from the directory
    /// entry, and on later sign-ins the name, email and phone follow the
    /// directory. This endpoint requires LDAP to be configured and enabled for the
    /// project. A user is limited to 10 active sessions at a time by default.
    /// [Learn more about session
    /// limits](https://appwrite.io/docs/authentication-security#limits).
    pub async fn create_ldap_session(
        &self,
        username: impl Into<String>,
        password: impl Into<String>,
        duration: Option<i64>,
    ) -> crate::error::Result<crate::models::Session> {
        let mut params = HashMap::new();
        params.insert("username".to_string(), json!(username.into()));
        params.insert("password".to_string(), json!(password.into()));
        if let Some(value) = duration {
            params.insert("duration".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions/ldap".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to create a session from token. Provide the **userId**
    /// and **secret** parameters from the successful response of authentication
    /// flows initiated by token creation. For example, magic URL and phone login.
    /// The **userId** can be the account's ID, or the `$id` of the token a token
    /// creation method returned. A secret only works with its own token, or with
    /// the account's ID.
    pub async fn update_magic_url_session(
        &self,
        user_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::Session> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions/magic-url".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to create a session from token. Provide the **userId**
    /// and **secret** parameters from the successful response of authentication
    /// flows initiated by token creation. For example, magic URL and phone login.
    /// The **userId** can be the account's ID, or the `$id` of the token a token
    /// creation method returned. A secret only works with its own token, or with
    /// the account's ID.
    pub async fn update_phone_session(
        &self,
        user_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::Session> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions/phone".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to create a session from token. Provide the **tokenId**
    /// and **secret** parameters from authentication flows initiated by token
    /// creation: the token's `$id` from email and phone token creation, or the
    /// `tokenId` and `secret` query parameters a magic URL or OAuth2 token
    /// redirect adds. A secret only works with its own token. **tokenId** replaces
    /// the earlier **userId** parameter, which the API still accepts in its place.
    pub async fn create_session(
        &self,
        token_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::Session> {
        let mut params = HashMap::new();
        params.insert("tokenId".to_string(), json!(token_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/sessions/token".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to get a logged in user's session using a Session ID.
    /// Inputting 'current' will return the current session being used.
    pub async fn get_session(
        &self,
        session_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Session> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let session_id = session_id.into();
        if session_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sessionId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/sessions/{sessionId}"
            .to_string()
            .replace("{sessionId}", &Client::encode_path(&session_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to extend a session's length. Extending a session is
    /// useful when session expiry is short. If the session was created using an
    /// OAuth provider, this endpoint refreshes the access token from the provider.
    pub async fn update_session(
        &self,
        session_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Session> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let session_id = session_id.into();
        if session_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sessionId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/sessions/{sessionId}"
            .to_string()
            .replace("{sessionId}", &Client::encode_path(&session_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Logout the user. Use 'current' as the session ID to logout on this device,
    /// use a session ID to logout on another device. If you're looking to logout
    /// the user on all devices, use [Delete
    /// Sessions](https://appwrite.io/docs/references/cloud/client-web/account#deleteSessions)
    /// instead.
    pub async fn delete_session(&self, session_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let session_id = session_id.into();
        if session_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sessionId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/sessions/{sessionId}"
            .to_string()
            .replace("{sessionId}", &Client::encode_path(&session_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Block the currently logged in user account. Behind the scene, the user
    /// record is not deleted but permanently blocked from any access. To
    /// completely delete a user, use the Users API instead.
    pub async fn update_status(&self) -> crate::error::Result<crate::models::User> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/status".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Sends the user an email with a secret key for creating a session. If the
    /// email address has never been used, a **new account is created** using the
    /// provided `userId`. Otherwise, the existing account keeps its own ID, and
    /// the response doesn't reveal whether the address has an account. Then, the
    /// user will receive an email with the one-time password. Pass the returned
    /// token's `$id` as **tokenId**, with the secret, in a request to the [POST
    /// /v1/account/sessions/token](https://appwrite.io/docs/references/cloud/client-web/account#createSession)
    /// endpoint to complete the login process. The secret sent to the user's email
    /// is valid for 15 minutes.
    ///
    /// A user is limited to 10 active sessions at a time by default. [Learn more
    /// about session
    /// limits](https://appwrite.io/docs/authentication-security#limits).
    pub async fn create_email_token(
        &self,
        user_id: impl Into<String>,
        email: impl Into<String>,
        phrase: Option<bool>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("email".to_string(), json!(email.into()));
        if let Some(value) = phrase {
            params.insert("phrase".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/tokens/email".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Sends the user an email with a secret key for creating a session. If the
    /// email address has never been used, a new user is created with the provided
    /// `userId`. Otherwise, the existing account keeps its own ID, and the
    /// response doesn't reveal whether the address has an account. When the user
    /// clicks the link in the email, the user is redirected back to the URL you
    /// provided with the `tokenId` and `secret` values attached to the URL query
    /// string. Pass them as **tokenId** and **secret** to submit a request to the
    /// [POST
    /// /v1/account/sessions/token](https://appwrite.io/docs/references/cloud/client-web/account#createSession)
    /// endpoint to complete the login process. The link sent to the user's email
    /// address is valid for 1 hour.
    ///
    /// A user is limited to 10 active sessions at a time by default. [Learn more
    /// about session
    /// limits](https://appwrite.io/docs/authentication-security#limits).
    pub async fn create_magic_url_token(
        &self,
        user_id: impl Into<String>,
        email: impl Into<String>,
        url: Option<&str>,
        phrase: Option<bool>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("email".to_string(), json!(email.into()));
        if let Some(value) = url {
            params.insert("url".to_string(), json!(value));
        }
        if let Some(value) = phrase {
            params.insert("phrase".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/tokens/magic-url".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Allow the user to login to their account using the OAuth2 provider of their
    /// choice. Each OAuth2 provider should be enabled from the Appwrite console
    /// first. Use the success and failure arguments to provide a redirect URL's
    /// back to your app when login is completed.
    ///
    /// If authentication succeeds, the `tokenId` and `secret` of a token will be
    /// appended to the success URL as query parameters. Pass them as **tokenId**
    /// and **secret** to the [Create
    /// session](https://appwrite.io/docs/references/cloud/client-web/account#createSession)
    /// endpoint to create a new session.
    ///
    /// If there is already an active session, the OAuth2 identity is attached to
    /// the logged-in account and that session stays active until the token is
    /// exchanged for a new one.
    ///
    /// A user is limited to 10 active sessions at a time by default. [Learn more
    /// about session
    /// limits](https://appwrite.io/docs/authentication-security#limits).
    pub async fn create_o_auth2_token(
        &self,
        provider: crate::enums::OAuthProvider,
        success: Option<&str>,
        failure: Option<&str>,
        scopes: Option<Vec<String>>,
        state: Option<&str>,
    ) -> crate::error::Result<String> {
        let mut params = HashMap::new();
        if let Some(value) = success {
            params.insert("success".to_string(), json!(value));
        }
        if let Some(value) = failure {
            params.insert("failure".to_string(), json!(value));
        }
        if let Some(value) = scopes {
            params.insert(
                "scopes".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = state {
            params.insert("state".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "text/html".to_string());

        let path = "/account/tokens/oauth2/{provider}"
            .to_string()
            .replace("{provider}", &Client::encode_path(&provider.to_string()));

        self.client
            .call_location(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Start signing in with a passkey. No email or user ID is needed: pass the
    /// returned `publicKey` options to `navigator.credentials.get()` and the user
    /// picks one of their passkeys. Then call [Update passkey
    /// token](/docs/references/cloud/client-web/account#updatePasskeyToken) with
    /// the credential to receive a token, and exchange it with [Create
    /// session](/docs/references/cloud/client-web/account#createSession). The
    /// challenge expires after 5 minutes.
    pub async fn create_passkey_token(
        &self,
    ) -> crate::error::Result<crate::models::PasskeyChallenge> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/tokens/passkey".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Complete a passkey sign-in started with [Create passkey
    /// token](/docs/references/cloud/client-web/account#createPasskeyToken). Pass
    /// the challenge ID and the JSON form of the credential returned by
    /// `navigator.credentials.get()`, for example `credential.toJSON()`. The
    /// returned token includes its secret and expires after 1 minute: exchange it
    /// for a session with [Create
    /// session](/docs/references/cloud/client-web/account#createSession). Passkeys
    /// require user verification, so the session also satisfies MFA. Each
    /// challenge can only be used once.
    pub async fn update_passkey_token(
        &self,
        challenge_id: impl Into<String>,
        credential: serde_json::Value,
    ) -> crate::error::Result<crate::models::TokenSecret> {
        let mut params = HashMap::new();
        params.insert("challengeId".to_string(), json!(challenge_id.into()));
        params.insert("credential".to_string(), json!(credential));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/tokens/passkey".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Sends the user an SMS with a secret key for creating a session. If the
    /// phone number has never been used, a new user is created with the provided
    /// `userId`. Otherwise, the existing account keeps its own ID, and the
    /// response doesn't reveal whether the number has an account. Pass the
    /// returned token's `$id` as **tokenId**, with the secret, in a request to the
    /// [POST
    /// /v1/account/sessions/token](https://appwrite.io/docs/references/cloud/client-web/account#createSession)
    /// endpoint to complete the login process. The secret sent to the user's phone
    /// is valid for 15 minutes.
    ///
    /// A user is limited to 10 active sessions at a time by default. [Learn more
    /// about session
    /// limits](https://appwrite.io/docs/authentication-security#limits).
    pub async fn create_phone_token(
        &self,
        user_id: impl Into<String>,
        phone: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("phone".to_string(), json!(phone.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/tokens/phone".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Start signing in on this device by approving the sign-in from another
    /// device where the user is already signed in. Show the returned `url` as a QR
    /// code, for example with the [QR code
    /// avatar](/docs/references/cloud/client-web/avatars#getQR), and keep the
    /// returned `secret` on this device. The signed-in device scans the code,
    /// reads the request with [Get QR
    /// token](/docs/references/cloud/client-web/account#getQRToken) and approves
    /// or rejects it with [Update QR token
    /// status](/docs/references/cloud/client-web/account#updateQRTokenStatus).
    /// Meanwhile, poll [Get QR token
    /// status](/docs/references/cloud/client-web/account#getQRTokenStatus) with
    /// the token ID and secret, or subscribe to the `qrTokens.{tokenId}`
    /// [Realtime](/docs/apis/realtime) channel. Once the status is `approved`,
    /// exchange the token ID and secret for a session with [Create
    /// session](/docs/references/cloud/client-web/account#createSession). The
    /// token expires after 5 minutes.
    pub async fn create_qr_token(
        &self,
        url: impl Into<String>,
        phrase: Option<bool>,
    ) -> crate::error::Result<crate::models::QrToken> {
        let mut params = HashMap::new();
        params.insert("url".to_string(), json!(url.into()));
        if let Some(value) = phrase {
            params.insert("phrase".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/tokens/qr".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a QR token by its unique ID, as the signed-in user who scanned its QR
    /// code. The response describes the device asking to be signed in, its IP,
    /// country, browser and operating system, and the security phrase if one was
    /// requested. Show these to the user before they approve or reject the sign-in
    /// with [Update QR token
    /// status](/docs/references/cloud/client-web/account#updateQRTokenStatus). The
    /// secret is never included.
    pub async fn get_qr_token(
        &self,
        token_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::QrToken> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let token_id = token_id.into();
        if token_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"tokenId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/tokens/qr/{tokenId}"
            .to_string()
            .replace("{tokenId}", &Client::encode_path(&token_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the status of a QR token from the device that created it, using the
    /// token ID and the secret returned by [Create QR
    /// token](/docs/references/cloud/client-web/account#createQRToken). Poll this
    /// endpoint every few seconds while the QR code is shown, or subscribe to the
    /// `qrTokens.{tokenId}` [Realtime](/docs/apis/realtime) channel and call it
    /// once after each time you connect, to catch a decision made before you were
    /// listening. The status is `pending` until the signed-in user decides, then
    /// `approved` or `rejected`, and `expired` if nobody decided in time. Once it
    /// is `approved`, the response includes the ID of the user who approved, and
    /// the token ID and secret can be exchanged for a session with [Create
    /// session](/docs/references/cloud/client-web/account#createSession).
    pub async fn get_qr_token_status(
        &self,
        token_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::QrTokenApproval> {
        let mut params = HashMap::new();
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let token_id = token_id.into();
        if token_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"tokenId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/tokens/qr/{tokenId}/status"
            .to_string()
            .replace("{tokenId}", &Client::encode_path(&token_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Approve or reject a QR token as the signed-in user. Approving lets the
    /// device that created the token sign in as this user: it exchanges the token
    /// ID and its secret for a session with [Create
    /// session](/docs/references/cloud/client-web/account#createSession). If the
    /// user has MFA enabled, they can only approve from a session that completed
    /// it, and the new session does not ask for a second factor again. Only a
    /// pending token that has not expired can be updated, and the first decision
    /// is final. Before approving, show the user the device details from [Get QR
    /// token](/docs/references/cloud/client-web/account#getQRToken).
    pub async fn update_qr_token_status(
        &self,
        token_id: impl Into<String>,
        status: crate::enums::QRTokenStatus,
    ) -> crate::error::Result<crate::models::QrToken> {
        let mut params = HashMap::new();
        params.insert("status".to_string(), json!(status));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let token_id = token_id.into();
        if token_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"tokenId\"",
                None,
                String::new(),
            ));
        }

        let path = "/account/tokens/qr/{tokenId}/status"
            .to_string()
            .replace("{tokenId}", &Client::encode_path(&token_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to send a verification message to your user email address
    /// to confirm they are the valid owners of that address. Both the **userId**
    /// and **secret** arguments will be passed as query parameters to the URL you
    /// have provided to be attached to the verification email. The provided URL
    /// should redirect the user back to your app and allow you to complete the
    /// verification process by verifying both the **userId** and **secret**
    /// parameters. Learn more about how to [complete the verification
    /// process](https://appwrite.io/docs/references/cloud/client-web/account#updateVerification).
    /// The verification link sent to the user's email address is valid for 1 hour.
    ///
    /// Please note that in order to avoid a [Redirect
    /// Attack](https://github.com/OWASP/CheatSheetSeries/blob/master/cheatsheets/Unvalidated_Redirects_and_Forwards_Cheat_Sheet.md),
    /// the only valid redirect URLs are the ones from domains you have set when
    /// adding your platforms in the console interface.
    pub async fn create_email_verification(
        &self,
        url: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("url".to_string(), json!(url.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/verifications/email".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to send a verification message to your user email address
    /// to confirm they are the valid owners of that address. Both the **userId**
    /// and **secret** arguments will be passed as query parameters to the URL you
    /// have provided to be attached to the verification email. The provided URL
    /// should redirect the user back to your app and allow you to complete the
    /// verification process by verifying both the **userId** and **secret**
    /// parameters. Learn more about how to [complete the verification
    /// process](https://appwrite.io/docs/references/cloud/client-web/account#updateVerification).
    /// The verification link sent to the user's email address is valid for 1 hour.
    ///
    /// Please note that in order to avoid a [Redirect
    /// Attack](https://github.com/OWASP/CheatSheetSeries/blob/master/cheatsheets/Unvalidated_Redirects_and_Forwards_Cheat_Sheet.md),
    /// the only valid redirect URLs are the ones from domains you have set when
    /// adding your platforms in the console interface.
    pub async fn create_verification(
        &self,
        url: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("url".to_string(), json!(url.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/verifications/email".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to complete the user email verification process. Use both
    /// the **userId** and **secret** parameters that were attached to your app URL
    /// to verify the user email ownership. If confirmed this route will return a
    /// 200 status code.
    pub async fn update_email_verification(
        &self,
        user_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/verifications/email".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to complete the user email verification process. Use both
    /// the **userId** and **secret** parameters that were attached to your app URL
    /// to verify the user email ownership. If confirmed this route will return a
    /// 200 status code.
    pub async fn update_verification(
        &self,
        user_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/verifications/email".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to send a 6-digit verification code to the currently
    /// logged in user's email address. Unlike
    /// [createEmailVerification](https://appwrite.io/docs/references/cloud/client-web/account#createEmailVerification),
    /// this method requires no redirect URL, which makes it suitable for mobile
    /// and desktop apps that cannot host a verification page. Learn more about how
    /// to [complete the verification
    /// process](https://appwrite.io/docs/references/cloud/client-web/account#updateEmailVerificationOTP).
    /// The code sent to the user's email address is valid for 15 minutes.
    ///
    /// Enable the **phrase** parameter to include a randomly generated security
    /// phrase in both the email and the response. Showing that phrase in your app
    /// lets the user confirm the email genuinely came from your request, which
    /// helps protect against phishing.
    pub async fn create_email_verification_otp(
        &self,
        phrase: Option<bool>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        if let Some(value) = phrase {
            params.insert("phrase".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/verifications/email/otp".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to complete the user email verification process using the
    /// 6-digit code that was emailed by
    /// [createEmailVerificationOTP](https://appwrite.io/docs/references/cloud/client-web/account#createEmailVerificationOTP).
    /// Pass the **userId** of the user being verified along with the **secret**
    /// code from the email. If confirmed, this route will return a 200 status code
    /// and the code is consumed.
    pub async fn update_email_verification_otp(
        &self,
        user_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/verifications/email/otp".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to send a verification SMS to the currently logged in
    /// user. This endpoint is meant for use after updating a user's phone number
    /// using the
    /// [accountUpdatePhone](https://appwrite.io/docs/references/cloud/client-web/account#updatePhone)
    /// endpoint. Learn more about how to [complete the verification
    /// process](https://appwrite.io/docs/references/cloud/client-web/account#updatePhoneVerification).
    /// The verification code sent to the user's phone number is valid for 1 hour.
    pub async fn create_phone_verification(&self) -> crate::error::Result<crate::models::Token> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/verifications/phone".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to complete the user phone verification process. Use the
    /// **userId** and **secret** that were sent to your user's phone number to
    /// verify the user email ownership. If confirmed this route will return a 200
    /// status code.
    pub async fn update_phone_verification(
        &self,
        user_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::Token> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/account/verifications/phone".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Account {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_creation() {
        let client = Client::new();
        let service = Account::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
