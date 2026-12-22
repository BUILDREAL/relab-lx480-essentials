//! Static build info for Relab Lx480 Essentials.

pub const BUILD_VERSION: &str  = "v2.0.0";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "61be3ccc708f";
pub const BUILD_TIMESTAMP: u64 = 1771268365;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Relab Lx480 Essentials", BUILD_VERSION, BUILD_CHANNEL)
}
