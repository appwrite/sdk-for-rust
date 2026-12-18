//! UsageBillingPlan model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// usageBillingPlan
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageBillingPlan {
    /// Bandwidth additional resources
    #[serde(rename = "bandwidth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bandwidth: Option<crate::models::AdditionalResource>,
    /// Executions additional resources
    #[serde(rename = "executions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executions: Option<crate::models::AdditionalResource>,
    /// Member additional resources
    #[serde(rename = "member")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<crate::models::AdditionalResource>,
    /// Realtime additional resources
    #[serde(rename = "realtime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realtime: Option<crate::models::AdditionalResource>,
    /// Realtime messages additional resources
    #[serde(rename = "realtimeMessages")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realtime_messages: Option<crate::models::AdditionalResource>,
    /// Realtime bandwidth additional resources
    #[serde(rename = "realtimeBandwidth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realtime_bandwidth: Option<crate::models::AdditionalResource>,
    /// Storage additional resources
    #[serde(rename = "storage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storage: Option<crate::models::AdditionalResource>,
    /// User additional resources
    #[serde(rename = "users")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<crate::models::AdditionalResource>,
    /// GBHour additional resources
    #[serde(rename = "GBHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gb_hours: Option<crate::models::AdditionalResource>,
    /// Image transformation additional resources
    #[serde(rename = "imageTransformations")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_transformations: Option<crate::models::AdditionalResource>,
    /// Credits additional resources
    #[serde(rename = "credits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits: Option<crate::models::AdditionalResource>,
    /// Analytics event additional resources
    #[serde(rename = "analyticsEvents")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analytics_events: Option<crate::models::AdditionalResource>,
    /// Review credit additional resources
    #[serde(rename = "reviewCredits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_credits: Option<crate::models::AdditionalResource>,
    /// Generated screenshot additional resources
    #[serde(rename = "screenshotsGenerated")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshots_generated: Option<crate::models::AdditionalResource>,
    /// Database write additional resources
    #[serde(rename = "databasesWrites")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub databases_writes: Option<crate::models::AdditionalResource>,
    /// Database read additional resources
    #[serde(rename = "databasesReads")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub databases_reads: Option<crate::models::AdditionalResource>,
    /// Nomic text embedding token additional resources
    #[serde(rename = "embeddingsNomicTokens")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeddings_nomic_tokens: Option<crate::models::AdditionalResource>,
    /// MiniLM text embedding token additional resources
    #[serde(rename = "embeddingsMinilmTokens")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeddings_minilm_tokens: Option<crate::models::AdditionalResource>,
    /// Dedicated database storage additional resources
    #[serde(rename = "dedicatedDbStorage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_db_storage: Option<crate::models::AdditionalResource>,
    /// Dedicated database bandwidth additional resources
    #[serde(rename = "dedicatedDbBandwidth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_db_bandwidth: Option<crate::models::AdditionalResource>,
    /// Dedicated database replica additional resources
    #[serde(rename = "dedicatedDbReplica")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_db_replica: Option<crate::models::AdditionalResource>,
    /// Dedicated database cross-region replica additional resources
    #[serde(rename = "dedicatedDbCrossRegionReplica")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_db_cross_region_replica: Option<crate::models::AdditionalResource>,
    /// Dedicated database point-in-time recovery additional resources
    #[serde(rename = "dedicatedDbPitr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_db_pitr: Option<crate::models::AdditionalResource>,
    /// Dedicated database extension additional resources
    #[serde(rename = "dedicatedDbExtensions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_db_extensions: Option<crate::models::AdditionalResource>,
}

impl UsageBillingPlan {
    /// Set bandwidth
    pub fn set_bandwidth(mut self, bandwidth: crate::models::AdditionalResource) -> Self {
        self.bandwidth = Some(bandwidth);
        self
    }

    /// Get bandwidth
    pub fn bandwidth(&self) -> Option<&crate::models::AdditionalResource> {
        self.bandwidth.as_ref()
    }

    /// Set executions
    pub fn set_executions(mut self, executions: crate::models::AdditionalResource) -> Self {
        self.executions = Some(executions);
        self
    }

    /// Get executions
    pub fn executions(&self) -> Option<&crate::models::AdditionalResource> {
        self.executions.as_ref()
    }

    /// Set member
    pub fn set_member(mut self, member: crate::models::AdditionalResource) -> Self {
        self.member = Some(member);
        self
    }

    /// Get member
    pub fn member(&self) -> Option<&crate::models::AdditionalResource> {
        self.member.as_ref()
    }

    /// Set realtime
    pub fn set_realtime(mut self, realtime: crate::models::AdditionalResource) -> Self {
        self.realtime = Some(realtime);
        self
    }

    /// Get realtime
    pub fn realtime(&self) -> Option<&crate::models::AdditionalResource> {
        self.realtime.as_ref()
    }

    /// Set realtime_messages
    pub fn set_realtime_messages(
        mut self,
        realtime_messages: crate::models::AdditionalResource,
    ) -> Self {
        self.realtime_messages = Some(realtime_messages);
        self
    }

    /// Get realtime_messages
    pub fn realtime_messages(&self) -> Option<&crate::models::AdditionalResource> {
        self.realtime_messages.as_ref()
    }

    /// Set realtime_bandwidth
    pub fn set_realtime_bandwidth(
        mut self,
        realtime_bandwidth: crate::models::AdditionalResource,
    ) -> Self {
        self.realtime_bandwidth = Some(realtime_bandwidth);
        self
    }

    /// Get realtime_bandwidth
    pub fn realtime_bandwidth(&self) -> Option<&crate::models::AdditionalResource> {
        self.realtime_bandwidth.as_ref()
    }

    /// Set storage
    pub fn set_storage(mut self, storage: crate::models::AdditionalResource) -> Self {
        self.storage = Some(storage);
        self
    }

    /// Get storage
    pub fn storage(&self) -> Option<&crate::models::AdditionalResource> {
        self.storage.as_ref()
    }

    /// Set users
    pub fn set_users(mut self, users: crate::models::AdditionalResource) -> Self {
        self.users = Some(users);
        self
    }

    /// Get users
    pub fn users(&self) -> Option<&crate::models::AdditionalResource> {
        self.users.as_ref()
    }

    /// Set gb_hours
    pub fn set_gb_hours(mut self, gb_hours: crate::models::AdditionalResource) -> Self {
        self.gb_hours = Some(gb_hours);
        self
    }

    /// Get gb_hours
    pub fn gb_hours(&self) -> Option<&crate::models::AdditionalResource> {
        self.gb_hours.as_ref()
    }

    /// Set image_transformations
    pub fn set_image_transformations(
        mut self,
        image_transformations: crate::models::AdditionalResource,
    ) -> Self {
        self.image_transformations = Some(image_transformations);
        self
    }

    /// Get image_transformations
    pub fn image_transformations(&self) -> Option<&crate::models::AdditionalResource> {
        self.image_transformations.as_ref()
    }

    /// Set credits
    pub fn set_credits(mut self, credits: crate::models::AdditionalResource) -> Self {
        self.credits = Some(credits);
        self
    }

    /// Get credits
    pub fn credits(&self) -> Option<&crate::models::AdditionalResource> {
        self.credits.as_ref()
    }

    /// Set analytics_events
    pub fn set_analytics_events(
        mut self,
        analytics_events: crate::models::AdditionalResource,
    ) -> Self {
        self.analytics_events = Some(analytics_events);
        self
    }

    /// Get analytics_events
    pub fn analytics_events(&self) -> Option<&crate::models::AdditionalResource> {
        self.analytics_events.as_ref()
    }

    /// Set review_credits
    pub fn set_review_credits(mut self, review_credits: crate::models::AdditionalResource) -> Self {
        self.review_credits = Some(review_credits);
        self
    }

    /// Get review_credits
    pub fn review_credits(&self) -> Option<&crate::models::AdditionalResource> {
        self.review_credits.as_ref()
    }

    /// Set screenshots_generated
    pub fn set_screenshots_generated(
        mut self,
        screenshots_generated: crate::models::AdditionalResource,
    ) -> Self {
        self.screenshots_generated = Some(screenshots_generated);
        self
    }

    /// Get screenshots_generated
    pub fn screenshots_generated(&self) -> Option<&crate::models::AdditionalResource> {
        self.screenshots_generated.as_ref()
    }

    /// Set databases_writes
    pub fn set_databases_writes(
        mut self,
        databases_writes: crate::models::AdditionalResource,
    ) -> Self {
        self.databases_writes = Some(databases_writes);
        self
    }

    /// Get databases_writes
    pub fn databases_writes(&self) -> Option<&crate::models::AdditionalResource> {
        self.databases_writes.as_ref()
    }

    /// Set databases_reads
    pub fn set_databases_reads(
        mut self,
        databases_reads: crate::models::AdditionalResource,
    ) -> Self {
        self.databases_reads = Some(databases_reads);
        self
    }

    /// Get databases_reads
    pub fn databases_reads(&self) -> Option<&crate::models::AdditionalResource> {
        self.databases_reads.as_ref()
    }

    /// Set embeddings_nomic_tokens
    pub fn set_embeddings_nomic_tokens(
        mut self,
        embeddings_nomic_tokens: crate::models::AdditionalResource,
    ) -> Self {
        self.embeddings_nomic_tokens = Some(embeddings_nomic_tokens);
        self
    }

    /// Get embeddings_nomic_tokens
    pub fn embeddings_nomic_tokens(&self) -> Option<&crate::models::AdditionalResource> {
        self.embeddings_nomic_tokens.as_ref()
    }

    /// Set embeddings_minilm_tokens
    pub fn set_embeddings_minilm_tokens(
        mut self,
        embeddings_minilm_tokens: crate::models::AdditionalResource,
    ) -> Self {
        self.embeddings_minilm_tokens = Some(embeddings_minilm_tokens);
        self
    }

    /// Get embeddings_minilm_tokens
    pub fn embeddings_minilm_tokens(&self) -> Option<&crate::models::AdditionalResource> {
        self.embeddings_minilm_tokens.as_ref()
    }

    /// Set dedicated_db_storage
    pub fn set_dedicated_db_storage(
        mut self,
        dedicated_db_storage: crate::models::AdditionalResource,
    ) -> Self {
        self.dedicated_db_storage = Some(dedicated_db_storage);
        self
    }

    /// Get dedicated_db_storage
    pub fn dedicated_db_storage(&self) -> Option<&crate::models::AdditionalResource> {
        self.dedicated_db_storage.as_ref()
    }

    /// Set dedicated_db_bandwidth
    pub fn set_dedicated_db_bandwidth(
        mut self,
        dedicated_db_bandwidth: crate::models::AdditionalResource,
    ) -> Self {
        self.dedicated_db_bandwidth = Some(dedicated_db_bandwidth);
        self
    }

    /// Get dedicated_db_bandwidth
    pub fn dedicated_db_bandwidth(&self) -> Option<&crate::models::AdditionalResource> {
        self.dedicated_db_bandwidth.as_ref()
    }

    /// Set dedicated_db_replica
    pub fn set_dedicated_db_replica(
        mut self,
        dedicated_db_replica: crate::models::AdditionalResource,
    ) -> Self {
        self.dedicated_db_replica = Some(dedicated_db_replica);
        self
    }

    /// Get dedicated_db_replica
    pub fn dedicated_db_replica(&self) -> Option<&crate::models::AdditionalResource> {
        self.dedicated_db_replica.as_ref()
    }

    /// Set dedicated_db_cross_region_replica
    pub fn set_dedicated_db_cross_region_replica(
        mut self,
        dedicated_db_cross_region_replica: crate::models::AdditionalResource,
    ) -> Self {
        self.dedicated_db_cross_region_replica = Some(dedicated_db_cross_region_replica);
        self
    }

    /// Get dedicated_db_cross_region_replica
    pub fn dedicated_db_cross_region_replica(&self) -> Option<&crate::models::AdditionalResource> {
        self.dedicated_db_cross_region_replica.as_ref()
    }

    /// Set dedicated_db_pitr
    pub fn set_dedicated_db_pitr(
        mut self,
        dedicated_db_pitr: crate::models::AdditionalResource,
    ) -> Self {
        self.dedicated_db_pitr = Some(dedicated_db_pitr);
        self
    }

    /// Get dedicated_db_pitr
    pub fn dedicated_db_pitr(&self) -> Option<&crate::models::AdditionalResource> {
        self.dedicated_db_pitr.as_ref()
    }

    /// Set dedicated_db_extensions
    pub fn set_dedicated_db_extensions(
        mut self,
        dedicated_db_extensions: crate::models::AdditionalResource,
    ) -> Self {
        self.dedicated_db_extensions = Some(dedicated_db_extensions);
        self
    }

    /// Get dedicated_db_extensions
    pub fn dedicated_db_extensions(&self) -> Option<&crate::models::AdditionalResource> {
        self.dedicated_db_extensions.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_billing_plan_creation() {
        let _model = <UsageBillingPlan as Default>::default();
    }

    #[test]
    fn test_usage_billing_plan_serialization() {
        let model = <UsageBillingPlan as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageBillingPlan, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
