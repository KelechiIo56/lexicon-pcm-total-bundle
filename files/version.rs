//! Static build info for Lexicon Pcm Total Bundle.

pub const BUILD_VERSION: &str  = "v2.2.18";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "c1346c73bfde";
pub const BUILD_TIMESTAMP: u64 = 1716766981;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Lexicon Pcm Total Bundle", BUILD_VERSION, BUILD_CHANNEL)
}
