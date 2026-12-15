//! Static build info for Gamemaker Studio 2 Ultimate.

pub const BUILD_VERSION: &str  = "v4.8.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "b7301c41fa42";
pub const BUILD_TIMESTAMP: u64 = 1757995398;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Gamemaker Studio 2 Ultimate", BUILD_VERSION, BUILD_CHANNEL)
}
