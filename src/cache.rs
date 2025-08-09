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

pub fn load_cached_quote() -> Option<CachedQuote> {
    let path = get_cache_path();
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn save_quote(quote: &str, author: &str) {
    let cached = CachedQuote {
        quote: quote.to_string(),
        author: author.to_string(),
        date: get_today_string(),
    };

    if let Ok(json) = serde_json::to_string(&cached) {
        let path = get_cache_path();
        fs::write(path, json).ok();
    }

    add_to_history(&cached);
}

fn add_to_history(quote: &CachedQuote) {
    let path = get_history_path();
    let mut history: Vec<CachedQuote> = if let Ok(content) = fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    };

    if !history
        .iter()
        .any(|q| q.quote == quote.quote && q.date == quote.date)
    {
        history.push(quote.clone());
        if let Ok(json) = serde_json::to_string(&history) {
            fs::write(path, json).ok();
        }
    }
}

pub fn load_history() -> Vec<CachedQuote> {
    let path = get_history_path();
    if let Ok(content) = fs::read_to_string(path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    }
}
