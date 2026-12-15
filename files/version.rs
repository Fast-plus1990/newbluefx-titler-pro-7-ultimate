//! Static build info for Newbluefx Titler Pro 7 Ultimate.

pub const BUILD_VERSION: &str  = "v2.1.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "dd29c2246952";
pub const BUILD_TIMESTAMP: u64 = 1713405927;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Newbluefx Titler Pro 7 Ultimate", BUILD_VERSION, BUILD_CHANNEL)
}
