use grn_domain::identity::Host;

pub fn device_code(host: &Host) -> String {
    format!("https://{}/login/device/code", host.as_str())
}

pub fn verification(host: &Host) -> String {
    format!("https://{}/login/device", host.as_str())
}

pub fn access_token(host: &Host) -> String {
    format!("https://{}/login/oauth/access_token", host.as_str())
}

pub fn user_profile(host: &Host) -> String {
    format!("https://api.{}/user", host.as_str())
}
