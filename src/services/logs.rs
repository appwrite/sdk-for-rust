//! Logs service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Logs service allows you to read the log lines your functions and sites
/// write to stdout and stderr.
#[derive(Debug, Clone)]
pub struct Logs {
    client: Client,
}

impl Logs {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List the log lines a resource wrote to stdout and stderr, newest first.
    /// Leave out resourceType and resourceId to list every resource in the
    /// project. Each row is stamped with the region that served it. Results are
    /// limited to your plan's log retention.
    pub async fn list(
        &self,
        resource_type: Option<&str>,
        resource_id: Option<&str>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::RuntimeLogList> {
        let mut params = HashMap::new();
        if let Some(value) = resource_type {
            params.insert("resourceType".to_string(), json!(value));
        }
        if let Some(value) = resource_id {
            params.insert("resourceId".to_string(), json!(value));
        }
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

        let path = "/logs".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a log line by its unique ID. The log must belong to the given resource
    /// and fall within your plan's log retention.
    pub async fn get(
        &self,
        log_id: impl Into<String>,
        resource_type: impl Into<String>,
        resource_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::RuntimeLog> {
        let mut params = HashMap::new();
        params.insert("resourceType".to_string(), json!(resource_type.into()));
        params.insert("resourceId".to_string(), json!(resource_id.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let log_id = log_id.into();
        if log_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"logId\"",
                None,
                String::new(),
            ));
        }

        let path = "/logs/{logId}"
            .to_string()
            .replace("{logId}", &Client::encode_path(&log_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Logs {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logs_creation() {
        let client = Client::new();
        let service = Logs::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
