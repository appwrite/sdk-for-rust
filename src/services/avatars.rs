//! Avatars service for Appwrite SDK

use crate::client::Client;
use crate::input_file::InputFile;
use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Avatars service aims to help you complete everyday tasks related to
/// your app image, icons, and avatars.
#[derive(Debug, Clone)]
pub struct Avatars {
    client: Client,
}

impl Avatars {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// You can use this endpoint to show different browser icons to your users.
    /// The code argument receives the browser code as it appears in your user [GET
    /// /account/sessions](https://appwrite.io/docs/references/cloud/client-web/account#getSessions)
    /// endpoint. Use width, height and quality arguments to change the output
    /// settings.
    ///
    /// When one dimension is specified and the other is 0, the image is scaled
    /// with preserved aspect ratio. If both dimensions are 0, the API provides an
    /// image at source quality. If dimensions are not specified, the default size
    /// of image returned is 100x100px.
    pub async fn get_browser(
        &self,
        code: crate::enums::Browser,
        width: Option<i64>,
        height: Option<i64>,
        quality: Option<i64>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        if let Some(value) = quality {
            params.insert("quality".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/png".to_string());

        let path = "/avatars/browsers/{code}"
            .to_string()
            .replace("{code}", &Client::encode_path(&code.to_string()));

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// The credit card endpoint will return you the icon of the credit card
    /// provider you need. Use width, height and quality arguments to change the
    /// output settings.
    ///
    /// When one dimension is specified and the other is 0, the image is scaled
    /// with preserved aspect ratio. If both dimensions are 0, the API provides an
    /// image at source quality. If dimensions are not specified, the default size
    /// of image returned is 100x100px.
    pub async fn get_credit_card(
        &self,
        code: crate::enums::CreditCard,
        width: Option<i64>,
        height: Option<i64>,
        quality: Option<i64>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        if let Some(value) = quality {
            params.insert("quality".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/png".to_string());

        let path = "/avatars/credit-cards/{code}"
            .to_string()
            .replace("{code}", &Client::encode_path(&code.to_string()));

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to fetch the favorite icon (AKA favicon) of any remote
    /// website URL.
    ///
    /// This endpoint does not follow HTTP redirects.
    pub async fn get_favicon(&self, url: impl Into<String>) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        params.insert("url".to_string(), json!(url.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/*".to_string());

        let path = "/avatars/favicon".to_string();

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// You can use this endpoint to show different country flags icons to your
    /// users. The code argument receives the 2 letter country code. Use width,
    /// height and quality arguments to change the output settings. Country codes
    /// follow the [ISO 3166-1](https://en.wikipedia.org/wiki/ISO_3166-1) standard.
    ///
    /// When one dimension is specified and the other is 0, the image is scaled
    /// with preserved aspect ratio. If both dimensions are 0, the API provides an
    /// image at source quality. If dimensions are not specified, the default size
    /// of image returned is 100x100px.
    pub async fn get_flag(
        &self,
        code: crate::enums::Flag,
        width: Option<i64>,
        height: Option<i64>,
        quality: Option<i64>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        if let Some(value) = quality {
            params.insert("quality".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/png".to_string());

        let path = "/avatars/flags/{code}"
            .to_string()
            .replace("{code}", &Client::encode_path(&code.to_string()));

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to fetch a remote image URL and crop it to any image size
    /// you want. This endpoint is very useful if you need to crop and display
    /// remote images in your app or in case you want to make sure a 3rd party
    /// image is properly served using a TLS protocol.
    ///
    /// When one dimension is specified and the other is 0, the image is scaled
    /// with preserved aspect ratio. If both dimensions are 0, the API provides an
    /// image at source quality. If dimensions are not specified, the default size
    /// of image returned is 400x400px.
    ///
    /// This endpoint does not follow HTTP redirects.
    pub async fn get_image(
        &self,
        url: impl Into<String>,
        width: Option<i64>,
        height: Option<i64>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        params.insert("url".to_string(), json!(url.into()));
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/*".to_string());

        let path = "/avatars/image".to_string();

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to show your user initials avatar icon on your website or
    /// app. By default, this route will try to print your logged-in user name or
    /// email initials. You can also overwrite the user name if you pass the 'name'
    /// parameter. If no name is given and no user is logged, an empty avatar will
    /// be returned.
    ///
    /// You can use the color and background params to change the avatar colors. By
    /// default, a random theme will be selected. The random theme will persist for
    /// the user's initials when reloading the same theme will always return for
    /// the same initials.
    ///
    /// When one dimension is specified and the other is 0, the image is scaled
    /// with preserved aspect ratio. If both dimensions are 0, the API provides an
    /// image at source quality. If dimensions are not specified, the default size
    /// of image returned is 100x100px.
    pub async fn get_initials(
        &self,
        name: Option<&str>,
        width: Option<i64>,
        height: Option<i64>,
        background: Option<&str>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        if let Some(value) = background {
            params.insert("background".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/png".to_string());

        let path = "/avatars/initials".to_string();

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Returns the best available profile photo for a user. The endpoint tries
    /// each source in priority order and returns the first successful result: a
    /// custom uploaded photo (see avatars.updatePhoto), OAuth2 identity photo,
    /// Gravatar, Libravatar, Appwrite Initials, built-in static fallback.
    ///
    /// Passing `userId` — `current()` for the authenticated user — resolves
    /// the photo from everything known about that user: identity photos, email,
    /// and name. An explicit `emailHash` or `name` then overrides just that value,
    /// and the user's remaining sources stay in the chain. Without `userId`,
    /// passing `emailHash` and/or `name` resolves the avatar from those values
    /// alone: the hash is looked up on Gravatar and Libravatar, the name is
    /// rendered as initials, and the session user stays out of the chain so their
    /// own photo never shadows the avatar being asked for. When nothing is passed,
    /// the photo resolves for the currently authenticated user. Emails are only
    /// ever accepted pre-hashed, so no address ends up in a URL.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_photo(
        &self,
        width: Option<i64>,
        height: Option<i64>,
        quality: Option<i64>,
        output: Option<&str>,
        rating: Option<&str>,
        user_id: Option<&str>,
        email_hash: Option<&str>,
        name: Option<&str>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        if let Some(value) = quality {
            params.insert("quality".to_string(), json!(value));
        }
        if let Some(value) = output {
            params.insert("output".to_string(), json!(value));
        }
        if let Some(value) = rating {
            params.insert("rating".to_string(), json!(value));
        }
        if let Some(value) = user_id {
            params.insert("userId".to_string(), json!(value));
        }
        if let Some(value) = email_hash {
            params.insert("emailHash".to_string(), json!(value));
        }
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/*".to_string());

        let path = "/avatars/photo".to_string();

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the profile photo of the currently authenticated user, or of the
    /// user passed as `userId`. Setting another user's photo needs the
    /// `users.write` scope, so only API keys and Console admins can pass `userId`.
    /// The uploaded image takes priority over every other photo source, including
    /// OAuth2 identity photos, Gravatar, and Libravatar. Updating an already
    /// customized photo replaces it. The image must be at most 5MB and is sent in
    /// a single request.
    pub async fn update_photo(
        &self,
        file: InputFile,
        user_id: Option<&str>,
    ) -> crate::error::Result<crate::models::Account> {
        let mut params = HashMap::new();
        if let Some(value) = user_id {
            params.insert("userId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert(
            "content-type".to_string(),
            "multipart/form-data".to_string(),
        );
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/avatars/photo".to_string();

        self.client
            .single_upload(Method::PUT, &path, Some(api_headers), params, "file", file)
            .await
    }

    /// Delete the profile photo of the currently authenticated user, or of the
    /// user passed as `userId`, and store the built-in static placeholder in its
    /// place. The placeholder is the user's photo from then on, so it takes
    /// priority over every other photo source — OAuth2 identity photos,
    /// Gravatar, Libravatar, and initials — until a new photo is uploaded with
    /// avatars.updatePhoto.
    pub async fn delete_photo(&self, user_id: Option<&str>) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        if let Some(value) = user_id {
            params.insert("userId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/avatars/photo".to_string();

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Converts a given plain text to a QR code image. You can use the query
    /// parameters to change the size and style of the resulting image.
    pub async fn get_qr(
        &self,
        text: impl Into<String>,
        size: Option<i64>,
        margin: Option<i64>,
        download: Option<bool>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        params.insert("text".to_string(), json!(text.into()));
        if let Some(value) = size {
            params.insert("size".to_string(), json!(value));
        }
        if let Some(value) = margin {
            params.insert("margin".to_string(), json!(value));
        }
        if let Some(value) = download {
            params.insert("download".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/png".to_string());

        let path = "/avatars/qr".to_string();

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Use this endpoint to capture a screenshot of any website URL. This endpoint
    /// uses a headless browser to render the webpage and capture it as an image.
    ///
    /// You can configure the browser viewport size, theme, user agent,
    /// geolocation, permissions, and more. Capture either just the viewport or the
    /// full page scroll.
    ///
    /// When width and height are specified, the image is resized accordingly. If
    /// both dimensions are 0, the API provides an image at original size. If
    /// dimensions are not specified, the default viewport size is 1280x720px.
    ///
    /// Set `output` to `auto` to receive avif or webp when the `Accept` header of
    /// your request supports it, falling back to png.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_screenshot(
        &self,
        url: impl Into<String>,
        headers: Option<serde_json::Value>,
        viewport_width: Option<i64>,
        viewport_height: Option<i64>,
        scale: Option<f64>,
        theme: Option<crate::enums::BrowserTheme>,
        user_agent: Option<&str>,
        fullpage: Option<bool>,
        locale: Option<&str>,
        timezone: Option<crate::enums::Timezone>,
        latitude: Option<f64>,
        longitude: Option<f64>,
        accuracy: Option<f64>,
        touch: Option<bool>,
        permissions: Option<Vec<crate::enums::BrowserPermission>>,
        sleep: Option<i64>,
        width: Option<i64>,
        height: Option<i64>,
        quality: Option<i64>,
        output: Option<crate::enums::ImageFormat>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        params.insert("url".to_string(), json!(url.into()));
        if let Some(value) = headers {
            params.insert("headers".to_string(), json!(value));
        }
        if let Some(value) = viewport_width {
            params.insert("viewportWidth".to_string(), json!(value));
        }
        if let Some(value) = viewport_height {
            params.insert("viewportHeight".to_string(), json!(value));
        }
        if let Some(value) = scale {
            params.insert("scale".to_string(), json!(value));
        }
        if let Some(value) = theme {
            params.insert("theme".to_string(), json!(value));
        }
        if let Some(value) = user_agent {
            params.insert("userAgent".to_string(), json!(value));
        }
        if let Some(value) = fullpage {
            params.insert("fullpage".to_string(), json!(value));
        }
        if let Some(value) = locale {
            params.insert("locale".to_string(), json!(value));
        }
        if let Some(value) = timezone {
            params.insert("timezone".to_string(), json!(value));
        }
        if let Some(value) = latitude {
            params.insert("latitude".to_string(), json!(value));
        }
        if let Some(value) = longitude {
            params.insert("longitude".to_string(), json!(value));
        }
        if let Some(value) = accuracy {
            params.insert("accuracy".to_string(), json!(value));
        }
        if let Some(value) = touch {
            params.insert("touch".to_string(), json!(value));
        }
        if let Some(value) = permissions {
            params.insert("permissions".to_string(), json!(value));
        }
        if let Some(value) = sleep {
            params.insert("sleep".to_string(), json!(value));
        }
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        if let Some(value) = quality {
            params.insert("quality".to_string(), json!(value));
        }
        if let Some(value) = output {
            params.insert("output".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/*".to_string());

        let path = "/avatars/screenshots".to_string();

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Returns the photo of a team: the uploaded photo (see
    /// avatars.updateTeamPhoto), else the initials of the team name, else a
    /// built-in static placeholder.
    pub async fn get_team_photo(
        &self,
        team_id: impl Into<String>,
        width: Option<i64>,
        height: Option<i64>,
        quality: Option<i64>,
        output: Option<&str>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        if let Some(value) = width {
            params.insert("width".to_string(), json!(value));
        }
        if let Some(value) = height {
            params.insert("height".to_string(), json!(value));
        }
        if let Some(value) = quality {
            params.insert("quality".to_string(), json!(value));
        }
        if let Some(value) = output {
            params.insert("output".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "image/*".to_string());

        let team_id = team_id.into();
        if team_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"teamId\"",
                None,
                String::new(),
            ));
        }

        let path = "/avatars/teams/{teamId}/photo"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the photo of a team. Updating an already customized photo replaces
    /// it. The image must be at most 5MB and is sent in a single request.
    pub async fn update_team_photo(
        &self,
        team_id: impl Into<String>,
        file: InputFile,
    ) -> crate::error::Result<crate::models::Team> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert(
            "content-type".to_string(),
            "multipart/form-data".to_string(),
        );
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

        let path = "/avatars/teams/{teamId}/photo"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .single_upload(Method::PUT, &path, Some(api_headers), params, "file", file)
            .await
    }

    /// Delete the photo of a team and store the built-in static placeholder in its
    /// place. The placeholder is the team's photo from then on, so it takes
    /// priority over the initials of the team name until a new photo is uploaded
    /// with avatars.updateTeamPhoto.
    pub async fn delete_team_photo(&self, team_id: impl Into<String>) -> crate::error::Result<()> {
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

        let path = "/avatars/teams/{teamId}/photo"
            .to_string()
            .replace("{teamId}", &Client::encode_path(&team_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Avatars {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_avatars_creation() {
        let client = Client::new();
        let service = Avatars::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
