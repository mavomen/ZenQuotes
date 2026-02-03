use anyhow::{Context, Result};

/// Check GitHub for a newer release.
/// Returns `Ok(Some(new_version))` if a newer version exists,
/// `Ok(None)` if up-to-date, or an error if the check failed (e.g., offline).
pub fn check_for_updates(current_version: &str) -> Result<Option<String>> {
    let response = ureq::get("https://api.github.com/repos/mavomen/ZenQuotes/releases/latest")
        .timeout(std::time::Duration::from_secs(3))
        .call()
        .context("Failed to fetch latest release info")?;

    let body = response.into_string()?;
    let json: serde_json::Value = serde_json::from_str(&body)?;
    let tag = json["tag_name"]
        .as_str()
        .context("Missing tag_name in GitHub response")?;

    // Strip leading 'v' if present (e.g., "v1.2.3" -> "1.2.3")
    let latest_version = tag.strip_prefix('v').unwrap_or(tag);

    if is_newer(latest_version, current_version) {
        Ok(Some(latest_version.to_string()))
    } else {
        Ok(None)
    }
}

fn is_newer(latest: &str, current: &str) -> bool {
    let parse_parts =
        |v: &str| -> Vec<u32> { v.split('.').filter_map(|s| s.parse().ok()).collect() };

    let latest_parts = parse_parts(latest);
    let current_parts = parse_parts(current);

    for (l, c) in latest_parts.iter().zip(current_parts.iter()) {
        if l > c {
            return true;
        }
        if l < c {
            return false;
        }
    }
    // If all common parts are equal, a longer version (e.g., 1.0.1 vs 1.0.0) is newer
    latest_parts.len() > current_parts.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_newer_same_version() {
        assert!(!is_newer("1.0.0", "1.0.0"));
    }

    #[test]
    fn test_is_newer_major() {
        assert!(is_newer("2.0.0", "1.0.0"));
    }

    #[test]
    fn test_is_newer_minor() {
        assert!(is_newer("1.2.0", "1.1.0"));
    }

    #[test]
    fn test_is_newer_patch() {
        assert!(is_newer("1.0.1", "1.0.0"));
    }

    #[test]
    fn test_is_newer_older() {
        assert!(!is_newer("1.0.0", "2.0.0"));
    }

    #[test]
    fn test_is_newer_different_length() {
        assert!(is_newer("1.0.0.1", "1.0.0"));
        assert!(!is_newer("1.0", "1.0.0"));
    }

    #[test]
    fn test_is_newer_v_prefix() {
        // The public function strips v, but is_newer already receives clean versions.
        // This test just verifies the underlying logic with clean inputs.
        assert!(is_newer("1.0.1", "1.0.0"));
    }
}
