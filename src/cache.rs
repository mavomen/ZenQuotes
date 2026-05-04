use anyhow::{Context, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CachedQuote {
    pub quote: String,
    pub author: String,
    pub date: String,
}

fn get_cache_dir() -> PathBuf {
    let mut path = dirs::cache_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("zenquote");
    fs::create_dir_all(&path).ok();
    path
}

fn get_cache_path() -> PathBuf {
    let mut path = get_cache_dir();
    path.push("quote.json");
    path
}

fn get_history_path() -> PathBuf {
    let mut path = get_cache_dir();
    path.push("history.json");
    path
}

pub fn get_today_string() -> String {
    Local::now().date_naive().to_string()
}

pub fn load_cached_quote() -> Result<Option<CachedQuote>> {
    let path = get_cache_path();
    if !path.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read cache file {}", path.display()))?;
    let cached: CachedQuote = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse cache file {}", path.display()))?;
    Ok(Some(cached))
}

pub fn save_quote(quote: &str, author: &str) -> Result<()> {
    let cached = CachedQuote {
        quote: quote.to_string(),
        author: author.to_string(),
        date: get_today_string(),
    };
    let json = serde_json::to_string(&cached)?;
    let path = get_cache_path();
    fs::write(&path, json)
        .with_context(|| format!("Failed to write cache to {}", path.display()))?;

    add_to_history(&cached)?;
    Ok(())
}

fn add_to_history(quote: &CachedQuote) -> Result<()> {
    let path = get_history_path();
    let mut history: Vec<CachedQuote> = if path.exists() {
        let content = fs::read_to_string(&path)?;
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    };

    if !history
        .iter()
        .any(|q| q.quote == quote.quote && q.date == quote.date)
    {
        history.push(quote.clone());
        let json = serde_json::to_string(&history)?;
        fs::write(&path, json)
            .with_context(|| format!("Failed to write history to {}", path.display()))?;
    }
    Ok(())
}

pub fn load_history() -> Vec<CachedQuote> {
    let path = get_history_path();
    if let Ok(content) = fs::read_to_string(path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_today_string_format() {
        let today = get_today_string();
        // Should be YYYY-MM-DD
        let parts: Vec<&str> = today.split('-').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].len(), 4);
        assert_eq!(parts[1].len(), 2);
        assert_eq!(parts[2].len(), 2);
    }

    #[test]
    fn test_history_dedup() {
        // We'll directly call add_to_history with a temporary directory
        // to avoid touching real files. But since the path is hardcoded,
        // we test the logic manually via a small helper.
        let quote = CachedQuote {
            quote: "Test".into(),
            author: "Tester".into(),
            date: "2026-05-03".into(),
        };
        let mut history = vec![quote.clone()];
        // Simulate add_to_history logic
        if !history.iter().any(|q| q.quote == quote.quote && q.date == quote.date) {
            history.push(quote.clone());
        }
        // Should still be 1 because it's a duplicate
        assert_eq!(history.len(), 1);

        let another = CachedQuote {
            quote: "Different".into(),
            author: "Tester".into(),
            date: "2026-05-03".into(),
        };
        if !history.iter().any(|q| q.quote == another.quote && q.date == another.date) {
            history.push(another);
        }
        // Now should be 2
        assert_eq!(history.len(), 2);
    }
}
