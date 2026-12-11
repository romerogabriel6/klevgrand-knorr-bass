//! Static build info for Klevgrand Knorr Bass.

pub const BUILD_VERSION: &str  = "v3.7.12";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "827584df536b";
pub const BUILD_TIMESTAMP: u64 = 1705247551;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Klevgrand Knorr Bass", BUILD_VERSION, BUILD_CHANNEL)
}
