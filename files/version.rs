//! Static build info for Red Giant Vfx Suite 2026.

pub const BUILD_VERSION: &str  = "v2.9.26";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "55a91ac9a7c4";
pub const BUILD_TIMESTAMP: u64 = 1726549615;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Red Giant Vfx Suite 2026", BUILD_VERSION, BUILD_CHANNEL)
}
