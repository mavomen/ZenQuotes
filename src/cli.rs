use crate::cache;
use crate::config;
use crate::quote;
use crate::system;
use std::env;

pub fn run() {
    let args: Vec<String> = env::args().collect();
    let config = config::load_config();

    if args.len() > 1 {
        match args[1].as_str() {
            "--help" | "-h" => {
                print_usage();
                return;
            }
            "--random" | "-r" => {
                match quote::fetch_random_quote() {
                    Some((quote, author)) => {
                        quote::display_quote(&quote, &author);
                        system::display_system_info(&config);
                        cache::save_quote(&quote, &author);
                    }
                    None => {
                        eprintln!("{}", "✗ Unable to fetch random quote".red());
                    }
                }
                return;
            }
            "--history" => {
                quote::display_history();
                return;
            }
            _ => {
                eprintln!("{}", format!("Unknown option: {}", args[1]).red());
                eprintln!("Use --help for usage information");
                return;
            }
        }
    }

    let today = cache::get_today_string();

    if let Some(cached) = cache::load_cached_quote() {
        if cached.date == today {
            quote::display_quote(&cached.quote, &cached.author);
            system::display_system_info(&config);
            return;
        }
    }

    match quote::fetch_today_quote() {
        Some((quote, author)) => {
            cache::save_quote(&quote, &author);
            quote::display_quote(&quote, &author);
            system::display_system_info(&config);
        }
        None => {
            if let Some(cached) = cache::load_cached_quote() {
                eprintln!(
                    "{}",
                    "⚠ Unable to fetch today's quote, showing previous quote".yellow()
                );
                quote::display_quote(&cached.quote, &cached.author);
                system::display_system_info(&config);
            } else {
                eprintln!(
                    "{}",
                    "✗ Unable to fetch quote and no cached quote available".red()
                );
            }
        }
    }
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
