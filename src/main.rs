use chrono::Local;
use colored::Colorize;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct ZenQuote {
    q: String,
    a: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct CachedQuote {
    quote: String,
    author: String,
    date: String,
}

fn get_cache_path() -> PathBuf {
    let mut path = dirs::cache_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("zenquote");
    fs::create_dir_all(&path).ok();
    path.push("quote.json");
    path
}

fn get_today_string() -> String {
    Local::now().date_naive().to_string()
}

fn load_cached_quote() -> Option<CachedQuote> {
    let path = get_cache_path();
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

fn save_quote(quote: &str, author: &str) {
    let cached = CachedQuote {
        quote: quote.to_string(),
        author: author.to_string(),
        date: get_today_string(),
    };

    if let Ok(json) = serde_json::to_string(&cached) {
        let path = get_cache_path();
        fs::write(path, json).ok();
    }
}

fn fetch_quote() -> Option<(String, String)> {
    let response = ureq::get("https://zenquotes.io/api/today")
        .timeout(std::time::Duration::from_secs(5))
        .call()
        .ok()?;

    let body = response.into_string().ok()?;
    let quotes: Vec<ZenQuote> = serde_json::from_str(&body).ok()?;
    let quote = quotes.first()?;

    Some((quote.q.clone(), quote.a.clone()))
}

fn display_quote(quote: &str, author: &str, _is_cached: bool) {
    let max_width = 78;

    println!();

    let words: Vec<&str> = quote.split_whitespace().collect();
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in words {
        if current_line.len() + word.len() + 1 > max_width {
            lines.push(current_line.clone());
            current_line = word.to_string();
        } else {
            if !current_line.is_empty() {
                current_line.push(' ');
            }
            current_line.push_str(word);
        }
    }
    if !current_line.is_empty() {
        lines.push(current_line);
    }

    for line in &lines {
        println!("{} {}", "│".cyan(), line.white().italic());
    }

    println!("{}", "│".cyan());
    println!("{} {}", "│".cyan(), format!("— {}", author).yellow().bold());

    println!();
}

fn main() {
    let today = get_today_string();

    if let Some(cached) = load_cached_quote() {
        if cached.date == today {
            display_quote(&cached.quote, &cached.author, true);
            return;
        }
    }

    match fetch_quote() {
        Some((quote, author)) => {
            save_quote(&quote, &author);
            display_quote(&quote, &author, false);
        }
        None => {
            if let Some(cached) = load_cached_quote() {
                eprintln!(
                    "{}",
                    "⚠ Unable to fetch today's quote, showing previous quote".yellow()
                );
                display_quote(&cached.quote, &cached.author, true);
            } else {
                eprintln!(
                    "{}",
                    "✗ Unable to fetch quote and no cached quote available".red()
                );
            }
        }
    }
}
