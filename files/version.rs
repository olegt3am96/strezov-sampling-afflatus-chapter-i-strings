//! Static build info for Strezov Sampling Afflatus Chapter I Strings.

pub const BUILD_VERSION: &str  = "v1.3.5";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "b8b79bbc66d3";
pub const BUILD_TIMESTAMP: u64 = 1721600431;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Strezov Sampling Afflatus Chapter I Strings", BUILD_VERSION, BUILD_CHANNEL)
}
