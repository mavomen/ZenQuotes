# ZenQuotes Fetch

Daily quote from `zenquotes.io` for your terminal; minimal and loyal to Zen's spirit.

## Install

```bash
cargo install --path .
```

## Usage

Add to `~/.bashrc` or `~/.zshrc`:

```bash
zenquote
zenquote                     # Today's quote (default)
zenquote --random            # Random quote
zenquote --history           # Show your quote history
```

### Commands

```bash
zenquote                    # Today's quote (default)
zenquote --random           # Random quote
zenquote --history          # Show your quote history
zenquote --help             # Show help message
```

### Configuration

Create `~/.config/zenquote/config.toml` to customize system info display:

```toml
# all default to true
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
