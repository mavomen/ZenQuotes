# ZenQuotes

> Start your terminal with a daily dose of wisdom and a snapshot of your system.

ZenQuotes displays a carefully curated quote of the day alongside essential system information – all in a beautiful, distraction‑free format.

![ZenQuotes screenshot](https://user-images.githubusercontent.com/placeholder/zenquote-demo.png)

---

## ✨ Features

- **Daily quote** – fetched once per day from the [ZenQuotes API](https://zenquotes.io/)
- **Random quotes** – shake things up with `--random`
- **Cached for offline use** – once fetched, the quote is saved and displayed even without internet
- **Quote history** – never lose a great quote; all are stored automatically
- **System info** – kernel, uptime, CPU, memory, disk, GPU, package count, and more
- **Highly configurable** – choose exactly which system stats you want to see
- **Dynamic terminal width** – quotes wrap gracefully no matter your window size
- **Update notifications** – gently tells you when a new release is available on GitHub

---

## 🚀 Installation

### From crates.io (once published)

```bash
cargo install zenquote
```

### From source

```bash
git clone https://github.com/mavomen/ZenQuotes.git
cd ZenQuotes
cargo install --path .
```

Make sure `~/.cargo/bin` is in your `PATH`.

---

## 📖 Usage

```bash
zenquote              # Show today's quote + system info
zenquote --random     # Show a random quote + system info
zenquote --history    # Browse all previously fetched quotes
zenquote --help       # Display help
zenquote --version    # Print version
zenquote --generate-config  # Create a default config file
```

Pro tip: add `zenquote` to your shell’s startup file (`.bashrc`, `.zshrc`, etc.) to see a quote whenever you open a terminal.

---

## ⚙️ Configuration

The config file lives at `~/.config/zenquote/config.toml`.  
Generate it with `zenquote --generate-config` and edit to your liking:

```toml
# ZenQuote configuration file
# Set to false to hide that line from the system info section.

kernel_version = true
uptime = true
cpu_model = true
cpu_cores = true
cpu_usage = true
ram_total = true
ram_used = true
disk_usage = true
gpu_model = true
package_count = true
process_count = true
load_average = true
```

All fields default to `true`. Comment out or remove a line to use the default.

---

## 📦 Dependencies

ZenQuotes is built with lovely Rust crates:

- [clap](https://crates.io/crates/clap) – command‑line argument parsing
- [serde](https://crates.io/crates/serde) / [toml](https://crates.io/crates/toml) – configuration handling
- [ureq](https://crates.io/crates/ureq) – HTTP requests
- [sysinfo](https://crates.io/crates/sysinfo) – system information
- [colored](https://crates.io/crates/colored) – terminal colours
- [chrono](https://crates.io/crates/chrono) – date handling
- [terminal_size](https://crates.io/crates/terminal_size) – adaptive word wrapping
- [anyhow](https://crates.io/crates/anyhow) – ergonomic error handling

---

## 🧪 Development

```bash
# Run tests
cargo test

# Lint
cargo clippy

# Build release
cargo build --release
```

Continuous integration runs `cargo build`, `cargo test`, and `cargo clippy` on every push and pull request (see `.github/workflows/ci.yml`).

---

## 🤝 Contributing

Contributions, bug reports, and feature ideas are welcome!  
Open an issue or submit a pull request – all I ask is that you follow the existing code style and include tests where possible.

---

## 📜 License

This project is licensed under the [MIT License](LICENSE).

---

## 🙏 Acknowledgements

- Quote data provided by [ZenQuotes API](https://zenquotes.io/)
- System information gathered by the incredible [sysinfo](https://github.com/GuillaumeGomez/sysinfo) crate
- Inspired by tools like [motd](<https://en.wikipedia.org/wiki/MOTD_(Unix)>)>) and neofetch

---

Made with ❤️ and 🦀 by [mavomen](https://github.com/mavomen)
