//! Teams service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Teams service allows you to group users of your project and to enable
/// them to share read and write access to your project resources
#[derive(Debug, Clone)]
pub struct Teams {
    client: Client,
}

impl Teams {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Get a list of all the teams in which the current user is a member. You can
    /// use the parameters to filter your results.
    pub async fn list(
        &self,
        queries: Option<Vec<String>>,
        search: Option<&str>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::TeamList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = search {
            params.insert("search".to_string(), json!(value));
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/teams".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new team. The user who creates the team will automatically be
    /// assigned as the owner of the team. Only the users with the owner role can
    /// invite new members, add new owners and delete or update the team.
    pub async fn create(
        &self,
        team_id: impl Into<String>,
        name: impl Into<String>,
        roles: Option<Vec<String>>,
    ) -> crate::error::Result<crate::models::Team> {
        let mut params = HashMap::new();
        params.insert("teamId".to_string(), json!(team_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        if let Some(value) = roles {
            params.insert(
                "roles".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/teams".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a team by its ID. All team members have read access for this resource.
    pub async fn get(
        &self,
        team_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Team> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the team's name by its unique ID.
    pub async fn update_name(
        &self,
        team_id: impl Into<String>,
        name: impl Into<String>,
    ) -> crate::error::Result<crate::models::Team> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a team using its ID. Only team members with the owner role can
    /// delete the team.
    pub async fn delete(&self, team_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// List app installations on a team. Any team member can read installations.
    pub async fn list_installations(
        &self,
        team_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::AppInstallationList> {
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

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/installations"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Install an app on a team. When authenticated as a user, only team members
    /// with the owner role can install apps. Requests using an API key or in admin
    /// mode can install apps on any team. The installation is granted the scopes
    /// the app currently requests.
    pub async fn create_installation(
        &self,
        team_id: impl Into<String>,
        app_id: impl Into<String>,
        authorization_details: Option<&str>,
    ) -> crate::error::Result<crate::models::AppInstallation> {
        let mut params = HashMap::new();
        params.insert("appId".to_string(), json!(app_id.into()));
        if let Some(value) = authorization_details {
            params.insert("authorizationDetails".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/installations"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get an app installation on a team by its unique ID. Any team member can
    /// read installations.
    pub async fn get_installation(
        &self,
        team_id: impl Into<String>,
        installation_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::AppInstallation> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/installations/{installationId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update an app installation on a team. Only team members with the owner role
    /// can update installations. The installation's granted scopes are refreshed
    /// to the scopes the app currently requests; previously issued installation
    /// access tokens are revoked.
    pub async fn update_installation(
        &self,
        team_id: impl Into<String>,
        installation_id: impl Into<String>,
        authorization_details: Option<&str>,
    ) -> crate::error::Result<crate::models::AppInstallation> {
        let mut params = HashMap::new();
        if let Some(value) = authorization_details {
            params.insert("authorizationDetails".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/installations/{installationId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Uninstall an app from a team by its installation ID. Only team members with
    /// the owner role can remove installations. Previously issued installation
    /// access tokens are revoked.
    pub async fn delete_installation(
        &self,
        team_id: impl Into<String>,
        installation_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/installations/{installationId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to list a team's members using the team's ID. All team
    /// members have read access to this endpoint. Hide sensitive attributes from
    /// the response by toggling membership privacy in the Console.
    pub async fn list_memberships(
        &self,
        team_id: impl Into<String>,
        queries: Option<Vec<String>>,
        search: Option<&str>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::MembershipList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = search {
            params.insert("search".to_string(), json!(value));
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/memberships"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Invite a new member to join your team. Provide an ID for existing users, or
    /// invite unregistered users using an email or phone number. If initiated from
    /// a Client SDK, Appwrite will send an email or sms with a link to join the
    /// team to the invited user, and an account will be created for them if one
    /// doesn't exist. If initiated from a Server SDK, the new member will be added
    /// automatically to the team.
    ///
    /// You only need to provide one of a user ID, email, or phone number. Appwrite
    /// will prioritize accepting the user ID > email > phone number if you provide
    /// more than one of these parameters.
    ///
    /// Use the `url` parameter to redirect the user from the invitation email to
    /// your app. After the user is redirected, use the [Update Team Membership
    /// Status](https://appwrite.io/docs/references/cloud/client-web/teams#updateMembershipStatus)
    /// endpoint to allow the user to accept the invitation to the team.
    ///
    /// Please note that to avoid a [Redirect
    /// Attack](https://github.com/OWASP/CheatSheetSeries/blob/master/cheatsheets/Unvalidated_Redirects_and_Forwards_Cheat_Sheet.md)
    /// Appwrite will accept the only redirect URLs under the domains you have
    /// added as a platform on the Appwrite Console.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_membership(
        &self,
        team_id: impl Into<String>,
        roles: impl IntoIterator<Item = impl Into<String>>,
        email: Option<&str>,
        user_id: Option<&str>,
        phone: Option<&str>,
        url: Option<&str>,
        name: Option<&str>,
        membership_id: Option<&str>,
    ) -> crate::error::Result<crate::models::Membership> {
        let mut params = HashMap::new();
        if let Some(value) = email {
            params.insert("email".to_string(), json!(value));
        }
        if let Some(value) = user_id {
            params.insert("userId".to_string(), json!(value));
        }
        if let Some(value) = phone {
            params.insert("phone".to_string(), json!(value));
        }
        params.insert(
            "roles".to_string(),
            json!(roles.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
        );
        if let Some(value) = url {
            params.insert("url".to_string(), json!(value));
        }
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        if let Some(value) = membership_id {
            params.insert("membershipId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/memberships"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a team member by the membership unique id. All team members have read
    /// access for this resource. Hide sensitive attributes from the response by
    /// toggling membership privacy in the Console.
    pub async fn get_membership(
        &self,
        team_id: impl Into<String>,
        membership_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Membership> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let membership_id = membership_id.into();
        if membership_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"membershipId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/memberships/{membershipId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{membershipId}", &Client::encode_path(&membership_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Modify the roles of a team member. Only team members with the owner role
    /// have access to this endpoint. Learn more about [roles and
    /// permissions](https://appwrite.io/docs/permissions).
    pub async fn update_membership(
        &self,
        team_id: impl Into<String>,
        membership_id: impl Into<String>,
        roles: impl IntoIterator<Item = impl Into<String>>,
    ) -> crate::error::Result<crate::models::Membership> {
        let mut params = HashMap::new();
        params.insert(
            "roles".to_string(),
            json!(roles.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let membership_id = membership_id.into();
        if membership_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"membershipId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/memberships/{membershipId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{membershipId}", &Client::encode_path(&membership_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// This endpoint allows a user to leave a team or for a team owner to delete
    /// the membership of any other team member. You can also use this endpoint to
    /// delete a user membership even if it is not accepted.
    pub async fn delete_membership(
        &self,
        team_id: impl Into<String>,
        membership_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let membership_id = membership_id.into();
        if membership_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"membershipId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/memberships/{membershipId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{membershipId}", &Client::encode_path(&membership_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to allow a user to accept an invitation to join a team
    /// after being redirected back to your app from the invitation email received
    /// by the user.
    ///
    /// If the request is successful, a session for the user is automatically
    /// created.
    pub async fn update_membership_status(
        &self,
        team_id: impl Into<String>,
        membership_id: impl Into<String>,
        user_id: impl Into<String>,
        secret: impl Into<String>,
    ) -> crate::error::Result<crate::models::Membership> {
        let mut params = HashMap::new();
        params.insert("userId".to_string(), json!(user_id.into()));
        params.insert("secret".to_string(), json!(secret.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let membership_id = membership_id.into();
        if membership_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"membershipId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/memberships/{membershipId}/status"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{membershipId}", &Client::encode_path(&membership_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the team's shared preferences by its unique ID. If a preference doesn't
    /// need to be shared by all team members, prefer storing them in [user
    /// preferences](https://appwrite.io/docs/references/cloud/client-web/account#getPrefs).
    pub async fn get_prefs(
        &self,
        team_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Preferences> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/prefs"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the team's preferences by its unique ID. The object you pass is
    /// stored as is and replaces any previous value. The maximum allowed prefs
    /// size is 64kB and throws an error if exceeded.
    pub async fn update_prefs(
        &self,
        team_id: impl Into<String>,
        prefs: serde_json::Value,
    ) -> crate::error::Result<crate::models::Preferences> {
        let mut params = HashMap::new();
        params.insert("prefs".to_string(), json!(prefs));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/prefs"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// List the domains a team claimed for single sign-on, with their verification
    /// status and the TXT record that proves each one.
    pub async fn list_sso_domains(
        &self,
        team_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::SsoDomainList> {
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

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/domains"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Claim a domain for the team's single sign-on. Prove the team owns it by
    /// adding the TXT record the response names (`recordName` holding
    /// `recordValue`), then verify it with `updateSSODomainStatus`. The team's
    /// identity providers sign in only emails on its verified domains.
    pub async fn create_sso_domain(
        &self,
        team_id: impl Into<String>,
        domain: impl Into<String>,
    ) -> crate::error::Result<crate::models::SsoDomain> {
        let mut params = HashMap::new();
        params.insert("domain".to_string(), json!(domain.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/domains"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get one of a team's SSO domains, with its verification status and the TXT
    /// record that proves it.
    pub async fn get_sso_domain(
        &self,
        team_id: impl Into<String>,
        domain_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::SsoDomain> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let domain_id = domain_id.into();
        if domain_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"domainId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/domains/{domainId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{domainId}", &Client::encode_path(&domain_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Release one of a team's SSO domains. The team's identity providers stop
    /// signing in emails on it; people who already joined stay members.
    pub async fn delete_sso_domain(
        &self,
        team_id: impl Into<String>,
        domain_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let domain_id = domain_id.into();
        if domain_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"domainId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/domains/{domainId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{domainId}", &Client::encode_path(&domain_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Verify a team's SSO domain: checks the TXT record the domain names
    /// (`recordName` holding `recordValue`), and marks the domain verified when it
    /// is there.
    pub async fn update_sso_domain_status(
        &self,
        team_id: impl Into<String>,
        domain_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::SsoDomain> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let domain_id = domain_id.into();
        if domain_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"domainId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/domains/{domainId}/status"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{domainId}", &Client::encode_path(&domain_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// List the team's identity providers for single sign-on. Client secrets are
    /// never returned.
    pub async fn list_sso_providers(
        &self,
        team_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::SsoProviderList> {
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

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/providers"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Connect an OpenID Connect identity provider to the team for single sign-on.
    /// People with an email on one of the team's verified SSO domains sign in
    /// through it and join the team with its roles. Pass the discovery URL; the
    /// authorization, token and user info URLs override what it publishes. Only
    /// team owners can connect identity providers.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_oidc_sso_provider(
        &self,
        team_id: impl Into<String>,
        name: impl Into<String>,
        roles: impl IntoIterator<Item = impl Into<String>>,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        well_known_url: Option<&str>,
        authorization_url: Option<&str>,
        token_url: Option<&str>,
        user_info_url: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::SsoProvider> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert(
            "roles".to_string(),
            json!(roles.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
        );
        params.insert("clientId".to_string(), json!(client_id.into()));
        params.insert("clientSecret".to_string(), json!(client_secret.into()));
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
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/providers/oidc"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update one of the team's OpenID Connect identity providers. Omit the client
    /// secret to keep the stored one. Only team owners can change identity
    /// providers.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_oidc_sso_provider(
        &self,
        team_id: impl Into<String>,
        provider_id: impl Into<String>,
        name: impl Into<String>,
        roles: impl IntoIterator<Item = impl Into<String>>,
        client_id: impl Into<String>,
        client_secret: Option<&str>,
        well_known_url: Option<&str>,
        authorization_url: Option<&str>,
        token_url: Option<&str>,
        user_info_url: Option<&str>,
        enabled: Option<bool>,
    ) -> crate::error::Result<crate::models::SsoProvider> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert(
            "roles".to_string(),
            json!(roles.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
        );
        params.insert("clientId".to_string(), json!(client_id.into()));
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
        if let Some(value) = enabled {
            params.insert("enabled".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let provider_id = provider_id.into();
        if provider_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"providerId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/providers/oidc/{providerId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{providerId}", &Client::encode_path(&provider_id));

        self.client
            .call(Method::PUT, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get one of the team's identity providers for single sign-on. The client
    /// secret is never returned.
    pub async fn get_sso_provider(
        &self,
        team_id: impl Into<String>,
        provider_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::SsoProvider> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let provider_id = provider_id.into();
        if provider_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"providerId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/providers/{providerId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{providerId}", &Client::encode_path(&provider_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Disconnect one of the team's identity providers. People who joined through
    /// it stay members.
    pub async fn delete_sso_provider(
        &self,
        team_id: impl Into<String>,
        provider_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let provider_id = provider_id.into();
        if provider_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"providerId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/providers/{providerId}"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id))
            .replace("{providerId}", &Client::encode_path(&provider_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Require single sign-on for a team, or stop requiring it. While required,
    /// members with an email on the team's verified domains can reach the team
    /// only on a session from single sign-on. Owners are never required: they can
    /// always sign in with any method, so a broken identity provider cannot lock
    /// the team out. Requiring it needs a verified domain and an enabled identity
    /// provider.
    pub async fn update_sso_required(
        &self,
        team_id: impl Into<String>,
        required: bool,
    ) -> crate::error::Result<crate::models::Team> {
        let mut params = HashMap::new();
        params.insert("required".to_string(), json!(required));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/teams/{teamId}/sso/required"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Teams {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_teams_creation() {
        let client = Client::new();
        let service = Teams::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
