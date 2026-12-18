use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ProjectPolicyId {
    #[serde(rename = "password-dictionary")]
    #[default]
    PasswordDictionary,
    #[serde(rename = "password-history")]
    PasswordHistory,
    #[serde(rename = "password-strength")]
    PasswordStrength,
    #[serde(rename = "password-personal-data")]
    PasswordPersonalData,
    #[serde(rename = "password-pwned")]
    PasswordPwned,
    #[serde(rename = "password-rotation")]
    PasswordRotation,
    #[serde(rename = "session-alert")]
    SessionAlert,
    #[serde(rename = "session-duration")]
    SessionDuration,
    #[serde(rename = "session-invalidation")]
    SessionInvalidation,
    #[serde(rename = "session-limit")]
    SessionLimit,
    #[serde(rename = "user-limit")]
    UserLimit,
    #[serde(rename = "membership-privacy")]
    MembershipPrivacy,
    #[serde(rename = "mfa-factors")]
    MfaFactors,
    #[serde(rename = "deny-aliased-email")]
    DenyAliasedEmail,
    #[serde(rename = "deny-disposable-email")]
    DenyDisposableEmail,
    #[serde(rename = "deny-free-email")]
    DenyFreeEmail,
    #[serde(rename = "deny-corporate-email")]
    DenyCorporateEmail,
    #[serde(rename = "deny-realtime-guests")]
    DenyRealtimeGuests,
    #[serde(rename = "passkey")]
    Passkey,
    #[serde(rename = "account-devices")]
    AccountDevices,
    #[serde(rename = "ai-data")]
    AiData,
}

impl ProjectPolicyId {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            ProjectPolicyId::PasswordDictionary => "password-dictionary",
            ProjectPolicyId::PasswordHistory => "password-history",
            ProjectPolicyId::PasswordStrength => "password-strength",
            ProjectPolicyId::PasswordPersonalData => "password-personal-data",
            ProjectPolicyId::PasswordPwned => "password-pwned",
            ProjectPolicyId::PasswordRotation => "password-rotation",
            ProjectPolicyId::SessionAlert => "session-alert",
            ProjectPolicyId::SessionDuration => "session-duration",
            ProjectPolicyId::SessionInvalidation => "session-invalidation",
            ProjectPolicyId::SessionLimit => "session-limit",
            ProjectPolicyId::UserLimit => "user-limit",
            ProjectPolicyId::MembershipPrivacy => "membership-privacy",
            ProjectPolicyId::MfaFactors => "mfa-factors",
            ProjectPolicyId::DenyAliasedEmail => "deny-aliased-email",
            ProjectPolicyId::DenyDisposableEmail => "deny-disposable-email",
            ProjectPolicyId::DenyFreeEmail => "deny-free-email",
            ProjectPolicyId::DenyCorporateEmail => "deny-corporate-email",
            ProjectPolicyId::DenyRealtimeGuests => "deny-realtime-guests",
            ProjectPolicyId::Passkey => "passkey",
            ProjectPolicyId::AccountDevices => "account-devices",
            ProjectPolicyId::AiData => "ai-data",
        }
    }
}

impl std::fmt::Display for ProjectPolicyId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
