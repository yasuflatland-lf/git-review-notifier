use crate::credentials::{Credentials, DeviceLogin, LoginMethod, SecretToken};
use pr_nudger_domain::{
    identity::{Account, Host, Login},
    open_target::OpenTarget,
    settings::AccessScope,
    time::Timestamp,
};
use std::time::Duration;

pub(crate) fn credentials() -> Credentials {
    Credentials {
        access_token: SecretToken::new("access-secret".into()),
        refresh_token: Some(SecretToken::new("refresh-secret".into())),
        expires_at: None,
        scope: AccessScope::PrivateIncluded,
        method: LoginMethod::DeviceFlow,
    }
}

pub(crate) fn device_login() -> DeviceLogin {
    DeviceLogin {
        user_code: "ABCD-EFGH".into(),
        verification: OpenTarget::new(
            "https://github.com/login/device",
            &Host::new("github.com").unwrap(),
        )
        .unwrap(),
        expires_at: Timestamp::new(900_000),
        interval: Duration::from_secs(5),
        device_code: SecretToken::new("device-secret".into()),
    }
}

pub(crate) fn account() -> Account {
    Account::new(
        Host::new("github.com").unwrap(),
        Login::new("mika").unwrap(),
    )
}
