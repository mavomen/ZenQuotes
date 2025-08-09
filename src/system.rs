use crate::config::Config;
use colored::Colorize;
use sysinfo::System;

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
    let uptime_secs = System::uptime();
    if uptime_secs == 0 {
        return "N/A".to_string();
    }
    let days = uptime_secs / 86_400;
    let hours = (uptime_secs % 86_400) / 3_600;
    let minutes = (uptime_secs % 3_600) / 60;

    let mut parts = vec![];
    if days > 0 {
        parts.push(format!("{} day{}", days, if days == 1 { "" } else { "s" }));
    }
    if hours > 0 {
        parts.push(format!(
            "{} hour{}",
            hours,
            if hours == 1 { "" } else { "s" }
        ));
    }
    if minutes > 0 || parts.is_empty() {
        parts.push(format!(
            "{} minute{}",
            minutes,
            if minutes == 1 { "" } else { "s" }
        ));
    }

    parts.join(", ")
}

fn get_cpu_model(sys: &System) -> String {
    sys.cpus()
        .first()
        .map(|cpu| cpu.brand().to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

fn get_cpu_cores(sys: &System) -> String {
    if let Some(count) = System::physical_core_count() {
        count.to_string()
    } else {
        sys.cpus().len().to_string()
    }
}

fn get_cpu_usage(sys: &System) -> String {
    format!("{:.1}%", sys.global_cpu_usage())
}

fn get_ram_total(sys: &System) -> String {
    let total_kb = sys.total_memory();
    format_memory(total_kb)
}

fn get_ram_used(sys: &System) -> String {
    let total_kb = sys.total_memory();
    let used_kb = total_kb - sys.available_memory();
    format!("{} / {}", format_memory(used_kb), format_memory(total_kb))
}

fn format_memory(kb: u64) -> String {
    if kb >= 1_048_576 {
        format!("{:.1} GiB", kb as f64 / 1_048_576.0)
    } else if kb >= 1_024 {
        format!("{:.1} MiB", kb as f64 / 1_024.0)
    } else {
        format!("{} KiB", kb)
    }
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

fn get_process_count(sys: &System) -> String {
    sys.processes().len().to_string()
}

fn get_load_average() -> String {
    let load = System::load_average();
    format!("{:.2} {:.2} {:.2}", load.one, load.five, load.fifteen)
}

pub fn display_system_info(config: &Config) {
    let mut sys = System::new_all();
    sys.refresh_all();
    sys.refresh_cpu_all();

    let mut items = Vec::new();

    if config.kernel_version {
        items.push(("Kernel", get_kernel_version()));
    }
    if config.uptime {
        items.push(("Uptime", get_uptime())); // <-- no argument
    }
    if config.cpu_model {
        items.push(("CPU", get_cpu_model(&sys)));
    }
    if config.cpu_cores {
        items.push(("Cores", get_cpu_cores(&sys)));
    }
    if config.cpu_usage {
        items.push(("CPU Usage", get_cpu_usage(&sys)));
    }
    if config.ram_total {
        items.push(("RAM Total", get_ram_total(&sys)));
    }
    if config.ram_used {
        items.push(("RAM Used", get_ram_used(&sys)));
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
        items.push(("Processes", get_process_count(&sys)));
    }
    if config.load_average {
        items.push(("Load Avg", get_load_average())); // <-- no argument
    }

    if items.is_empty() {
        return;
    }

    for (label, value) in items {
        println!("  {}: {}", label.bright_black(), value.white());
    }

    println!();
}
