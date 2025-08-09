use crate::cache::load_history;
use colored::Colorize;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ZenQuote {
    q: String,
    a: String,
}

pub fn fetch_today_quote() -> Option<(String, String)> {
    fetch_quote("https://zenquotes.io/api/today")
}

pub fn fetch_random_quote() -> Option<(String, String)> {
    fetch_quote("https://zenquotes.io/api/random")
}

fn fetch_quote(url: &str) -> Option<(String, String)> {
    let response = ureq::get(url)
        .timeout(std::time::Duration::from_secs(5))
        .call()
        .ok()?;

    let body = response.into_string().ok()?;
    let quotes: Vec<ZenQuote> = serde_json::from_str(&body).ok()?;
    let quote = quotes.first()?;

    Some((quote.q.clone(), quote.a.clone()))
}

pub fn display_quote(quote: &str, author: &str) {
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

pub fn display_history() {
    let history = load_history();

    if history.is_empty() {
        println!("{}", "No quote history found.".yellow());
        return;
    }

    println!();
    println!("{}", "Quote History:".cyan().bold());
    println!();

    for entry in history.iter().rev() {
        println!("{} {}", "│".cyan(), entry.date.bright_black());
        display_quote(&entry.quote, &entry.author);
    }
}
