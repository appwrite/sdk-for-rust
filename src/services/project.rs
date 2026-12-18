//! Project service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Project service allows you to manage all the projects in your Appwrite
/// server.
#[derive(Debug, Clone)]
pub struct Project {
    client: Client,
}

impl Project {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Get a project.
    pub async fn get(&self) -> crate::error::Result<crate::models::Project> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a project.
    pub async fn delete(&self) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project".to_string();

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update properties of a specific auth method. Use this endpoint to enable or
    /// disable a method in your project.
    pub async fn update_auth_method(
        &self,
        method_id: crate::enums::ProjectAuthMethodId,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/auth-methods/{methodId}"
            .to_string()
            .replace("{methodId}", &Client::encode_path(&method_id.to_string()));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all environments of the project. You can use the query params
    /// to filter your results. An environment is listed by its ID, the one passed
    /// in the `X-Appwrite-Environment` header to act in it.
    pub async fn list_environments(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::EnvironmentList> {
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

        let path = "/project/environments".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new environment of the project. An environment is a separate
    /// project in the same organization and region, with its own resources and
    /// users. Its usage is billed under the project it belongs to. Requests act in
    /// the environment when they carry the project's ID in the
    /// `X-Appwrite-Project` header and the environment's ID in the
    /// `X-Appwrite-Environment` header; the environment has no project ID of its
    /// own to pass.
    ///
    /// Pass `resources` to copy the project into the environment. The environment
    /// is returned at once and the copy runs as a migration of the environment,
    /// listed by its migrations routes and announced on its `migrations.*`
    /// realtime events; a resource whose ID can be chosen keeps it. Users are
    /// copied newest first and at most 90 of them, so the environment keeps room
    /// under its limit of 100 users for test accounts, and the memberships of
    /// users left behind are not copied.
    pub async fn create_environment(
        &self,
        environment_id: impl Into<String>,
        name: impl Into<String>,
        resources: Option<Vec<crate::enums::EnvironmentResource>>,
    ) -> crate::error::Result<crate::models::Environment> {
        let mut params = HashMap::new();
        params.insert("environmentId".to_string(), json!(environment_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        if let Some(value) = resources {
            params.insert("resources".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/environments".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get an environment of the project by its ID, the one passed in the
    /// `X-Appwrite-Environment` header to act in it.
    pub async fn get_environment(
        &self,
        environment_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Environment> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let environment_id = environment_id.into();
        if environment_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"environmentId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/environments/{environmentId}"
            .to_string()
            .replace("{environmentId}", &Client::encode_path(&environment_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the name of an environment of the project. The environment ID cannot
    /// be changed.
    pub async fn update_environment(
        &self,
        environment_id: impl Into<String>,
        name: impl Into<String>,
    ) -> crate::error::Result<crate::models::Environment> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let environment_id = environment_id.into();
        if environment_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"environmentId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/environments/{environmentId}"
            .to_string()
            .replace("{environmentId}", &Client::encode_path(&environment_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete an environment of the project, with all of its resources and users.
    pub async fn delete_environment(
        &self,
        environment_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let environment_id = environment_id.into();
        if environment_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"environmentId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/environments/{environmentId}"
            .to_string()
            .replace("{environmentId}", &Client::encode_path(&environment_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all API keys from the current project.
    pub async fn list_keys(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::KeyList> {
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

        let path = "/project/keys".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new ephemeral API key. It's recommended to have multiple API keys
    /// with strict scopes for separate functions within your project.
    ///
    /// You can also create a standard API key if you need a longer-lived key
    /// instead.
    pub async fn create_ephemeral_key(
        &self,
        scopes: Vec<crate::enums::ProjectKeyScopes>,
        duration: i64,
    ) -> crate::error::Result<crate::models::EphemeralKey> {
        let mut params = HashMap::new();
        params.insert("scopes".to_string(), json!(scopes));
        params.insert("duration".to_string(), json!(duration));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/keys/ephemeral".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a key by its unique ID.
    pub async fn get_key(
        &self,
        key_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Key> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let key_id = key_id.into();
        if key_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"keyId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/keys/{keyId}"
            .to_string()
            .replace("{keyId}", &Client::encode_path(&key_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update a key by its unique ID. Use this endpoint to update the name,
    /// scopes, or expiration time of an API key.
    pub async fn update_key(
        &self,
        key_id: impl Into<String>,
        name: impl Into<String>,
        scopes: Vec<crate::enums::ProjectKeyScopes>,
        expire: Option<&str>,
        description: Option<&str>,
    ) -> crate::error::Result<crate::models::Key> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert("scopes".to_string(), json!(scopes));
        if let Some(value) = expire {
            params.insert("expire".to_string(), json!(value));
        }
        if let Some(value) = description {
            params.insert("description".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let key_id = key_id.into();
        if key_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"keyId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/keys/{keyId}"
            .to_string()
            .replace("{keyId}", &Client::encode_path(&key_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a key by its unique ID. Once deleted, the key can no longer be used
    /// to authenticate API calls.
    pub async fn delete_key(&self, key_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let key_id = key_id.into();
        if key_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"keyId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/keys/{keyId}"
            .to_string()
            .replace("{keyId}", &Client::encode_path(&key_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project labels. Labels can be used to easily filter projects in
    /// an organization.
    pub async fn update_labels(
        &self,
        labels: impl IntoIterator<Item = impl Into<String>>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert(
            "labels".to_string(),
            json!(labels
                .into_iter()
                .map(|s| s.into())
                .collect::<Vec<String>>()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/labels".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the LDAP configuration for your project. Use this endpoint to
    /// connect your project to an LDAP directory, such as OpenLDAP or Active
    /// Directory, so users can sign in with their directory credentials. Omitted
    /// parameters keep their stored value. Enabling LDAP connects to the directory
    /// and binds as the service account, so a project cannot be left enabled with
    /// a configuration that cannot sign anyone in.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_ldap(
        &self,
        enabled: Option<bool>,
        hosts: Option<Vec<String>>,
        port: Option<i64>,
        encryption: Option<crate::enums::ProjectLDAPEncryption>,
        verification: Option<bool>,
        certificate: Option<&str>,
        timeout: Option<i64>,
        base_dn: Option<&str>,
        bind_dn: Option<&str>,
        bind_password: Option<&str>,
        user_filter: Option<&str>,
        required_group_dn: Option<&str>,
        id_attribute: Option<&str>,
        email_attribute: Option<&str>,
        name_attribute: Option<&str>,
        phone_attribute: Option<&str>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = hosts {
            params.insert(
                "hosts".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = port {
            params.insert("port".to_string(), json!(value));
        }
        if let Some(value) = encryption {
            params.insert("encryption".to_string(), json!(value));
        }
        if let Some(value) = verification {
            params.insert("verification".to_string(), json!(value));
        }
        if let Some(value) = certificate {
            params.insert("certificate".to_string(), json!(value));
        }
        if let Some(value) = timeout {
            params.insert("timeout".to_string(), json!(value));
        }
        if let Some(value) = base_dn {
            params.insert("baseDn".to_string(), json!(value));
        }
        if let Some(value) = bind_dn {
            params.insert("bindDn".to_string(), json!(value));
        }
        if let Some(value) = bind_password {
            params.insert("bindPassword".to_string(), json!(value));
        }
        if let Some(value) = user_filter {
            params.insert("userFilter".to_string(), json!(value));
        }
        if let Some(value) = required_group_dn {
            params.insert("requiredGroupDn".to_string(), json!(value));
        }
        if let Some(value) = id_attribute {
            params.insert("idAttribute".to_string(), json!(value));
        }
        if let Some(value) = email_attribute {
            params.insert("emailAttribute".to_string(), json!(value));
        }
        if let Some(value) = name_attribute {
            params.insert("nameAttribute".to_string(), json!(value));
        }
        if let Some(value) = phone_attribute {
            params.insert("phoneAttribute".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/ldap".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Test the stored LDAP configuration against the directory without signing
    /// anyone in. Connects to the directory, binds as the service account and
    /// reads the base DN. Pass a username to also look the user up and check the
    /// required group, and a password to also verify it. The error names the step
    /// that failed.
    pub async fn create_ldap_test(
        &self,
        username: Option<&str>,
        password: Option<&str>,
    ) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        if let Some(value) = username {
            params.insert("username".to_string(), json!(value));
        }
        if let Some(value) = password {
            params.insert("password".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/ldap/tests".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all mock phones in the project. This endpoint returns an
    /// array of all mock phones and their OTPs.
    pub async fn list_mock_phones(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::MockNumberList> {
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

        let path = "/project/mock-phones".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new mock phone for your project. Use this endpoint to register a
    /// mock phone number and its sign-in OTP for your testers.
    pub async fn create_mock_phone(
        &self,
        number: impl Into<String>,
        otp: impl Into<String>,
    ) -> crate::error::Result<crate::models::MockNumber> {
        let mut params = HashMap::new();
        params.insert("number".to_string(), json!(number.into()));
        params.insert("otp".to_string(), json!(otp.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/mock-phones".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a mock phone by its unique number. This endpoint returns the mock
    /// phone's OTP.
    pub async fn get_mock_phone(
        &self,
        number: impl Into<String>,
    ) -> crate::error::Result<crate::models::MockNumber> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let number = number.into();
        if number.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"number\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/mock-phones/{number}"
            .to_string()
            .replace("{number}", &Client::encode_path(&number));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update a mock phone by its unique number. Use this endpoint to update the
    /// mock phone's OTP.
    pub async fn update_mock_phone(
        &self,
        number: impl Into<String>,
        otp: impl Into<String>,
    ) -> crate::error::Result<crate::models::MockNumber> {
        let mut params = HashMap::new();
        params.insert("otp".to_string(), json!(otp.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let number = number.into();
        if number.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"number\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/mock-phones/{number}"
            .to_string()
            .replace("{number}", &Client::encode_path(&number));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a mock phone by its unique number. This endpoint removes the mock
    /// phone and its OTP configuration from the project.
    pub async fn delete_mock_phone(&self, number: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let number = number.into();
        if number.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"number\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/mock-phones/{number}"
            .to_string()
            .replace("{number}", &Client::encode_path(&number));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all OAuth2 providers supported by the server, along with the
    /// project's configuration for each. Credential fields are write-only and
    /// always returned empty.
    pub async fn list_o_auth2_providers(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2ProviderList> {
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

        let path = "/project/oauth2".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the OAuth2 server (OIDC provider) configuration.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_o_auth2_server(
        &self,
        enabled: bool,
        authorization_url: impl Into<String>,
        scopes: Option<Vec<String>>,
        authorization_details_types: Option<Vec<String>>,
        access_token_duration: Option<i64>,
        refresh_token_duration: Option<i64>,
        public_access_token_duration: Option<i64>,
        public_refresh_token_duration: Option<i64>,
        installation_access_token_duration: Option<i64>,
        confidential_pkce: Option<bool>,
        verification_url: Option<&str>,
        user_code_length: Option<i64>,
        user_code_format: Option<&str>,
        device_code_duration: Option<i64>,
        default_scopes: Option<Vec<String>>,
        installation_scopes: Option<Vec<String>>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        params.insert(
            "authorizationUrl".to_string(),
            json!(authorization_url.into()),
        );
        if let Some(value) = scopes {
            params.insert(
                "scopes".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = authorization_details_types {
            params.insert(
                "authorizationDetailsTypes".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = access_token_duration {
            params.insert("accessTokenDuration".to_string(), json!(value));
        }
        if let Some(value) = refresh_token_duration {
            params.insert("refreshTokenDuration".to_string(), json!(value));
        }
        if let Some(value) = public_access_token_duration {
            params.insert("publicAccessTokenDuration".to_string(), json!(value));
        }
        if let Some(value) = public_refresh_token_duration {
            params.insert("publicRefreshTokenDuration".to_string(), json!(value));
        }
        if let Some(value) = installation_access_token_duration {
            params.insert("installationAccessTokenDuration".to_string(), json!(value));
        }
        if let Some(value) = confidential_pkce {
            params.insert("confidentialPkce".to_string(), json!(value));
        }
        if let Some(value) = verification_url {
            params.insert("verificationUrl".to_string(), json!(value));
        }
        if let Some(value) = user_code_length {
            params.insert("userCodeLength".to_string(), json!(value));
        }
        if let Some(value) = user_code_format {
            params.insert("userCodeFormat".to_string(), json!(value));
        }
        if let Some(value) = device_code_duration {
            params.insert("deviceCodeDuration".to_string(), json!(value));
        }
        if let Some(value) = default_scopes {
            params.insert(
                "defaultScopes".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = installation_scopes {
            params.insert(
                "installationScopes".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2-server".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Amazon configuration.
    pub async fn update_o_auth2_amazon(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Amazon> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/amazon".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Apple configuration.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_o_auth2_apple(
        &self,
        service_id: Option<&str>,
        key_id: Option<&str>,
        team_id: Option<&str>,
        p8_file: Option<&str>,
        enabled: Option<bool>,
        native_client_ids: Option<Vec<String>>,
        native_enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Apple> {
        let mut params = HashMap::new();
        if let Some(value) = service_id {
            params.insert("serviceId".to_string(), json!(value));
        }
        if let Some(value) = key_id {
            params.insert("keyId".to_string(), json!(value));
        }
        if let Some(value) = team_id {
            params.insert("teamId".to_string(), json!(value));
        }
        if let Some(value) = p8_file {
            params.insert("p8File".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = native_client_ids {
            params.insert(
                "nativeClientIds".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = native_enabled {
            params.insert("nativeEnabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/apple".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Appwrite configuration.
    pub async fn update_o_auth2_appwrite(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Appwrite> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/appwrite".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Atlassian configuration.
    pub async fn update_o_auth2_atlassian(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Atlassian> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/atlassian".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Auth0 configuration.
    pub async fn update_o_auth2_auth0(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        endpoint: Option<&str>,
        enabled: Option<bool>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2Auth0Prompt>>,
    ) -> crate::error::Result<crate::models::OAuth2Auth0> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = endpoint {
            params.insert("endpoint".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/auth0".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Authentik configuration.
    pub async fn update_o_auth2_authentik(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        endpoint: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Authentik> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = endpoint {
            params.insert("endpoint".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/authentik".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Autodesk configuration.
    pub async fn update_o_auth2_autodesk(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Autodesk> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/autodesk".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Bird configuration.
    pub async fn update_o_auth2_bird(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Bird> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/bird".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Bitbucket configuration.
    pub async fn update_o_auth2_bitbucket(
        &self,
        key: Option<&str>,
        secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Bitbucket> {
        let mut params = HashMap::new();
        if let Some(value) = key {
            params.insert("key".to_string(), json!(value));
        }
        if let Some(value) = secret {
            params.insert("secret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/bitbucket".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Bitly configuration.
    pub async fn update_o_auth2_bitly(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Bitly> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/bitly".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Box configuration.
    pub async fn update_o_auth2_box(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Box> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/box".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Clerk configuration.
    pub async fn update_o_auth2_clerk(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        endpoint: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Clerk> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = endpoint {
            params.insert("endpoint".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/clerk".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Cloudflare configuration.
    pub async fn update_o_auth2_cloudflare(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Cloudflare> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/cloudflare".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Dailymotion configuration.
    pub async fn update_o_auth2_dailymotion(
        &self,
        api_key: Option<&str>,
        api_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Dailymotion> {
        let mut params = HashMap::new();
        if let Some(value) = api_key {
            params.insert("apiKey".to_string(), json!(value));
        }
        if let Some(value) = api_secret {
            params.insert("apiSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/dailymotion".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Discord configuration.
    pub async fn update_o_auth2_discord(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2DiscordPrompt>>,
    ) -> crate::error::Result<crate::models::OAuth2Discord> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/discord".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Disqus configuration.
    pub async fn update_o_auth2_disqus(
        &self,
        public_key: Option<&str>,
        secret_key: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Disqus> {
        let mut params = HashMap::new();
        if let Some(value) = public_key {
            params.insert("publicKey".to_string(), json!(value));
        }
        if let Some(value) = secret_key {
            params.insert("secretKey".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/disqus".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Dropbox configuration.
    pub async fn update_o_auth2_dropbox(
        &self,
        app_key: Option<&str>,
        app_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Dropbox> {
        let mut params = HashMap::new();
        if let Some(value) = app_key {
            params.insert("appKey".to_string(), json!(value));
        }
        if let Some(value) = app_secret {
            params.insert("appSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/dropbox".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Etsy configuration.
    pub async fn update_o_auth2_etsy(
        &self,
        key_string: Option<&str>,
        shared_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Etsy> {
        let mut params = HashMap::new();
        if let Some(value) = key_string {
            params.insert("keyString".to_string(), json!(value));
        }
        if let Some(value) = shared_secret {
            params.insert("sharedSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/etsy".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Facebook configuration.
    pub async fn update_o_auth2_facebook(
        &self,
        app_id: Option<&str>,
        app_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Facebook> {
        let mut params = HashMap::new();
        if let Some(value) = app_id {
            params.insert("appId".to_string(), json!(value));
        }
        if let Some(value) = app_secret {
            params.insert("appSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/facebook".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Figma configuration.
    pub async fn update_o_auth2_figma(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Figma> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/figma".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 FusionAuth configuration.
    pub async fn update_o_auth2_fusion_auth(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        endpoint: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2FusionAuth> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = endpoint {
            params.insert("endpoint".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/fusionauth".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 GitHub configuration.
    pub async fn update_o_auth2_git_hub(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2GitHubPrompt>>,
    ) -> crate::error::Result<crate::models::OAuth2Github> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/github".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Gitlab configuration.
    pub async fn update_o_auth2_gitlab(
        &self,
        application_id: Option<&str>,
        secret: Option<&str>,
        endpoint: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Gitlab> {
        let mut params = HashMap::new();
        if let Some(value) = application_id {
            params.insert("applicationId".to_string(), json!(value));
        }
        if let Some(value) = secret {
            params.insert("secret".to_string(), json!(value));
        }
        if let Some(value) = endpoint {
            params.insert("endpoint".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/gitlab".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Google configuration.
    pub async fn update_o_auth2_google(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2GooglePrompt>>,
        enabled: Option<bool>,
        native_client_ids: Option<Vec<String>>,
        native_enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Google> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = native_client_ids {
            params.insert(
                "nativeClientIds".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = native_enabled {
            params.insert("nativeEnabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/google".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Hugging Face configuration.
    pub async fn update_o_auth2_hugging_face(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2HuggingFace> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/huggingface".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Instagram configuration.
    pub async fn update_o_auth2_instagram(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Instagram> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/instagram".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Kakao configuration.
    pub async fn update_o_auth2_kakao(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2KakaoPrompt>>,
    ) -> crate::error::Result<crate::models::OAuth2Kakao> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/kakao".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Keycloak configuration.
    pub async fn update_o_auth2_keycloak(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        endpoint: Option<&str>,
        realm_name: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Keycloak> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = endpoint {
            params.insert("endpoint".to_string(), json!(value));
        }
        if let Some(value) = realm_name {
            params.insert("realmName".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/keycloak".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Kick configuration.
    pub async fn update_o_auth2_kick(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Kick> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/kick".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 LINE configuration.
    pub async fn update_o_auth2_line(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Line> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/line".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Linear configuration.
    pub async fn update_o_auth2_linear(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Linear> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/linear".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Linkedin configuration.
    pub async fn update_o_auth2_linkedin(
        &self,
        client_id: Option<&str>,
        primary_client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Linkedin> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = primary_client_secret {
            params.insert("primaryClientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/linkedin".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Microsoft configuration.
    pub async fn update_o_auth2_microsoft(
        &self,
        application_id: Option<&str>,
        application_secret: Option<&str>,
        tenant: Option<&str>,
        enabled: Option<bool>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2MicrosoftPrompt>>,
    ) -> crate::error::Result<crate::models::OAuth2Microsoft> {
        let mut params = HashMap::new();
        if let Some(value) = application_id {
            params.insert("applicationId".to_string(), json!(value));
        }
        if let Some(value) = application_secret {
            params.insert("applicationSecret".to_string(), json!(value));
        }
        if let Some(value) = tenant {
            params.insert("tenant".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/microsoft".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Naver configuration.
    pub async fn update_o_auth2_naver(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Naver> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/naver".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Netlify configuration.
    pub async fn update_o_auth2_netlify(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Netlify> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/netlify".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Notion configuration.
    pub async fn update_o_auth2_notion(
        &self,
        oauth_client_id: Option<&str>,
        oauth_client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Notion> {
        let mut params = HashMap::new();
        if let Some(value) = oauth_client_id {
            params.insert("oauthClientId".to_string(), json!(value));
        }
        if let Some(value) = oauth_client_secret {
            params.insert("oauthClientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/notion".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Oidc configuration.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_o_auth2_oidc(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        well_known_url: Option<&str>,
        authorization_url: Option<&str>,
        token_url: Option<&str>,
        user_info_url: Option<&str>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2OidcPrompt>>,
        max_age: Option<i64>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Oidc> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = well_known_url {
            params.insert("wellKnownURL".to_string(), json!(value));
        }
        if let Some(value) = authorization_url {
            params.insert("authorizationURL".to_string(), json!(value));
        }
        if let Some(value) = token_url {
            params.insert("tokenURL".to_string(), json!(value));
        }
        if let Some(value) = user_info_url {
            params.insert("userInfoURL".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        if let Some(value) = max_age {
            params.insert("maxAge".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/oidc".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Okta configuration.
    pub async fn update_o_auth2_okta(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        domain: Option<&str>,
        authorization_server_id: Option<&str>,
        enabled: Option<bool>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2OktaPrompt>>,
    ) -> crate::error::Result<crate::models::OAuth2Okta> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = domain {
            params.insert("domain".to_string(), json!(value));
        }
        if let Some(value) = authorization_server_id {
            params.insert("authorizationServerId".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/okta".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Patreon configuration.
    pub async fn update_o_auth2_patreon(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Patreon> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/patreon".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Paypal configuration.
    pub async fn update_o_auth2_paypal(
        &self,
        client_id: Option<&str>,
        secret_key: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Paypal> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = secret_key {
            params.insert("secretKey".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/paypal".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 PaypalSandbox configuration.
    pub async fn update_o_auth2_paypal_sandbox(
        &self,
        client_id: Option<&str>,
        secret_key: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Paypal> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = secret_key {
            params.insert("secretKey".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/paypalSandbox".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Podio configuration.
    pub async fn update_o_auth2_podio(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Podio> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/podio".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Railway configuration.
    pub async fn update_o_auth2_railway(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Railway> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/railway".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Reddit configuration.
    pub async fn update_o_auth2_reddit(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Reddit> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/reddit".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Resend configuration.
    pub async fn update_o_auth2_resend(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Resend> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/resend".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Roblox configuration.
    pub async fn update_o_auth2_roblox(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Roblox> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/roblox".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Salesforce configuration.
    pub async fn update_o_auth2_salesforce(
        &self,
        customer_key: Option<&str>,
        customer_secret: Option<&str>,
        enabled: Option<bool>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2SalesforcePrompt>>,
    ) -> crate::error::Result<crate::models::OAuth2Salesforce> {
        let mut params = HashMap::new();
        if let Some(value) = customer_key {
            params.insert("customerKey".to_string(), json!(value));
        }
        if let Some(value) = customer_secret {
            params.insert("customerSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/salesforce".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Slack configuration.
    pub async fn update_o_auth2_slack(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Slack> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/slack".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Spotify configuration.
    pub async fn update_o_auth2_spotify(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Spotify> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/spotify".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Strava configuration.
    pub async fn update_o_auth2_strava(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Strava> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/strava".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Stripe configuration.
    pub async fn update_o_auth2_stripe(
        &self,
        client_id: Option<&str>,
        api_secret_key: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Stripe> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = api_secret_key {
            params.insert("apiSecretKey".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/stripe".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Supabase configuration.
    pub async fn update_o_auth2_supabase(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Supabase> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/supabase".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 TikTok configuration.
    pub async fn update_o_auth2_tik_tok(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2TikTok> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/tiktok".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Tradeshift configuration.
    pub async fn update_o_auth2_tradeshift(
        &self,
        oauth2_client_id: Option<&str>,
        oauth2_client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Tradeshift> {
        let mut params = HashMap::new();
        if let Some(value) = oauth2_client_id {
            params.insert("oauth2ClientId".to_string(), json!(value));
        }
        if let Some(value) = oauth2_client_secret {
            params.insert("oauth2ClientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/tradeshift".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Tradeshift Sandbox configuration.
    pub async fn update_o_auth2_tradeshift_sandbox(
        &self,
        oauth2_client_id: Option<&str>,
        oauth2_client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Tradeshift> {
        let mut params = HashMap::new();
        if let Some(value) = oauth2_client_id {
            params.insert("oauth2ClientId".to_string(), json!(value));
        }
        if let Some(value) = oauth2_client_secret {
            params.insert("oauth2ClientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/tradeshiftBox".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Twitch configuration.
    pub async fn update_o_auth2_twitch(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Twitch> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/twitch".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Vercel configuration.
    pub async fn update_o_auth2_vercel(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Vercel> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/vercel".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Vipps MobilePay configuration.
    pub async fn update_o_auth2_vipps(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Vipps> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/vipps".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Vipps MobilePay Sandbox configuration.
    pub async fn update_o_auth2_vipps_sandbox(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Vipps> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/vippsSandbox".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 VK configuration.
    pub async fn update_o_auth2_vk(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2VK> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/vk".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Webflow configuration.
    pub async fn update_o_auth2_webflow(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Webflow> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/webflow".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 WordPress configuration.
    pub async fn update_o_auth2_word_press(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2WordPress> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/wordpress".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 WorkOS configuration.
    pub async fn update_o_auth2_work_os(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2WorkOS> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/workos".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 X configuration.
    pub async fn update_o_auth2_x(
        &self,
        customer_key: Option<&str>,
        secret_key: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2X> {
        let mut params = HashMap::new();
        if let Some(value) = customer_key {
            params.insert("customerKey".to_string(), json!(value));
        }
        if let Some(value) = secret_key {
            params.insert("secretKey".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/x".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Yahoo configuration.
    pub async fn update_o_auth2_yahoo(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Yahoo> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/yahoo".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Yandex configuration.
    pub async fn update_o_auth2_yandex(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Yandex> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/yandex".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Zoho configuration.
    pub async fn update_o_auth2_zoho(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
        prompt: Option<Vec<crate::enums::ProjectOAuth2ZohoPrompt>>,
    ) -> crate::error::Result<crate::models::OAuth2Zoho> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = prompt {
            params.insert("prompt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/zoho".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project OAuth2 Zoom configuration.
    pub async fn update_o_auth2_zoom(
        &self,
        client_id: Option<&str>,
        client_secret: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::OAuth2Zoom> {
        let mut params = HashMap::new();
        if let Some(value) = client_id {
            params.insert("clientId".to_string(), json!(value));
        }
        if let Some(value) = client_secret {
            params.insert("clientSecret".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/zoom".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a single OAuth2 provider configuration. Credential fields (client
    /// secret, p8 file, key/team IDs) are write-only and always returned empty.
    pub async fn get_o_auth2_provider(
        &self,
        provider_id: crate::enums::ProjectOAuthProviderId,
    ) -> crate::error::Result<serde_json::Value> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/oauth2/{providerId}".to_string().replace(
            "{providerId}",
            &Client::encode_path(&provider_id.to_string()),
        );

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete all passwords in the project, forcing every user to reset their
    /// password. Any password set before this request stops working for email and
    /// password sign-in immediately: signing in returns a
    /// `user_password_reset_required` error until the user sets a new password
    /// through password recovery, or until a new password is set for them with the
    /// Users API. Existing sessions are not affected; call the delete sessions
    /// endpoint to sign users out as well. Users without a password and API keys
    /// are not affected by this action.
    pub async fn delete_passwords(&self) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/passwords".to_string();

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// List the platforms and their configurations for the current project. A
    /// platform ID missing from this list may still be in use by another project.
    pub async fn list_platforms(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::PlatformList> {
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

        let path = "/project/platforms".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new Android platform for your project. Use this endpoint to
    /// register a new Android platform where your users will run your application
    /// which will interact with the Appwrite API.
    pub async fn create_android_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        application_id: impl Into<String>,
        fingerprints: Option<Vec<String>>,
    ) -> crate::error::Result<crate::models::PlatformAndroid> {
        let mut params = HashMap::new();
        params.insert("platformId".to_string(), json!(platform_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        params.insert("applicationId".to_string(), json!(application_id.into()));
        if let Some(value) = fingerprints {
            params.insert(
                "fingerprints".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/platforms/android".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update an Android platform by its unique ID. Use this endpoint to update
    /// the platform's name, application ID or signing certificate fingerprints.
    pub async fn update_android_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        application_id: impl Into<String>,
        fingerprints: Option<Vec<String>>,
    ) -> crate::error::Result<crate::models::PlatformAndroid> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert("applicationId".to_string(), json!(application_id.into()));
        if let Some(value) = fingerprints {
            params.insert(
                "fingerprints".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let platform_id = platform_id.into();
        if platform_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"platformId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/platforms/android/{platformId}"
            .to_string()
            .replace("{platformId}", &Client::encode_path(&platform_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new Apple platform for your project. Use this endpoint to register
    /// a new Apple platform where your users will run your application which will
    /// interact with the Appwrite API.
    pub async fn create_apple_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        bundle_identifier: impl Into<String>,
    ) -> crate::error::Result<crate::models::PlatformApple> {
        let mut params = HashMap::new();
        params.insert("platformId".to_string(), json!(platform_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        params.insert(
            "bundleIdentifier".to_string(),
            json!(bundle_identifier.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/platforms/apple".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update an Apple platform by its unique ID. Use this endpoint to update the
    /// platform's name or bundle identifier.
    pub async fn update_apple_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        bundle_identifier: impl Into<String>,
    ) -> crate::error::Result<crate::models::PlatformApple> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert(
            "bundleIdentifier".to_string(),
            json!(bundle_identifier.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let platform_id = platform_id.into();
        if platform_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"platformId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/platforms/apple/{platformId}"
            .to_string()
            .replace("{platformId}", &Client::encode_path(&platform_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new Linux platform for your project. Use this endpoint to register
    /// a new Linux platform where your users will run your application which will
    /// interact with the Appwrite API.
    pub async fn create_linux_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        package_name: impl Into<String>,
    ) -> crate::error::Result<crate::models::PlatformLinux> {
        let mut params = HashMap::new();
        params.insert("platformId".to_string(), json!(platform_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        params.insert("packageName".to_string(), json!(package_name.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/platforms/linux".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update a Linux platform by its unique ID. Use this endpoint to update the
    /// platform's name or package name.
    pub async fn update_linux_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        package_name: impl Into<String>,
    ) -> crate::error::Result<crate::models::PlatformLinux> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert("packageName".to_string(), json!(package_name.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let platform_id = platform_id.into();
        if platform_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"platformId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/platforms/linux/{platformId}"
            .to_string()
            .replace("{platformId}", &Client::encode_path(&platform_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new web platform for your project. Use this endpoint to register a
    /// new platform where your users will run your application which will interact
    /// with the Appwrite API.
    pub async fn create_web_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        hostname: impl Into<String>,
    ) -> crate::error::Result<crate::models::PlatformWeb> {
        let mut params = HashMap::new();
        params.insert("platformId".to_string(), json!(platform_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        params.insert("hostname".to_string(), json!(hostname.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/platforms/web".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update a web platform by its unique ID. Use this endpoint to update the
    /// platform's name or hostname.
    pub async fn update_web_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        hostname: impl Into<String>,
    ) -> crate::error::Result<crate::models::PlatformWeb> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert("hostname".to_string(), json!(hostname.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let platform_id = platform_id.into();
        if platform_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"platformId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/platforms/web/{platformId}"
            .to_string()
            .replace("{platformId}", &Client::encode_path(&platform_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new Windows platform for your project. Use this endpoint to
    /// register a new Windows platform where your users will run your application
    /// which will interact with the Appwrite API.
    pub async fn create_windows_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        package_identifier_name: impl Into<String>,
    ) -> crate::error::Result<crate::models::PlatformWindows> {
        let mut params = HashMap::new();
        params.insert("platformId".to_string(), json!(platform_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        params.insert(
            "packageIdentifierName".to_string(),
            json!(package_identifier_name.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/platforms/windows".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update a Windows platform by its unique ID. Use this endpoint to update the
    /// platform's name or package identifier name.
    pub async fn update_windows_platform(
        &self,
        platform_id: impl Into<String>,
        name: impl Into<String>,
        package_identifier_name: impl Into<String>,
    ) -> crate::error::Result<crate::models::PlatformWindows> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert(
            "packageIdentifierName".to_string(),
            json!(package_identifier_name.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let platform_id = platform_id.into();
        if platform_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"platformId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/platforms/windows/{platformId}"
            .to_string()
            .replace("{platformId}", &Client::encode_path(&platform_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a platform by its unique ID. This endpoint returns the platform's
    /// details, including its name, type, and key configurations.
    pub async fn get_platform(
        &self,
        platform_id: impl Into<String>,
    ) -> crate::error::Result<serde_json::Value> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let platform_id = platform_id.into();
        if platform_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"platformId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/platforms/{platformId}"
            .to_string()
            .replace("{platformId}", &Client::encode_path(&platform_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a platform by its unique ID. This endpoint removes the platform and
    /// all its configurations from the project.
    pub async fn delete_platform(
        &self,
        platform_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let platform_id = platform_id.into();
        if platform_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"platformId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/platforms/{platformId}"
            .to_string()
            .replace("{platformId}", &Client::encode_path(&platform_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all project policies and their current configuration.
    pub async fn list_policies(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::PolicyList> {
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

        let path = "/project/policies".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update whether account devices are enabled for the project. When enabled, a
    /// browser can create an account device that holds multiple sessions and
    /// switch between them. When disabled, account devices can no longer be
    /// created, so each browser is limited to a single active session.
    pub async fn update_account_devices_policy(
        &self,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/account-devices".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Configures if aliased emails such as subaddresses and emails with suffixes
    /// are denied during new users sign-ups and email updates.
    pub async fn update_deny_aliased_email_policy(
        &self,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/deny-aliased-email".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Configures if only corporate email addresses (non-free and non-disposable
    /// domains) are allowed during new user sign-ups and email updates.
    pub async fn update_deny_corporate_email_policy(
        &self,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/deny-corporate-email".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Configures if disposable emails from known temporary domains are denied
    /// during new users sign-ups and email updates.
    pub async fn update_deny_disposable_email_policy(
        &self,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/deny-disposable-email".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Configures if emails from free providers such as Gmail or Yahoo are denied
    /// during new users sign-ups and email updates.
    pub async fn update_deny_free_email_policy(
        &self,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/deny-free-email".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Configures if guests, connections without a signed-in user, may subscribe
    /// to realtime channels. When enabled, a guest can still connect and sign in
    /// over the connection, but cannot subscribe until it does.
    pub async fn update_deny_realtime_guests_policy(
        &self,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/deny-realtime-guests".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Updating this policy allows you to control if team members can see other
    /// members information. When enabled, all team members can see ID, name,
    /// email, phone number, and MFA status of other members..
    pub async fn update_membership_privacy_policy(
        &self,
        user_id: Option<bool>,
        user_email: Option<bool>,
        user_phone: Option<bool>,
        user_name: Option<bool>,
        user_mfa: Option<bool>,
        user_accessed_at: Option<bool>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        if let Some(value) = user_id {
            params.insert("userId".to_string(), json!(value));
        }
        if let Some(value) = user_email {
            params.insert("userEmail".to_string(), json!(value));
        }
        if let Some(value) = user_phone {
            params.insert("userPhone".to_string(), json!(value));
        }
        if let Some(value) = user_name {
            params.insert("userName".to_string(), json!(value));
        }
        if let Some(value) = user_mfa {
            params.insert("userMFA".to_string(), json!(value));
        }
        if let Some(value) = user_accessed_at {
            params.insert("userAccessedAt".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/membership-privacy".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Updating this policy allows you to control which factors users can use to
    /// complete an MFA challenge. Disabled factors cannot be used to create a
    /// challenge and are reported as unavailable when listing factors. The custom
    /// factor is disabled by default; enable it to deliver challenge codes through
    /// your own channel. Recovery codes always remain available as a fallback.
    pub async fn update_mfa_factors_policy(
        &self,
        totp: Option<bool>,
        email: Option<bool>,
        phone: Option<bool>,
        custom: Option<bool>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        if let Some(value) = totp {
            params.insert("totp".to_string(), json!(value));
        }
        if let Some(value) = email {
            params.insert("email".to_string(), json!(value));
        }
        if let Some(value) = phone {
            params.insert("phone".to_string(), json!(value));
        }
        if let Some(value) = custom {
            params.insert("custom".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/mfa-factors".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Set the relying party ID passkeys are bound to: the domain of your
    /// application. Passkeys work on the project's web platforms on that domain or
    /// its subdomains, and on the domain itself for Apple apps. A localhost web
    /// platform enables passkeys for local development without a relying party ID.
    /// The relying party ID cannot change while users have passkeys, and any
    /// change invalidates ceremonies in progress.
    pub async fn update_passkey_policy(
        &self,
        rp_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("rpId".to_string(), json!(rp_id.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/passkey".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Updating this policy allows you to control if new passwords are checked
    /// against most common passwords dictionary. When enabled, and user changes
    /// their password, password must not be contained in the dictionary.
    ///
    /// Custom denyList entries use case-sensitive equality and apply only while
    /// this policy is enabled. Omit denyList or pass null to preserve it, pass an
    /// array to replace it, or pass [] to clear it. Entries are stored without
    /// trimming or deduplication. Existing passwords remain valid for sign-in and
    /// password confirmation. The combined serialized project authentication
    /// configuration must fit within 16,384 characters, even when each list meets
    /// its entry limits.
    pub async fn update_password_dictionary_policy(
        &self,
        enabled: bool,
        deny_list: Option<Vec<String>>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        if let Some(value) = deny_list {
            params.insert(
                "denyList".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/password-dictionary".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Updates one of password strength policies. Based on total length
    /// configured, previous password hashes are stored, and users cannot choose a
    /// new password that is already stored in the passwird history list, when
    /// updating an user password, or setting new one through password recovery.
    ///
    /// Keep in mind, while password history policy is disabled, the history is not
    /// being stored. Enabling the policy will not have any history on existing
    /// users, and it will only start to collect and enforce the policy on password
    /// changes since the policy is enabled.
    pub async fn update_password_history_policy(
        &self,
        total: Option<i64>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/password-history".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Updating this policy allows you to control if password strength is checked
    /// against personal data. When enabled, and user sets or changes their
    /// password, the password must not contain user ID, name, email or phone
    /// number.
    ///
    /// Custom denyList entries use case-insensitive substring matching and apply
    /// only while this policy is enabled. Omit denyList or pass null to preserve
    /// it, pass an array to replace it, or pass [] to clear it. Entries are stored
    /// without trimming or deduplication. Existing passwords remain valid for
    /// sign-in and password confirmation. The combined serialized project
    /// authentication configuration must fit within 16,384 characters, even when
    /// each list meets its entry limits.
    /// Password recovery also checks the recovered user profile, closing the
    /// previous gap in profile-based personal-data validation.
    pub async fn update_password_personal_data_policy(
        &self,
        enabled: bool,
        deny_list: Option<Vec<String>>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        if let Some(value) = deny_list {
            params.insert(
                "denyList".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/password-personal-data".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Updating this policy allows you to control if passwords are checked against
    /// the Have I Been Pwned breach database. When enabled, every password a user
    /// signs up, signs in or resets with is checked and the result is recorded on
    /// the user as `passwordPwned`. On its own the policy only records. Enable
    /// `users` to reject a breached password when a user signs up or sets a new
    /// password, and `sessions` to refuse a sign-in with a breached password until
    /// it is reset. Only the first five characters of the password hash are ever
    /// shared with the service. Options left out keep their current value.
    pub async fn update_password_pwned_policy(
        &self,
        enabled: Option<bool>,
        sessions: Option<bool>,
        users: Option<bool>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = sessions {
            params.insert("sessions".to_string(), json!(value));
        }
        if let Some(value) = users {
            params.insert("users".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/password-pwned".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Require a password reset when an email/password sign-in uses a password
    /// older than the configured maximum age. Options left out keep their current
    /// value.
    pub async fn update_password_rotation_policy(
        &self,
        enabled: Option<bool>,
        max_age: Option<i64>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        if let Some(value) = max_age {
            params.insert("maxAge".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/password-rotation".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the password strength requirements for users in the project.
    pub async fn update_password_strength_policy(
        &self,
        min: Option<i64>,
        uppercase: Option<bool>,
        lowercase: Option<bool>,
        number: Option<bool>,
        symbols: Option<bool>,
    ) -> crate::error::Result<crate::models::PolicyPasswordStrength> {
        let mut params = HashMap::new();
        if let Some(value) = min {
            params.insert("min".to_string(), json!(value));
        }
        if let Some(value) = uppercase {
            params.insert("uppercase".to_string(), json!(value));
        }
        if let Some(value) = lowercase {
            params.insert("lowercase".to_string(), json!(value));
        }
        if let Some(value) = number {
            params.insert("number".to_string(), json!(value));
        }
        if let Some(value) = symbols {
            params.insert("symbols".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/password-strength".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Updating this policy allows you to control if email alert is sent upon
    /// session creation. When enabled, and user signs into their account, they
    /// will be sent an email notification. There is an exception, the first
    /// session after a new sign up does not trigger an alert, even if the policy
    /// is enabled.
    pub async fn update_session_alert_policy(
        &self,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/session-alert".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update maximum duration how long sessions created within a project should
    /// stay active for.
    pub async fn update_session_duration_policy(
        &self,
        duration: i64,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("duration".to_string(), json!(duration));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/session-duration".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Updating this policy allows you to control if existing sessions should be
    /// invalidated when a password of a user is changed. When enabled, and user
    /// changes their password, they will be logged out of all their devices.
    pub async fn update_session_invalidation_policy(
        &self,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/session-invalidation".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the maximum number of sessions allowed per user. When the limit is
    /// hit, the oldest session will be deleted to make room for new one.
    pub async fn update_session_limit_policy(
        &self,
        total: i64,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("total".to_string(), json!(total));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/session-limit".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the maximum number of users in the project. When the limit is hit or
    /// amount of existing users already exceeded the limit, all users remain
    /// active, but new user sign up will be prohibited.
    pub async fn update_user_limit_policy(
        &self,
        total: Option<i64>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/user-limit".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a policy by its unique ID. This endpoint returns the current
    /// configuration for the requested project policy.
    pub async fn get_policy(
        &self,
        policy_id: crate::enums::ProjectPolicyId,
    ) -> crate::error::Result<serde_json::Value> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/policies/{policyId}"
            .to_string()
            .replace("{policyId}", &Client::encode_path(&policy_id.to_string()));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the project preferences. Preferences are a key-value object stored on
    /// the project for anyone working on it.
    pub async fn get_prefs(&self) -> crate::error::Result<crate::models::Preferences> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/prefs".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the project preferences. The object you pass is stored as is and
    /// replaces any previous value. The maximum allowed prefs size is 64kB and
    /// throws an error if exceeded.
    pub async fn update_prefs(
        &self,
        prefs: serde_json::Value,
    ) -> crate::error::Result<crate::models::Preferences> {
        let mut params = HashMap::new();
        params.insert("prefs".to_string(), json!(prefs));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/prefs".to_string();

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update properties of a specific protocol. Use this endpoint to enable or
    /// disable a protocol in your project.
    pub async fn update_protocol(
        &self,
        protocol_id: crate::enums::ProjectProtocolId,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/protocols/{protocolId}".to_string().replace(
            "{protocolId}",
            &Client::encode_path(&protocol_id.to_string()),
        );

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update properties of a specific service. Use this endpoint to enable or
    /// disable a service in your project.
    pub async fn update_service(
        &self,
        service_id: crate::enums::ProjectServiceId,
        enabled: bool,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("enabled".to_string(), json!(enabled));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/services/{serviceId}"
            .to_string()
            .replace("{serviceId}", &Client::encode_path(&service_id.to_string()));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete all sessions in the project. Any session created before this request
    /// will be invalidated immediately: users will be signed out of every active
    /// client (web, mobile, server SDKs, JWTs), and will be able to sign in again
    /// afterwards. API keys are not affected by this action.
    pub async fn delete_sessions(&self) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/sessions".to_string();

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the SMTP configuration for your project. Use this endpoint to
    /// configure your project's SMTP provider with your custom settings for
    /// sending transactional emails.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_smtp(
        &self,
        host: Option<&str>,
        port: Option<i64>,
        username: Option<&str>,
        password: Option<&str>,
        sender_email: Option<&str>,
        sender_name: Option<&str>,
        reply_to_email: Option<&str>,
        reply_to_name: Option<&str>,
        secure: Option<crate::enums::ProjectSMTPSecure>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        if let Some(value) = host {
            params.insert("host".to_string(), json!(value));
        }
        if let Some(value) = port {
            params.insert("port".to_string(), json!(value));
        }
        if let Some(value) = username {
            params.insert("username".to_string(), json!(value));
        }
        if let Some(value) = password {
            params.insert("password".to_string(), json!(value));
        }
        if let Some(value) = sender_email {
            params.insert("senderEmail".to_string(), json!(value));
        }
        if let Some(value) = sender_name {
            params.insert("senderName".to_string(), json!(value));
        }
        if let Some(value) = reply_to_email {
            params.insert("replyToEmail".to_string(), json!(value));
        }
        if let Some(value) = reply_to_name {
            params.insert("replyToName".to_string(), json!(value));
        }
        if let Some(value) = secure {
            params.insert("secure".to_string(), json!(value));
        }
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/smtp".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Send a test email to verify SMTP configuration.
    pub async fn create_smtp_test(
        &self,
        emails: impl IntoIterator<Item = impl Into<String>>,
    ) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        params.insert(
            "emails".to_string(),
            json!(emails
                .into_iter()
                .map(|s| s.into())
                .collect::<Vec<String>>()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/smtp/tests".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all custom email templates configured for the project. This
    /// endpoint returns an array of all configured email templates and their
    /// locales.
    pub async fn list_email_templates(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::EmailTemplateList> {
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

        let path = "/project/templates/email".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update a custom email template for the specified locale and type. Use this
    /// endpoint to modify the content of your email templates.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_email_template(
        &self,
        template_id: crate::enums::ProjectEmailTemplateId,
        locale: Option<crate::enums::ProjectEmailTemplateLocale>,
        subject: Option<&str>,
        message: Option<&str>,
        sender_name: Option<&str>,
        sender_email: Option<&str>,
        reply_to_email: Option<&str>,
        reply_to_name: Option<&str>,
    ) -> crate::error::Result<crate::models::EmailTemplate> {
        let mut params = HashMap::new();
        params.insert("templateId".to_string(), json!(template_id));
        if let Some(value) = locale {
            params.insert("locale".to_string(), json!(value));
        }
        if let Some(value) = subject {
            params.insert("subject".to_string(), json!(value));
        }
        if let Some(value) = message {
            params.insert("message".to_string(), json!(value));
        }
        if let Some(value) = sender_name {
            params.insert("senderName".to_string(), json!(value));
        }
        if let Some(value) = sender_email {
            params.insert("senderEmail".to_string(), json!(value));
        }
        if let Some(value) = reply_to_email {
            params.insert("replyToEmail".to_string(), json!(value));
        }
        if let Some(value) = reply_to_name {
            params.insert("replyToName".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/templates/email".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a custom email template for the specified locale and type. This
    /// endpoint returns the template content, subject, and other configuration
    /// details.
    pub async fn get_email_template(
        &self,
        template_id: crate::enums::ProjectEmailTemplateId,
        locale: Option<crate::enums::ProjectEmailTemplateLocale>,
    ) -> crate::error::Result<crate::models::EmailTemplate> {
        let mut params = HashMap::new();
        if let Some(value) = locale {
            params.insert("locale".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/templates/email/{templateId}".to_string().replace(
            "{templateId}",
            &Client::encode_path(&template_id.to_string()),
        );

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all project environment variables.
    pub async fn list_variables(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::VariableList> {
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

        let path = "/project/variables".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new project environment variable. These variables can be accessed
    /// by all functions and sites in the project.
    pub async fn create_variable(
        &self,
        variable_id: impl Into<String>,
        key: impl Into<String>,
        value: impl Into<String>,
        secret: Option<bool>,
        description: Option<&str>,
    ) -> crate::error::Result<crate::models::Variable> {
        let mut params = HashMap::new();
        params.insert("variableId".to_string(), json!(variable_id.into()));
        params.insert("key".to_string(), json!(key.into()));
        params.insert("value".to_string(), json!(value.into()));
        if let Some(value) = secret {
            params.insert("secret".to_string(), json!(value));
        }
        if let Some(value) = description {
            params.insert("description".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/variables".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a variable by its unique ID.
    pub async fn get_variable(
        &self,
        variable_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Variable> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let variable_id = variable_id.into();
        if variable_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"variableId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/variables/{variableId}"
            .to_string()
            .replace("{variableId}", &Client::encode_path(&variable_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update variable by its unique ID.
    pub async fn update_variable(
        &self,
        variable_id: impl Into<String>,
        key: Option<&str>,
        value: Option<&str>,
        secret: Option<bool>,
        description: Option<&str>,
    ) -> crate::error::Result<crate::models::Variable> {
        let mut params = HashMap::new();
        if let Some(value) = key {
            params.insert("key".to_string(), json!(value));
        }
        if let Some(value) = value {
            params.insert("value".to_string(), json!(value));
        }
        if let Some(value) = secret {
            params.insert("secret".to_string(), json!(value));
        }
        if let Some(value) = description {
            params.insert("description".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let variable_id = variable_id.into();
        if variable_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"variableId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/variables/{variableId}"
            .to_string()
            .replace("{variableId}", &Client::encode_path(&variable_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a variable by its unique ID.
    pub async fn delete_variable(
        &self,
        variable_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let variable_id = variable_id.into();
        if variable_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"variableId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/variables/{variableId}"
            .to_string()
            .replace("{variableId}", &Client::encode_path(&variable_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of video profiles in the current project (`GET
    /// /v1/project/videos/profiles`). Every profile is returned regardless of
    /// codec. Filter with `queries`, for example `Query.equal('codec', ['h264'])`
    /// for one encode ladder, or on `name`, `width`, `height`, `videoBitRate` and
    /// `audioBitRate`. Search with `Query.search()` on the `search` attribute.
    pub async fn list_video_profiles(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::VideoProfileList> {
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

        let path = "/project/videos/profiles".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a video profile (`POST /v1/project/videos/profiles`) describing an
    /// encoding target: output dimensions, video/audio bitrates, and encode codec.
    /// Only codecs enabled on this instance are accepted; the default is `h264`. A
    /// disabled codec is rejected. Creating a profile with the same width, height,
    /// bitrates, and codec fails with `video_profile_already_exists`. Bitrates are
    /// in bits per second and must be multiples of 1000. Renditions are encoded
    /// against a profile.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_video_profile(
        &self,
        profile_id: impl Into<String>,
        name: impl Into<String>,
        video_bit_rate: i64,
        audio_bit_rate: i64,
        width: i64,
        height: i64,
        codec: Option<crate::enums::VideoCodecId>,
    ) -> crate::error::Result<crate::models::VideoProfile> {
        let mut params = HashMap::new();
        params.insert("profileId".to_string(), json!(profile_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        params.insert("videoBitRate".to_string(), json!(video_bit_rate));
        params.insert("audioBitRate".to_string(), json!(audio_bit_rate));
        params.insert("width".to_string(), json!(width));
        params.insert("height".to_string(), json!(height));
        if let Some(value) = codec {
            params.insert("codec".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/project/videos/profiles".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a video profile by its unique ID (`GET
    /// /v1/project/videos/profiles/:profileId`).
    pub async fn get_video_profile(
        &self,
        profile_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::VideoProfile> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let profile_id = profile_id.into();
        if profile_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"profileId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/videos/profiles/{profileId}"
            .to_string()
            .replace("{profileId}", &Client::encode_path(&profile_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update a video profile by its unique ID (`PATCH
    /// /v1/project/videos/profiles/:profileId`). Existing renditions are not
    /// re-encoded. Changing the profile onto the same width, height, bitrates, and
    /// codec as another profile fails with `video_profile_already_exists`.
    pub async fn update_video_profile(
        &self,
        profile_id: impl Into<String>,
        name: Option<&str>,
        video_bit_rate: Option<i64>,
        audio_bit_rate: Option<i64>,
        width: Option<i64>,
        height: Option<i64>,
    ) -> crate::error::Result<crate::models::VideoProfile> {
        let mut params = HashMap::new();
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        if let Some(value) = video_bit_rate {
            params.insert("videoBitRate".to_string(), json!(value));
        }
        if let Some(value) = audio_bit_rate {
            params.insert("audioBitRate".to_string(), json!(value));
        }
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let profile_id = profile_id.into();
        if profile_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"profileId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/videos/profiles/{profileId}"
            .to_string()
            .replace("{profileId}", &Client::encode_path(&profile_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a video profile by its unique ID (`DELETE
    /// /v1/project/videos/profiles/:profileId`). Renditions already encoded
    /// against it are left in place.
    pub async fn delete_video_profile(
        &self,
        profile_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let profile_id = profile_id.into();
        if profile_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"profileId\"",
                None,
                String::new(),
            ));
        }

        let path = "/project/videos/profiles/{profileId}"
            .to_string()
            .replace("{profileId}", &Client::encode_path(&profile_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Project {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_creation() {
        let client = Client::new();
        let service = Project::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
