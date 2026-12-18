use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AlertMetric {
    #[serde(rename = "network.requests")]
    #[default]
    NetworkRequests,
    #[serde(rename = "network.inbound")]
    NetworkInbound,
    #[serde(rename = "network.outbound")]
    NetworkOutbound,
    #[serde(rename = "network.bandwidth")]
    NetworkBandwidth,
    #[serde(rename = "executions")]
    Executions,
    #[serde(rename = "executions.mbSeconds")]
    ExecutionsMbSeconds,
    #[serde(rename = "functions.executions")]
    FunctionsExecutions,
    #[serde(rename = "sites.executions")]
    SitesExecutions,
    #[serde(rename = "compute.mbSeconds")]
    ComputeMbSeconds,
    #[serde(rename = "functions.mbSeconds")]
    FunctionsMbSeconds,
    #[serde(rename = "sites.mbSeconds")]
    SitesMbSeconds,
    #[serde(rename = "realtime.connections")]
    RealtimeConnections,
    #[serde(rename = "realtime.messages.sent")]
    RealtimeMessagesSent,
    #[serde(rename = "realtime.bandwidth")]
    RealtimeBandwidth,
    #[serde(rename = "webhooks.events.sent")]
    WebhooksEventsSent,
    #[serde(rename = "webhooks.events.failed")]
    WebhooksEventsFailed,
    #[serde(rename = "webhooks")]
    Webhooks,
    #[serde(rename = "users.mau")]
    UsersMau,
    #[serde(rename = "auth.method.phone")]
    AuthMethodPhone,
    #[serde(rename = "users")]
    Users,
    #[serde(rename = "databases.operations.reads")]
    DatabasesOperationsReads,
    #[serde(rename = "databases.operations.writes")]
    DatabasesOperationsWrites,
    #[serde(rename = "collections")]
    Collections,
    #[serde(rename = "documents")]
    Documents,
    #[serde(rename = "databases.storage")]
    DatabasesStorage,
    #[serde(rename = "storage")]
    Storage,
    #[serde(rename = "files.storage")]
    FilesStorage,
    #[serde(rename = "messages.sent")]
    MessagesSent,
    #[serde(rename = "messages.sms.sent")]
    MessagesSmsSent,
    #[serde(rename = "messages.failed")]
    MessagesFailed,
    #[serde(rename = "topics")]
    Topics,
    #[serde(rename = "avatars.screenshotsGenerated")]
    AvatarsScreenshotsGenerated,
    #[serde(rename = "renditions.success")]
    RenditionsSuccess,
    #[serde(rename = "renditions.failed")]
    RenditionsFailed,
    #[serde(rename = "videos.mbSeconds")]
    VideosMbSeconds,
    #[serde(rename = "videos")]
    Videos,
    #[serde(rename = "videos.storage")]
    VideosStorage,
    #[serde(rename = "dedicatedDatabases.cpu")]
    DedicatedDatabasesCpu,
    #[serde(rename = "dedicatedDatabases.memory")]
    DedicatedDatabasesMemory,
    #[serde(rename = "dedicatedDatabases.storage")]
    DedicatedDatabasesStorage,
    #[serde(rename = "dedicatedDatabases.connections")]
    DedicatedDatabasesConnections,
    #[serde(rename = "dedicatedDatabases.qps")]
    DedicatedDatabasesQps,
    #[serde(rename = "dedicatedDatabases.iopsRead")]
    DedicatedDatabasesIopsRead,
    #[serde(rename = "dedicatedDatabases.iopsWrite")]
    DedicatedDatabasesIopsWrite,
    #[serde(rename = "files.imagesTransformed")]
    FilesImagesTransformed,
    #[serde(rename = "analytics.events")]
    AnalyticsEvents,
    #[serde(rename = "analytics.pageviews")]
    AnalyticsPageviews,
    #[serde(rename = "sandboxes.mbSeconds")]
    SandboxesMbSeconds,
    #[serde(rename = "sandboxes.created")]
    SandboxesCreated,
    #[serde(rename = "sandboxes")]
    Sandboxes,
    #[serde(rename = "sandboxes.storage")]
    SandboxesStorage,
    #[serde(rename = "billing.budgetUsed")]
    BillingBudgetUsed,
}

impl AlertMetric {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            AlertMetric::NetworkRequests => "network.requests",
            AlertMetric::NetworkInbound => "network.inbound",
            AlertMetric::NetworkOutbound => "network.outbound",
            AlertMetric::NetworkBandwidth => "network.bandwidth",
            AlertMetric::Executions => "executions",
            AlertMetric::ExecutionsMbSeconds => "executions.mbSeconds",
            AlertMetric::FunctionsExecutions => "functions.executions",
            AlertMetric::SitesExecutions => "sites.executions",
            AlertMetric::ComputeMbSeconds => "compute.mbSeconds",
            AlertMetric::FunctionsMbSeconds => "functions.mbSeconds",
            AlertMetric::SitesMbSeconds => "sites.mbSeconds",
            AlertMetric::RealtimeConnections => "realtime.connections",
            AlertMetric::RealtimeMessagesSent => "realtime.messages.sent",
            AlertMetric::RealtimeBandwidth => "realtime.bandwidth",
            AlertMetric::WebhooksEventsSent => "webhooks.events.sent",
            AlertMetric::WebhooksEventsFailed => "webhooks.events.failed",
            AlertMetric::Webhooks => "webhooks",
            AlertMetric::UsersMau => "users.mau",
            AlertMetric::AuthMethodPhone => "auth.method.phone",
            AlertMetric::Users => "users",
            AlertMetric::DatabasesOperationsReads => "databases.operations.reads",
            AlertMetric::DatabasesOperationsWrites => "databases.operations.writes",
            AlertMetric::Collections => "collections",
            AlertMetric::Documents => "documents",
            AlertMetric::DatabasesStorage => "databases.storage",
            AlertMetric::Storage => "storage",
            AlertMetric::FilesStorage => "files.storage",
            AlertMetric::MessagesSent => "messages.sent",
            AlertMetric::MessagesSmsSent => "messages.sms.sent",
            AlertMetric::MessagesFailed => "messages.failed",
            AlertMetric::Topics => "topics",
            AlertMetric::AvatarsScreenshotsGenerated => "avatars.screenshotsGenerated",
            AlertMetric::RenditionsSuccess => "renditions.success",
            AlertMetric::RenditionsFailed => "renditions.failed",
            AlertMetric::VideosMbSeconds => "videos.mbSeconds",
            AlertMetric::Videos => "videos",
            AlertMetric::VideosStorage => "videos.storage",
            AlertMetric::DedicatedDatabasesCpu => "dedicatedDatabases.cpu",
            AlertMetric::DedicatedDatabasesMemory => "dedicatedDatabases.memory",
            AlertMetric::DedicatedDatabasesStorage => "dedicatedDatabases.storage",
            AlertMetric::DedicatedDatabasesConnections => "dedicatedDatabases.connections",
            AlertMetric::DedicatedDatabasesQps => "dedicatedDatabases.qps",
            AlertMetric::DedicatedDatabasesIopsRead => "dedicatedDatabases.iopsRead",
            AlertMetric::DedicatedDatabasesIopsWrite => "dedicatedDatabases.iopsWrite",
            AlertMetric::FilesImagesTransformed => "files.imagesTransformed",
            AlertMetric::AnalyticsEvents => "analytics.events",
            AlertMetric::AnalyticsPageviews => "analytics.pageviews",
            AlertMetric::SandboxesMbSeconds => "sandboxes.mbSeconds",
            AlertMetric::SandboxesCreated => "sandboxes.created",
            AlertMetric::Sandboxes => "sandboxes",
            AlertMetric::SandboxesStorage => "sandboxes.storage",
            AlertMetric::BillingBudgetUsed => "billing.budgetUsed",
        }
    }
}

impl std::fmt::Display for AlertMetric {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
