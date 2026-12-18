//! BillingPlan model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// billingPlan
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct BillingPlan {
    /// Plan ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Plan name
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Plan description
    #[serde(rename = "desc")]
    #[serde(default = "default_desc")]
    pub desc: String,
    /// Plan order
    #[serde(rename = "order")]
    #[serde(default = "default_order")]
    pub order: i64,
    /// Price
    #[serde(rename = "price")]
    #[serde(default = "default_price")]
    pub price: f64,
    /// Trial days
    #[serde(rename = "trial")]
    #[serde(default = "default_trial")]
    pub trial: i64,
    /// Bandwidth
    #[serde(rename = "bandwidth")]
    #[serde(default = "default_bandwidth")]
    pub bandwidth: i64,
    /// Storage
    #[serde(rename = "storage")]
    #[serde(default = "default_storage")]
    pub storage: i64,
    /// Image Transformations
    #[serde(rename = "imageTransformations")]
    #[serde(default = "default_image_transformations")]
    pub image_transformations: i64,
    /// Screenshots generated
    #[serde(rename = "screenshotsGenerated")]
    #[serde(default = "default_screenshots_generated")]
    pub screenshots_generated: i64,
    /// Code review credits included per month
    #[serde(rename = "reviewCredits")]
    #[serde(default = "default_review_credits")]
    pub review_credits: i64,
    /// Members
    #[serde(rename = "members")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<i64>,
    /// Webhooks
    #[serde(rename = "webhooks")]
    #[serde(default = "default_webhooks")]
    pub webhooks: i64,
    /// Maximum WAF rules per project
    #[serde(rename = "wafRules")]
    #[serde(default = "default_waf_rules")]
    pub waf_rules: i64,
    /// Maximum environments per project. 0 when the plan does not offer
    /// environments.
    #[serde(rename = "environments")]
    #[serde(default = "default_environments")]
    pub environments: i64,
    /// Projects
    #[serde(rename = "projects")]
    #[serde(default = "default_projects")]
    pub projects: i64,
    /// Platforms
    #[serde(rename = "platforms")]
    #[serde(default = "default_platforms")]
    pub platforms: i64,
    /// Users
    #[serde(rename = "users")]
    #[serde(default = "default_users")]
    pub users: i64,
    /// Teams
    #[serde(rename = "teams")]
    #[serde(default = "default_teams")]
    pub teams: i64,
    /// Databases
    #[serde(rename = "databases")]
    #[serde(default = "default_databases")]
    pub databases: i64,
    /// Database reads per month
    #[serde(rename = "databasesReads")]
    #[serde(default = "default_databases_reads")]
    pub databases_reads: i64,
    /// Database writes per month
    #[serde(rename = "databasesWrites")]
    #[serde(default = "default_databases_writes")]
    pub databases_writes: i64,
    /// Database batch size limit
    #[serde(rename = "databasesBatchSize")]
    #[serde(default = "default_databases_batch_size")]
    pub databases_batch_size: i64,
    /// Buckets
    #[serde(rename = "buckets")]
    #[serde(default = "default_buckets")]
    pub buckets: i64,
    /// File size
    #[serde(rename = "fileSize")]
    #[serde(default = "default_file_size")]
    pub file_size: i64,
    /// Functions
    #[serde(rename = "functions")]
    #[serde(default = "default_functions")]
    pub functions: i64,
    /// Sites
    #[serde(rename = "sites")]
    #[serde(default = "default_sites")]
    pub sites: i64,
    /// Function executions
    #[serde(rename = "executions")]
    #[serde(default = "default_executions")]
    pub executions: i64,
    /// Rolling max executions retained per function/site
    #[serde(rename = "executionsRetentionCount")]
    #[serde(default = "default_executions_retention_count")]
    pub executions_retention_count: i64,
    /// Days non-active deployments are kept when a function or site sets no
    /// retention.
    #[serde(rename = "deploymentRetention")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployment_retention: Option<i64>,
    /// Maximum deployment retention in days a function or site can set. 0 means
    /// unlimited.
    #[serde(rename = "deploymentRetentionMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployment_retention_max: Option<i64>,
    /// Non-active deployments kept per function or site. 0 means unlimited.
    #[serde(rename = "deploymentsRetentionCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployments_retention_count: Option<i64>,
    /// GB hours for functions
    #[serde(rename = "GBHours")]
    #[serde(default = "default_gb_hours")]
    pub gb_hours: i64,
    /// Realtime connections
    #[serde(rename = "realtime")]
    #[serde(default = "default_realtime")]
    pub realtime: i64,
    /// Realtime messages
    #[serde(rename = "realtimeMessages")]
    #[serde(default = "default_realtime_messages")]
    pub realtime_messages: i64,
    /// Messages per month
    #[serde(rename = "messages")]
    #[serde(default = "default_messages")]
    pub messages: i64,
    /// Topics for messaging
    #[serde(rename = "topics")]
    #[serde(default = "default_topics")]
    pub topics: i64,
    /// SMS authentications per month
    #[serde(rename = "authPhone")]
    #[serde(default = "default_auth_phone")]
    pub auth_phone: i64,
    /// Custom domains
    #[serde(rename = "domains")]
    #[serde(default = "default_domains")]
    pub domains: i64,
    /// Analytics properties per project. 0 means unlimited.
    #[serde(rename = "analyticsProperties")]
    #[serde(default = "default_analytics_properties")]
    pub analytics_properties: i64,
    /// Activity log days
    #[serde(rename = "activityLogs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_logs: Option<i64>,
    /// Usage history days
    #[serde(rename = "usageLogs")]
    #[serde(default = "default_usage_logs")]
    pub usage_logs: i64,
    /// Usage log time intervals allowed for this plan (e.g. 15m, 1h, 1d).
    #[serde(rename = "usageLogsIntervals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_logs_intervals: Option<Vec<String>>,
    /// Metrics this plan only records as a total. They cannot be broken down by
    /// dimension or filtered, because the stored events cover a fraction of the
    /// real traffic.
    #[serde(rename = "usageAggregateOnlyMetrics")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_aggregate_only_metrics: Option<Vec<String>>,
    /// Number of days of console inactivity before a project is paused. 0 means
    /// pausing is disabled.
    #[serde(rename = "projectInactivityDays")]
    #[serde(default = "default_project_inactivity_days")]
    pub project_inactivity_days: i64,
    /// Alert threshold percentage
    #[serde(rename = "alertLimit")]
    #[serde(default = "default_alert_limit")]
    pub alert_limit: i64,
    /// Maximum usage monitors per project. 0 means unlimited.
    #[serde(rename = "monitors")]
    #[serde(default = "default_monitors")]
    pub monitors: i64,
    /// Maximum synthetic checks (HTTP, DNS, TCP and SMTP monitors) per
    /// organization. 0 means unlimited; checks past the included ones are billed
    /// through the probes addon.
    #[serde(rename = "probes")]
    #[serde(default = "default_probes")]
    pub probes: i64,
    /// Does the plan allow synthetic checks (HTTP, DNS, TCP and SMTP monitors) or
    /// only usage and budget monitors.
    #[serde(rename = "monitorsAllowProbes")]
    #[serde(default = "default_monitors_allow_probes")]
    pub monitors_allow_probes: bool,
    /// Seconds between usage monitor evaluations.
    #[serde(rename = "alertInterval")]
    #[serde(default = "default_alert_interval")]
    pub alert_interval: i64,
    /// Shortest seconds between two checks of a synthetic check. 0 means the plan
    /// sets no minimum.
    #[serde(rename = "probeInterval")]
    #[serde(default = "default_probe_interval")]
    pub probe_interval: i64,
    /// Maximum escalations per organization. 0 means unlimited.
    #[serde(rename = "escalations")]
    #[serde(default = "default_escalations")]
    pub escalations: i64,
    /// Maximum steps per escalation. 0 means unlimited.
    #[serde(rename = "escalationSteps")]
    #[serde(default = "default_escalation_steps")]
    pub escalation_steps: i64,
    /// Most times an escalation's steps run again. Null when the plan does not cap
    /// repeats.
    #[serde(rename = "escalationRepeat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escalation_repeat: Option<i64>,
    /// Days resolved alerts are kept. 0 means they are kept indefinitely.
    #[serde(rename = "alertRetention")]
    #[serde(default = "default_alert_retention")]
    pub alert_retention: i64,
    /// Additional resources. Null when the plan does not support usage billing.
    #[serde(rename = "usage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<crate::models::UsageBillingPlan>,
    /// Addons
    #[serde(rename = "addons")]
    pub addons: crate::models::BillingPlanAddon,
    /// Budget cap enabled or disabled.
    #[serde(rename = "budgetCapEnabled")]
    #[serde(default = "default_budget_cap_enabled")]
    pub budget_cap_enabled: bool,
    /// Custom SMTP
    #[serde(rename = "customSmtp")]
    #[serde(default = "default_custom_smtp")]
    pub custom_smtp: bool,
    /// Appwrite branding in email
    #[serde(rename = "emailBranding")]
    #[serde(default = "default_email_branding")]
    pub email_branding: bool,
    /// Does plan require payment method
    #[serde(rename = "requiresPaymentMethod")]
    #[serde(default = "default_requires_payment_method")]
    pub requires_payment_method: bool,
    /// Does plan require billing address
    #[serde(rename = "requiresBillingAddress")]
    #[serde(default = "default_requires_billing_address")]
    pub requires_billing_address: bool,
    /// ISO country codes eligible for this regional plan. Empty means no
    /// restriction.
    #[serde(rename = "eligibleCountries")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eligible_countries: Option<Vec<String>>,
    /// Is the billing plan available
    #[serde(rename = "isAvailable")]
    #[serde(default = "default_is_available")]
    pub is_available: bool,
    /// Can user change the plan themselves
    #[serde(rename = "selfService")]
    #[serde(default = "default_self_service")]
    pub self_service: bool,
    /// Does plan enable premium support
    #[serde(rename = "premiumSupport")]
    #[serde(default = "default_premium_support")]
    pub premium_support: bool,
    /// Does plan support budget cap
    #[serde(rename = "budgeting")]
    #[serde(default = "default_budgeting")]
    pub budgeting: bool,
    /// Does plan support mock numbers
    #[serde(rename = "supportsMockNumbers")]
    #[serde(default = "default_supports_mock_numbers")]
    pub supports_mock_numbers: bool,
    /// Does plan support organization roles
    #[serde(rename = "supportsOrganizationRoles")]
    #[serde(default = "default_supports_organization_roles")]
    pub supports_organization_roles: bool,
    /// Does plan support credit
    #[serde(rename = "supportsCredits")]
    #[serde(default = "default_supports_credits")]
    pub supports_credits: bool,
    /// Does plan support dedicated databases.
    #[serde(rename = "supportsDedicatedDatabases")]
    #[serde(default = "default_supports_dedicated_databases")]
    pub supports_dedicated_databases: bool,
    /// Does plan support the AI service.
    #[serde(rename = "supportsAI")]
    #[serde(default = "default_supports_ai")]
    pub supports_ai: bool,
    /// Does plan support blocking disposable email addresses.
    #[serde(rename = "supportsDisposableEmailValidation")]
    #[serde(default = "default_supports_disposable_email_validation")]
    pub supports_disposable_email_validation: bool,
    /// Does plan support requiring canonical email addresses.
    #[serde(rename = "supportsCanonicalEmailValidation")]
    #[serde(default = "default_supports_canonical_email_validation")]
    pub supports_canonical_email_validation: bool,
    /// Does plan support blocking free email addresses.
    #[serde(rename = "supportsFreeEmailValidation")]
    #[serde(default = "default_supports_free_email_validation")]
    pub supports_free_email_validation: bool,
    /// Does plan support restricting sign-ups to corporate email addresses only.
    #[serde(rename = "supportsCorporateEmailValidation")]
    #[serde(default = "default_supports_corporate_email_validation")]
    pub supports_corporate_email_validation: bool,
    /// Does plan support project-specific member roles.
    #[serde(rename = "supportsProjectSpecificRoles")]
    #[serde(default = "default_supports_project_specific_roles")]
    pub supports_project_specific_roles: bool,
    /// Does plan support backup policies.
    #[serde(rename = "backupsEnabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backups_enabled: Option<bool>,
    /// Whether usage addons are calculated per project.
    #[serde(rename = "usagePerProject")]
    #[serde(default = "default_usage_per_project")]
    pub usage_per_project: bool,
    /// Supported addons for this plan
    #[serde(rename = "supportedAddons")]
    pub supported_addons: crate::models::BillingPlanSupportedAddons,
    /// How many policies does plan support
    #[serde(rename = "backupPolicies")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_policies: Option<i64>,
    /// Maximum function and site deployment size in MB
    #[serde(rename = "deploymentSize")]
    #[serde(default = "default_deployment_size")]
    pub deployment_size: i64,
    /// Maximum function and site deployment size in MB
    #[serde(rename = "buildSize")]
    #[serde(default = "default_build_size")]
    pub build_size: i64,
    /// Shortest function schedule interval allowed, in minutes. 0 allows every
    /// interval.
    #[serde(rename = "functionsIntervalMinimum")]
    #[serde(default = "default_functions_interval_minimum")]
    pub functions_interval_minimum: i64,
    /// Does the plan allow cron function schedules or only intervals.
    #[serde(rename = "functionsAllowCron")]
    #[serde(default = "default_functions_allow_cron")]
    pub functions_allow_cron: bool,
    /// Does the plan support encrypted string attributes or not.
    #[serde(rename = "databasesAllowEncrypt")]
    #[serde(default = "default_databases_allow_encrypt")]
    pub databases_allow_encrypt: bool,
    /// Plan specific limits
    #[serde(rename = "limits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<crate::models::BillingPlanLimits>,
    /// Group of this billing plan for variants
    #[serde(rename = "group")]
    pub group: crate::enums::BillingPlanGroup,
    /// Details of the program this plan is a part of.
    #[serde(rename = "program")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<crate::models::Program>,
    /// Included monthly dedicated-database compute credit in USD. Resets each
    /// billing cycle with no roll-over.
    #[serde(rename = "databaseComputeCredit")]
    #[serde(default = "default_database_compute_credit")]
    pub database_compute_credit: f64,
    /// Dedicated database limits available to this plan.
    #[serde(rename = "dedicatedDatabases")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_databases: Option<crate::models::BillingPlanDedicatedDatabaseLimits>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_desc() -> String {
    "".to_string()
}

fn default_order() -> i64 {
    0
}

fn default_price() -> f64 {
    0.0
}

fn default_trial() -> i64 {
    0
}

fn default_bandwidth() -> i64 {
    0
}

fn default_storage() -> i64 {
    0
}

fn default_image_transformations() -> i64 {
    0
}

fn default_screenshots_generated() -> i64 {
    0
}

fn default_review_credits() -> i64 {
    0
}

fn default_webhooks() -> i64 {
    0
}

fn default_waf_rules() -> i64 {
    0
}

fn default_environments() -> i64 {
    0
}

fn default_projects() -> i64 {
    0
}

fn default_platforms() -> i64 {
    0
}

fn default_users() -> i64 {
    0
}

fn default_teams() -> i64 {
    0
}

fn default_databases() -> i64 {
    0
}

fn default_databases_reads() -> i64 {
    0
}

fn default_databases_writes() -> i64 {
    0
}

fn default_databases_batch_size() -> i64 {
    0
}

fn default_buckets() -> i64 {
    0
}

fn default_file_size() -> i64 {
    0
}

fn default_functions() -> i64 {
    0
}

fn default_sites() -> i64 {
    0
}

fn default_executions() -> i64 {
    0
}

fn default_executions_retention_count() -> i64 {
    1000
}

fn default_gb_hours() -> i64 {
    0
}

fn default_realtime() -> i64 {
    0
}

fn default_realtime_messages() -> i64 {
    0
}

fn default_messages() -> i64 {
    0
}

fn default_topics() -> i64 {
    0
}

fn default_auth_phone() -> i64 {
    0
}

fn default_domains() -> i64 {
    0
}

fn default_analytics_properties() -> i64 {
    0
}

fn default_usage_logs() -> i64 {
    0
}

fn default_project_inactivity_days() -> i64 {
    0
}

fn default_alert_limit() -> i64 {
    80
}

fn default_monitors() -> i64 {
    0
}

fn default_probes() -> i64 {
    0
}

fn default_monitors_allow_probes() -> bool {
    true
}

fn default_alert_interval() -> i64 {
    0
}

fn default_probe_interval() -> i64 {
    0
}

fn default_escalations() -> i64 {
    0
}

fn default_escalation_steps() -> i64 {
    0
}

fn default_alert_retention() -> i64 {
    0
}

fn default_budget_cap_enabled() -> bool {
    false
}

fn default_custom_smtp() -> bool {
    false
}

fn default_email_branding() -> bool {
    false
}

fn default_requires_payment_method() -> bool {
    true
}

fn default_requires_billing_address() -> bool {
    false
}

fn default_is_available() -> bool {
    true
}

fn default_self_service() -> bool {
    true
}

fn default_premium_support() -> bool {
    true
}

fn default_budgeting() -> bool {
    true
}

fn default_supports_mock_numbers() -> bool {
    true
}

fn default_supports_organization_roles() -> bool {
    true
}

fn default_supports_credits() -> bool {
    false
}

fn default_supports_dedicated_databases() -> bool {
    false
}

fn default_supports_ai() -> bool {
    false
}

fn default_supports_disposable_email_validation() -> bool {
    false
}

fn default_supports_canonical_email_validation() -> bool {
    false
}

fn default_supports_free_email_validation() -> bool {
    false
}

fn default_supports_corporate_email_validation() -> bool {
    false
}

fn default_supports_project_specific_roles() -> bool {
    false
}

fn default_usage_per_project() -> bool {
    true
}

fn default_deployment_size() -> i64 {
    0
}

fn default_build_size() -> i64 {
    0
}

fn default_functions_interval_minimum() -> i64 {
    0
}

fn default_functions_allow_cron() -> bool {
    true
}

fn default_databases_allow_encrypt() -> bool {
    false
}

fn default_database_compute_credit() -> f64 {
    0.0
}

impl BillingPlan {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get desc
    pub fn desc(&self) -> &String {
        &self.desc
    }

    /// Get order
    pub fn order(&self) -> &i64 {
        &self.order
    }

    /// Get price
    pub fn price(&self) -> &f64 {
        &self.price
    }

    /// Get trial
    pub fn trial(&self) -> &i64 {
        &self.trial
    }

    /// Get bandwidth
    pub fn bandwidth(&self) -> &i64 {
        &self.bandwidth
    }

    /// Get storage
    pub fn storage(&self) -> &i64 {
        &self.storage
    }

    /// Get image_transformations
    pub fn image_transformations(&self) -> &i64 {
        &self.image_transformations
    }

    /// Get screenshots_generated
    pub fn screenshots_generated(&self) -> &i64 {
        &self.screenshots_generated
    }

    /// Get review_credits
    pub fn review_credits(&self) -> &i64 {
        &self.review_credits
    }

    /// Set members
    pub fn set_members(mut self, members: i64) -> Self {
        self.members = Some(members);
        self
    }

    /// Get members
    pub fn members(&self) -> Option<&i64> {
        self.members.as_ref()
    }

    /// Get webhooks
    pub fn webhooks(&self) -> &i64 {
        &self.webhooks
    }

    /// Get waf_rules
    pub fn waf_rules(&self) -> &i64 {
        &self.waf_rules
    }

    /// Get environments
    pub fn environments(&self) -> &i64 {
        &self.environments
    }

    /// Get projects
    pub fn projects(&self) -> &i64 {
        &self.projects
    }

    /// Get platforms
    pub fn platforms(&self) -> &i64 {
        &self.platforms
    }

    /// Get users
    pub fn users(&self) -> &i64 {
        &self.users
    }

    /// Get teams
    pub fn teams(&self) -> &i64 {
        &self.teams
    }

    /// Get databases
    pub fn databases(&self) -> &i64 {
        &self.databases
    }

    /// Get databases_reads
    pub fn databases_reads(&self) -> &i64 {
        &self.databases_reads
    }

    /// Get databases_writes
    pub fn databases_writes(&self) -> &i64 {
        &self.databases_writes
    }

    /// Get databases_batch_size
    pub fn databases_batch_size(&self) -> &i64 {
        &self.databases_batch_size
    }

    /// Get buckets
    pub fn buckets(&self) -> &i64 {
        &self.buckets
    }

    /// Get file_size
    pub fn file_size(&self) -> &i64 {
        &self.file_size
    }

    /// Get functions
    pub fn functions(&self) -> &i64 {
        &self.functions
    }

    /// Get sites
    pub fn sites(&self) -> &i64 {
        &self.sites
    }

    /// Get executions
    pub fn executions(&self) -> &i64 {
        &self.executions
    }

    /// Get executions_retention_count
    pub fn executions_retention_count(&self) -> &i64 {
        &self.executions_retention_count
    }

    /// Set deployment_retention
    pub fn set_deployment_retention(mut self, deployment_retention: i64) -> Self {
        self.deployment_retention = Some(deployment_retention);
        self
    }

    /// Get deployment_retention
    pub fn deployment_retention(&self) -> Option<&i64> {
        self.deployment_retention.as_ref()
    }

    /// Set deployment_retention_max
    pub fn set_deployment_retention_max(mut self, deployment_retention_max: i64) -> Self {
        self.deployment_retention_max = Some(deployment_retention_max);
        self
    }

    /// Get deployment_retention_max
    pub fn deployment_retention_max(&self) -> Option<&i64> {
        self.deployment_retention_max.as_ref()
    }

    /// Set deployments_retention_count
    pub fn set_deployments_retention_count(mut self, deployments_retention_count: i64) -> Self {
        self.deployments_retention_count = Some(deployments_retention_count);
        self
    }

    /// Get deployments_retention_count
    pub fn deployments_retention_count(&self) -> Option<&i64> {
        self.deployments_retention_count.as_ref()
    }

    /// Get gb_hours
    pub fn gb_hours(&self) -> &i64 {
        &self.gb_hours
    }

    /// Get realtime
    pub fn realtime(&self) -> &i64 {
        &self.realtime
    }

    /// Get realtime_messages
    pub fn realtime_messages(&self) -> &i64 {
        &self.realtime_messages
    }

    /// Get messages
    pub fn messages(&self) -> &i64 {
        &self.messages
    }

    /// Get topics
    pub fn topics(&self) -> &i64 {
        &self.topics
    }

    /// Get auth_phone
    pub fn auth_phone(&self) -> &i64 {
        &self.auth_phone
    }

    /// Get domains
    pub fn domains(&self) -> &i64 {
        &self.domains
    }

    /// Get analytics_properties
    pub fn analytics_properties(&self) -> &i64 {
        &self.analytics_properties
    }

    /// Set activity_logs
    pub fn set_activity_logs(mut self, activity_logs: i64) -> Self {
        self.activity_logs = Some(activity_logs);
        self
    }

    /// Get activity_logs
    pub fn activity_logs(&self) -> Option<&i64> {
        self.activity_logs.as_ref()
    }

    /// Get usage_logs
    pub fn usage_logs(&self) -> &i64 {
        &self.usage_logs
    }

    /// Set usage_logs_intervals
    pub fn set_usage_logs_intervals(mut self, usage_logs_intervals: Vec<String>) -> Self {
        self.usage_logs_intervals = Some(usage_logs_intervals);
        self
    }

    /// Get usage_logs_intervals
    pub fn usage_logs_intervals(&self) -> Option<&Vec<String>> {
        self.usage_logs_intervals.as_ref()
    }

    /// Set usage_aggregate_only_metrics
    pub fn set_usage_aggregate_only_metrics(
        mut self,
        usage_aggregate_only_metrics: Vec<String>,
    ) -> Self {
        self.usage_aggregate_only_metrics = Some(usage_aggregate_only_metrics);
        self
    }

    /// Get usage_aggregate_only_metrics
    pub fn usage_aggregate_only_metrics(&self) -> Option<&Vec<String>> {
        self.usage_aggregate_only_metrics.as_ref()
    }

    /// Get project_inactivity_days
    pub fn project_inactivity_days(&self) -> &i64 {
        &self.project_inactivity_days
    }

    /// Get alert_limit
    pub fn alert_limit(&self) -> &i64 {
        &self.alert_limit
    }

    /// Get monitors
    pub fn monitors(&self) -> &i64 {
        &self.monitors
    }

    /// Get probes
    pub fn probes(&self) -> &i64 {
        &self.probes
    }

    /// Get monitors_allow_probes
    pub fn monitors_allow_probes(&self) -> &bool {
        &self.monitors_allow_probes
    }

    /// Get alert_interval
    pub fn alert_interval(&self) -> &i64 {
        &self.alert_interval
    }

    /// Get probe_interval
    pub fn probe_interval(&self) -> &i64 {
        &self.probe_interval
    }

    /// Get escalations
    pub fn escalations(&self) -> &i64 {
        &self.escalations
    }

    /// Get escalation_steps
    pub fn escalation_steps(&self) -> &i64 {
        &self.escalation_steps
    }

    /// Set escalation_repeat
    pub fn set_escalation_repeat(mut self, escalation_repeat: i64) -> Self {
        self.escalation_repeat = Some(escalation_repeat);
        self
    }

    /// Get escalation_repeat
    pub fn escalation_repeat(&self) -> Option<&i64> {
        self.escalation_repeat.as_ref()
    }

    /// Get alert_retention
    pub fn alert_retention(&self) -> &i64 {
        &self.alert_retention
    }

    /// Set usage
    pub fn set_usage(mut self, usage: crate::models::UsageBillingPlan) -> Self {
        self.usage = Some(usage);
        self
    }

    /// Get usage
    pub fn usage(&self) -> Option<&crate::models::UsageBillingPlan> {
        self.usage.as_ref()
    }

    /// Get addons
    pub fn addons(&self) -> &crate::models::BillingPlanAddon {
        &self.addons
    }

    /// Get budget_cap_enabled
    pub fn budget_cap_enabled(&self) -> &bool {
        &self.budget_cap_enabled
    }

    /// Get custom_smtp
    pub fn custom_smtp(&self) -> &bool {
        &self.custom_smtp
    }

    /// Get email_branding
    pub fn email_branding(&self) -> &bool {
        &self.email_branding
    }

    /// Get requires_payment_method
    pub fn requires_payment_method(&self) -> &bool {
        &self.requires_payment_method
    }

    /// Get requires_billing_address
    pub fn requires_billing_address(&self) -> &bool {
        &self.requires_billing_address
    }

    /// Set eligible_countries
    pub fn set_eligible_countries(mut self, eligible_countries: Vec<String>) -> Self {
        self.eligible_countries = Some(eligible_countries);
        self
    }

    /// Get eligible_countries
    pub fn eligible_countries(&self) -> Option<&Vec<String>> {
        self.eligible_countries.as_ref()
    }

    /// Get is_available
    pub fn is_available(&self) -> &bool {
        &self.is_available
    }

    /// Get self_service
    pub fn self_service(&self) -> &bool {
        &self.self_service
    }

    /// Get premium_support
    pub fn premium_support(&self) -> &bool {
        &self.premium_support
    }

    /// Get budgeting
    pub fn budgeting(&self) -> &bool {
        &self.budgeting
    }

    /// Get supports_mock_numbers
    pub fn supports_mock_numbers(&self) -> &bool {
        &self.supports_mock_numbers
    }

    /// Get supports_organization_roles
    pub fn supports_organization_roles(&self) -> &bool {
        &self.supports_organization_roles
    }

    /// Get supports_credits
    pub fn supports_credits(&self) -> &bool {
        &self.supports_credits
    }

    /// Get supports_dedicated_databases
    pub fn supports_dedicated_databases(&self) -> &bool {
        &self.supports_dedicated_databases
    }

    /// Get supports_ai
    pub fn supports_ai(&self) -> &bool {
        &self.supports_ai
    }

    /// Get supports_disposable_email_validation
    pub fn supports_disposable_email_validation(&self) -> &bool {
        &self.supports_disposable_email_validation
    }

    /// Get supports_canonical_email_validation
    pub fn supports_canonical_email_validation(&self) -> &bool {
        &self.supports_canonical_email_validation
    }

    /// Get supports_free_email_validation
    pub fn supports_free_email_validation(&self) -> &bool {
        &self.supports_free_email_validation
    }

    /// Get supports_corporate_email_validation
    pub fn supports_corporate_email_validation(&self) -> &bool {
        &self.supports_corporate_email_validation
    }

    /// Get supports_project_specific_roles
    pub fn supports_project_specific_roles(&self) -> &bool {
        &self.supports_project_specific_roles
    }

    /// Set backups_enabled
    pub fn set_backups_enabled(mut self, backups_enabled: bool) -> Self {
        self.backups_enabled = Some(backups_enabled);
        self
    }

    /// Get backups_enabled
    pub fn backups_enabled(&self) -> Option<&bool> {
        self.backups_enabled.as_ref()
    }

    /// Get usage_per_project
    pub fn usage_per_project(&self) -> &bool {
        &self.usage_per_project
    }

    /// Get supported_addons
    pub fn supported_addons(&self) -> &crate::models::BillingPlanSupportedAddons {
        &self.supported_addons
    }

    /// Set backup_policies
    pub fn set_backup_policies(mut self, backup_policies: i64) -> Self {
        self.backup_policies = Some(backup_policies);
        self
    }

    /// Get backup_policies
    pub fn backup_policies(&self) -> Option<&i64> {
        self.backup_policies.as_ref()
    }

    /// Get deployment_size
    pub fn deployment_size(&self) -> &i64 {
        &self.deployment_size
    }

    /// Get build_size
    pub fn build_size(&self) -> &i64 {
        &self.build_size
    }

    /// Get functions_interval_minimum
    pub fn functions_interval_minimum(&self) -> &i64 {
        &self.functions_interval_minimum
    }

    /// Get functions_allow_cron
    pub fn functions_allow_cron(&self) -> &bool {
        &self.functions_allow_cron
    }

    /// Get databases_allow_encrypt
    pub fn databases_allow_encrypt(&self) -> &bool {
        &self.databases_allow_encrypt
    }

    /// Set limits
    pub fn set_limits(mut self, limits: crate::models::BillingPlanLimits) -> Self {
        self.limits = Some(limits);
        self
    }

    /// Get limits
    pub fn limits(&self) -> Option<&crate::models::BillingPlanLimits> {
        self.limits.as_ref()
    }

    /// Get group
    pub fn group(&self) -> &crate::enums::BillingPlanGroup {
        &self.group
    }

    /// Set program
    pub fn set_program(mut self, program: crate::models::Program) -> Self {
        self.program = Some(program);
        self
    }

    /// Get program
    pub fn program(&self) -> Option<&crate::models::Program> {
        self.program.as_ref()
    }

    /// Get database_compute_credit
    pub fn database_compute_credit(&self) -> &f64 {
        &self.database_compute_credit
    }

    /// Set dedicated_databases
    pub fn set_dedicated_databases(
        mut self,
        dedicated_databases: crate::models::BillingPlanDedicatedDatabaseLimits,
    ) -> Self {
        self.dedicated_databases = Some(dedicated_databases);
        self
    }

    /// Get dedicated_databases
    pub fn dedicated_databases(
        &self,
    ) -> Option<&crate::models::BillingPlanDedicatedDatabaseLimits> {
        self.dedicated_databases.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_billing_plan_creation() {
        let _model = <BillingPlan as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.desc();
        let _ = _model.order();
        let _ = _model.price();
        let _ = _model.trial();
        let _ = _model.bandwidth();
        let _ = _model.storage();
        let _ = _model.image_transformations();
        let _ = _model.screenshots_generated();
        let _ = _model.review_credits();
        let _ = _model.webhooks();
        let _ = _model.waf_rules();
        let _ = _model.environments();
        let _ = _model.projects();
        let _ = _model.platforms();
        let _ = _model.users();
        let _ = _model.teams();
        let _ = _model.databases();
        let _ = _model.databases_reads();
        let _ = _model.databases_writes();
        let _ = _model.databases_batch_size();
        let _ = _model.buckets();
        let _ = _model.file_size();
        let _ = _model.functions();
        let _ = _model.sites();
        let _ = _model.executions();
        let _ = _model.executions_retention_count();
        let _ = _model.gb_hours();
        let _ = _model.realtime();
        let _ = _model.realtime_messages();
        let _ = _model.messages();
        let _ = _model.topics();
        let _ = _model.auth_phone();
        let _ = _model.domains();
        let _ = _model.analytics_properties();
        let _ = _model.usage_logs();
        let _ = _model.project_inactivity_days();
        let _ = _model.alert_limit();
        let _ = _model.monitors();
        let _ = _model.probes();
        let _ = _model.monitors_allow_probes();
        let _ = _model.alert_interval();
        let _ = _model.probe_interval();
        let _ = _model.escalations();
        let _ = _model.escalation_steps();
        let _ = _model.alert_retention();
        let _ = _model.addons();
        let _ = _model.budget_cap_enabled();
        let _ = _model.custom_smtp();
        let _ = _model.email_branding();
        let _ = _model.requires_payment_method();
        let _ = _model.requires_billing_address();
        let _ = _model.is_available();
        let _ = _model.self_service();
        let _ = _model.premium_support();
        let _ = _model.budgeting();
        let _ = _model.supports_mock_numbers();
        let _ = _model.supports_organization_roles();
        let _ = _model.supports_credits();
        let _ = _model.supports_dedicated_databases();
        let _ = _model.supports_ai();
        let _ = _model.supports_disposable_email_validation();
        let _ = _model.supports_canonical_email_validation();
        let _ = _model.supports_free_email_validation();
        let _ = _model.supports_corporate_email_validation();
        let _ = _model.supports_project_specific_roles();
        let _ = _model.usage_per_project();
        let _ = _model.supported_addons();
        let _ = _model.deployment_size();
        let _ = _model.build_size();
        let _ = _model.functions_interval_minimum();
        let _ = _model.functions_allow_cron();
        let _ = _model.databases_allow_encrypt();
        let _ = _model.group();
        let _ = _model.database_compute_credit();
    }

    #[test]
    fn test_billing_plan_serialization() {
        let model = <BillingPlan as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<BillingPlan, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
