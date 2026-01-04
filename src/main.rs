use chrono::Local;
use colored::Colorize;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct ZenQuote {
    q: String,
    a: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct CachedQuote {
    quote: String,
    author: String,
    date: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    #[serde(default = "default_true")]
    kernel_version: bool,
    #[serde(default = "default_true")]
    uptime: bool,
    #[serde(default = "default_true")]
    cpu_model: bool,
    #[serde(default = "default_true")]
    cpu_cores: bool,
    #[serde(default = "default_true")]
    cpu_usage: bool,
    #[serde(default = "default_true")]
    ram_total: bool,
    #[serde(default = "default_true")]
    ram_used: bool,
    #[serde(default = "default_true")]
    disk_usage: bool,
    #[serde(default = "default_true")]
    gpu_model: bool,
    #[serde(default = "default_true")]
    package_count: bool,
    #[serde(default = "default_true")]
    process_count: bool,
    #[serde(default = "default_true")]
    load_average: bool,
}

fn default_true() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            kernel_version: true,
            uptime: true,
            cpu_model: true,
            cpu_cores: true,
            cpu_usage: true,
            ram_total: true,
            ram_used: true,
            disk_usage: true,
            gpu_model: true,
            package_count: true,
            process_count: true,
            load_average: true,
        }
    }
}

fn get_config_dir() -> PathBuf {
    let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("zenquote");
    fs::create_dir_all(&path).ok();
    path
}

fn get_config_path() -> PathBuf {
    let mut path = get_config_dir();
    path.push("config.toml");
    path
}

fn load_config() -> Config {
    let path = get_config_path();
    if let Ok(content) = fs::read_to_string(&path) {
        toml::from_str(&content).unwrap_or_default()
    } else {
        Config::default()
    }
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

fn load_history() -> Vec<CachedQuote> {
    let path = get_history_path();
    if let Ok(content) = fs::read_to_string(path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    }
}

fn fetch_today_quote() -> Option<(String, String)> {
    let response = ureq::get("https://zenquotes.io/api/today")
        .timeout(std::time::Duration::from_secs(5))
        .call()
        .ok()?;

    let body = response.into_string().ok()?;
    let quotes: Vec<ZenQuote> = serde_json::from_str(&body).ok()?;
    let quote = quotes.first()?;

    Some((quote.q.clone(), quote.a.clone()))
}

fn fetch_random_quote() -> Option<(String, String)> {
    let response = ureq::get("https://zenquotes.io/api/random")
        .timeout(std::time::Duration::from_secs(5))
        .call()
        .ok()?;

    let body = response.into_string().ok()?;
    let quotes: Vec<ZenQuote> = serde_json::from_str(&body).ok()?;
    let quote = quotes.first()?;

    Some((quote.q.clone(), quote.a.clone()))
}

fn display_quote(quote: &str, author: &str) {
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

fn run_command(cmd: &str) -> Option<String> {
    std::process::Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
}

fn get_kernel_version() -> String {
    run_command("uname -r").unwrap_or_else(|| "N/A".to_string())
}

fn get_uptime() -> String {
    if let Some(uptime) = run_command("uptime -p") {
        uptime.replace("up ", "")
    } else {
        "N/A".to_string()
    }
}

fn get_cpu_model() -> String {
    run_command("lscpu | grep 'Model name' | cut -d':' -f2 | xargs")
        .unwrap_or_else(|| "N/A".to_string())
}

fn get_cpu_cores() -> String {
    run_command("nproc").unwrap_or_else(|| "N/A".to_string())
}

fn get_cpu_usage() -> String {
    run_command("top -bn1 | grep 'Cpu(s)' | awk '{print $2}' | cut -d'%' -f1")
        .map(|s| format!("{}%", s))
        .unwrap_or_else(|| "N/A".to_string())
}

fn get_ram_total() -> String {
    run_command("free -h | awk '/^Mem:/ {print $2}'").unwrap_or_else(|| "N/A".to_string())
}

fn get_ram_used() -> String {
    run_command("free -h | awk '/^Mem:/ {print $3 \"/\" $2}'").unwrap_or_else(|| "N/A".to_string())
}

fn get_disk_usage() -> String {
    run_command("df -h / | awk 'NR==2 {print $3 \"/\" $2 \" (\" $5 \")\"}'")
        .unwrap_or_else(|| "N/A".to_string())
}

fn get_gpu_model() -> String {
    run_command("lspci | grep -i vga | cut -d':' -f3 | xargs").unwrap_or_else(|| "N/A".to_string())
}

fn get_package_count() -> String {
    let mut counts = Vec::new();

    if let Some(c) = run_command("dpkg -l 2>/dev/null | grep '^ii' | wc -l") {
        if c != "0" {
            counts.push(format!("apt:{}", c));
        }
    }
    if let Some(c) = run_command("pacman -Q 2>/dev/null | wc -l") {
        if c != "0" {
            counts.push(format!("pacman:{}", c));
        }
    }
    if let Some(c) = run_command("rpm -qa 2>/dev/null | wc -l") {
        if c != "0" {
            counts.push(format!("rpm:{}", c));
        }
    }
    if let Some(c) = run_command("flatpak list 2>/dev/null | wc -l") {
        if c != "0" {
            counts.push(format!("flatpak:{}", c));
        }
    }
    if let Some(c) = run_command("snap list 2>/dev/null | tail -n +2 | wc -l") {
        if c != "0" {
            counts.push(format!("snap:{}", c));
        }
    }

    if counts.is_empty() {
        "N/A".to_string()
    } else {
        counts.join(", ")
    }
}

fn get_process_count() -> String {
    run_command("ps aux | wc -l")
        .map(|s| s.parse::<i32>().map(|n| (n - 1).to_string()).unwrap_or(s))
        .unwrap_or_else(|| "N/A".to_string())
}

fn get_load_average() -> String {
    run_command("uptime | awk -F'load average:' '{print $2}' | xargs")
        .unwrap_or_else(|| "N/A".to_string())
}

fn display_system_info(config: &Config) {
    let mut items = Vec::new();

    if config.kernel_version {
        items.push(("Kernel", get_kernel_version()));
    }
    if config.uptime {
        items.push(("Uptime", get_uptime()));
    }
    if config.cpu_model {
        items.push(("CPU", get_cpu_model()));
    }
    if config.cpu_cores {
        items.push(("Cores", get_cpu_cores()));
    }
    if config.cpu_usage {
        items.push(("CPU Usage", get_cpu_usage()));
    }
    if config.ram_total {
        items.push(("RAM Total", get_ram_total()));
    }
    if config.ram_used {
        items.push(("RAM Used", get_ram_used()));
    }
    if config.disk_usage {
        items.push(("Disk", get_disk_usage()));
    }
    if config.gpu_model {
        items.push(("GPU", get_gpu_model()));
    }
    if config.package_count {
        items.push(("Packages", get_package_count()));
    }
    if config.process_count {
        items.push(("Processes", get_process_count()));
    }
    if config.load_average {
        items.push(("Load Avg", get_load_average()));
    }

    if items.is_empty() {
        return;
    }

    for (label, value) in items {
        println!("  {}: {}", label.bright_black(), value.white());
    }

    println!();
}

fn display_history() {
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

fn print_usage() {
    println!("zenquote - daily terminal quotes");
    println!();
    println!("Usage:");
    println!("  zenquote              Show today's quote");
    println!("  zenquote --random     Show a random quote");
    println!("  zenquote --history    Show quote history");
    println!("  zenquote --help       Show this help message");
    println!();
    println!("Config file: {}", get_config_path().display());
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = load_config();

    if args.len() > 1 {
        match args[1].as_str() {
            "--help" | "-h" => {
                print_usage();
                return;
            }
            "--random" | "-r" => {
                match fetch_random_quote() {
                    Some((quote, author)) => {
                        display_quote(&quote, &author);
                        display_system_info(&config);
                        save_quote(&quote, &author);
                    }
                    None => {
                        eprintln!("{}", "✗ Unable to fetch random quote".red());
                    }
                }
                return;
            }
            "--history" => {
                display_history();
                return;
            }
            _ => {
                eprintln!("{}", format!("Unknown option: {}", args[1]).red());
                eprintln!("Use --help for usage information");
                return;
            }
        }
    }

    let today = get_today_string();

    if let Some(cached) = load_cached_quote() {
        if cached.date == today {
            display_quote(&cached.quote, &cached.author);
            display_system_info(&config);
            return;
        }
    }

    match fetch_today_quote() {
        Some((quote, author)) => {
            save_quote(&quote, &author);
            display_quote(&quote, &author);
            display_system_info(&config);
        }
        None => {
            if let Some(cached) = load_cached_quote() {
                eprintln!(
                    "{}",
                    "⚠ Unable to fetch today's quote, showing previous quote".yellow()
                );
                display_quote(&cached.quote, &cached.author);
                display_system_info(&config);
            } else {
                eprintln!(
                    "{}",
                    "✗ Unable to fetch quote and no cached quote available".red()
                );
            }
        }
    }
}
