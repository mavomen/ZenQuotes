use anyhow::{Context, Result};
use clap::Parser;

use crate::cache;
use crate::config;
use crate::quote;
use crate::system;

/// ZenQuote – daily terminal quotes with system info
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Show a random quote instead of today's quote
    #[arg(short, long)]
    random: bool,

    /// Show quote history
    #[arg(short = 'H', long)]
    history: bool,

    /// Generate a default config file
    #[arg(long)]
    generate_config: bool,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    if cli.generate_config {
        config::generate()?;
        return Ok(());
    }

    let config = config::load_config();

    if cli.history {
        quote::display_history()?;
        return Ok(());
    }

    if cli.random {
        let (quote, author) =
            quote::fetch_random_quote().context("Unable to fetch random quote")?;
        quote::display_quote(&quote, &author);
        system::display_system_info(&config);
        cache::save_quote(&quote, &author)?;
        return Ok(());
    }

    // Default: today’s quote
    let today = cache::get_today_string();

    if let Some(cached) = cache::load_cached_quote()? {
        if cached.date == today {
            quote::display_quote(&cached.quote, &cached.author);
            system::display_system_info(&config);
            return Ok(());
        }
    }

    match quote::fetch_today_quote() {
        Ok((quote, author)) => {
            cache::save_quote(&quote, &author)?;
            quote::display_quote(&quote, &author);
            system::display_system_info(&config);
        }
        Err(e) => {
            if let Some(prev) = cache::load_cached_quote()? {
                eprintln!("⚠ Unable to fetch today's quote: {}", e);
                quote::display_quote(&prev.quote, &prev.author);
                system::display_system_info(&config);
            } else {
                return Err(e).context("Unable to fetch quote and no cached quote available");
            }
        }
    }

    Ok(())
}
