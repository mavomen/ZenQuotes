use colored::Colorize;
use crate::config::Config;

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

pub fn display_system_info(config: &Config) {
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
