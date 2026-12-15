//! Static build info for Ecamm Live Windows.

pub const BUILD_VERSION: &str  = "v4.7.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "bff708c1d053";
pub const BUILD_TIMESTAMP: u64 = 1710934267;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ecamm Live Windows", BUILD_VERSION, BUILD_CHANNEL)
}
