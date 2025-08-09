use anyhow::{Context, Result};

use crate::cache;
use crate::config;
use crate::quote;
use crate::system;

pub fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let config = config::load_config();

    if args.len() > 1 {
        match args[1].as_str() {
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            "--random" | "-r" => {
                let (quote, author) =
                    quote::fetch_random_quote().context("Unable to fetch random quote")?;
                quote::display_quote(&quote, &author);
                system::display_system_info(&config);
                cache::save_quote(&quote, &author)?;
                return Ok(());
            }
            "--history" => {
                quote::display_history()?;
                return Ok(());
            }
            _ => {
                anyhow::bail!("Unknown option: {}", args[1]);
            }
        }
    }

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
            // Try to fallback to a previous cached quote
            if let Some(prev) = cache::load_cached_quote()? {
                eprintln!("⚠ Unable to fetch today's quote: {}", e);
                quote::display_quote(&prev.quote, &prev.author);
                system::display_system_info(&config);
            } else {
                // No cache at all – propagate the original error
                return Err(e).context("Unable to fetch quote and no cached quote available");
            }
        }
    }

    Ok(())
}

fn print_usage() {
    println!("zenquote - daily terminal quotes");
    println!();
    println!("Usage:");
    println!("  zenquote              Show today's quote");
    println!("  zenquote --random     Show a random quote");
    println!("  zenquote --history    Show quote history");
    println!("  zenquote --help       Show this help message");
    println!();
    println!("Config file: {}", config::get_config_path().display());
}
