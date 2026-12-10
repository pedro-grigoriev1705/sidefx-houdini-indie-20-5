//! Static build info for Sidefx Houdini Indie 20 5.

pub const BUILD_VERSION: &str  = "v1.0.28";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "e4a01c969ff2";
pub const BUILD_TIMESTAMP: u64 = 1751338829;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Sidefx Houdini Indie 20 5", BUILD_VERSION, BUILD_CHANNEL)
}
