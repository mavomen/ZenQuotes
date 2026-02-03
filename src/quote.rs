use anyhow::{Context, Result};
use colored::Colorize;
use serde::Deserialize;

use crate::cache::load_history;

#[derive(Debug, Deserialize)]
struct ZenQuote {
    q: String,
    a: String,
}

fn fetch_quote(url: &str) -> Result<(String, String)> {
    let response = ureq::get(url)
        .timeout(std::time::Duration::from_secs(5))
        .call()
        .context("HTTP request failed")?;

    let body = response
        .into_string()
        .context("Failed to read response body")?;

    let quotes: Vec<ZenQuote> =
        serde_json::from_str(&body).context("Failed to parse quote JSON")?;

    let quote = quotes.first().context("API returned an empty quote list")?;

    Ok((quote.q.clone(), quote.a.clone()))
}

pub fn fetch_today_quote() -> Result<(String, String)> {
    fetch_quote("https://zenquotes.io/api/today")
}

pub fn fetch_random_quote() -> Result<(String, String)> {
    fetch_quote("https://zenquotes.io/api/random")
}

pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in words {
        if !current_line.is_empty() && current_line.len() + word.len() + 1 > width {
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
    lines
}

pub fn display_quote(quote: &str, author: &str) {
    let term_width = terminal_size::terminal_size()
        .map(|(w, _)| w.0 as usize)
        .unwrap_or(78);
    let max_width = (term_width.saturating_sub(3)).min(100);

    let lines = wrap_text(quote, max_width);

    println!();
    for line in &lines {
        println!("{} {}", "│".cyan(), line.white().italic());
    }
    println!("{}", "│".cyan());
    println!("{} {}", "│".cyan(), format!("— {}", author).yellow().bold());
    println!();
}

pub fn display_history() -> Result<()> {
    let history = load_history();

    if history.is_empty() {
        println!("{}", "No quote history found.".yellow());
        return Ok(());
    }

    println!();
    println!("{}", "Quote History:".cyan().bold());
    println!();

    for entry in history.iter().rev() {
        println!("{} {}", "│".cyan(), entry.date.bright_black());
        display_quote(&entry.quote, &entry.author);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wrap_text_short() {
        let result = wrap_text("Hello world", 20);
        assert_eq!(result, vec!["Hello world"]);
    }

    #[test]
    fn test_wrap_text_long() {
        let result = wrap_text("The quick brown fox", 10);
        assert_eq!(result, vec!["The quick", "brown fox"]);
    }

    #[test]
    fn test_wrap_text_exact_fit() {
        let result = wrap_text("abcdef ghijkl", 6);
        assert_eq!(result, vec!["abcdef", "ghijkl"]);
    }
}
