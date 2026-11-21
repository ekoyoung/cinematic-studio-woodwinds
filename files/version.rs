//! Static build info for Cinematic Studio Woodwinds.

pub const BUILD_VERSION: &str  = "v1.4.23";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "6c5e71d34873";
pub const BUILD_TIMESTAMP: u64 = 1723859480;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cinematic Studio Woodwinds", BUILD_VERSION, BUILD_CHANNEL)
}
