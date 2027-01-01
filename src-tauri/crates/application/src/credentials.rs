use pr_nudger_domain::{
    identity::Login, open_target::OpenTarget, settings::AccessScope, time::Timestamp,
};
use std::{fmt, time::Duration};

/// What GitHub calls an access scope, and where the viewer creates a token that has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeDetails {
    pub name: String,
    pub token_page: OpenTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionChoice {
    pub scope: AccessScope,
    pub details: ScopeDetails,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SecretToken(String);

impl SecretToken {
    pub fn new(token: String) -> Self {
        Self(token)
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretToken([redacted])")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credentials {
    pub access_token: SecretToken,
    pub refresh_token: Option<SecretToken>,
    pub expires_at: Option<Timestamp>,
    pub scope: AccessScope,
    pub method: LoginMethod,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginMethod {
    DeviceFlow,
    PastedToken,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceLogin {
    pub user_code: String,
    pub verification: OpenTarget,
    pub expires_at: Timestamp,
    pub interval: Duration,
    /// The secret used to poll for approval. `SecretToken` redacts it in debug output.
    pub device_code: SecretToken,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginPoll {
    Pending,
    SlowDown,
    Granted(Credentials),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenOwner {
    pub login: Login,
    pub avatar_url: String,
    pub scope: TokenScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenScope {
    Granted(AccessScope),
    /// The required scope that the token lacks.
    Missing(AccessScope),
}

#[cfg(test)]
mod tests {
    use crate::testing::fixtures::{credentials, device_login};

    #[test]
    fn debug_redacts_access_refresh_and_device_tokens() {
        let credentials = credentials();
        let login = device_login();
        assert_eq!(credentials.access_token.expose(), "access-secret");
        let debug = format!("{:?} {credentials:?} {login:?}", credentials.access_token);
        for secret in ["access-secret", "refresh-secret", "device-secret"] {
            assert!(!debug.contains(secret));
        }
    }
}
