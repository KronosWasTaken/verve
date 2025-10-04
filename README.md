# Verve

A system information tool for Windows, inspired by neofetch. Verve displays system information in a beautiful, colorful format with Windows logos and detailed system stats.

## Features

- **System Information**: OS, kernel, uptime, resolution, terminal info
- **Hardware Details**: CPU, GPU, memory usage, disk space
- **Package Managers**: Support for Scoop, Chocolatey, and Winget
- **Network Info**: Local IP, public IP, weather data
- **Customizable**: Configurable display options and themes
- **Windows Logos**: Beautiful ASCII art for different Windows versions

## Installation

1. **Prerequisites**:
   - Rust (latest stable version)
   - Windows 10/11

2. **Clone and Build**:
   ```bash
   git clone https://github.com/KronosWasTaken/verve.git
   cd verve
   cargo build --release
   ```

3. **The executable will be created at**: `target/release/verve.exe`


## Adding Verve to PATH

### Method 1: Add to System PATH (Recommended)

1. **Copy the executable**:
   - Copy `verve.exe` to a permanent location (e.g., `C:\Tools\verve\verve.exe`)

2. **Add to System PATH**:
   - Press `Win + R`, type `sysdm.cpl`, and press Enter
   - Click "Advanced" tab
   - Click "Environment Variables"
   - Under "System variables", find and select "Path", then click "Edit"
   - Click "New" and add the directory containing `verve.exe` (e.g., `C:\Tools\verve`)
   - Click "OK" to save all dialogs

3. **Restart your terminal** and run `verve` from anywhere

### Method 2: Add to User PATH

1. **Copy the executable** to your user directory (e.g., `C:\Users\YourName\bin\verve.exe`)

2. **Add to User PATH**:
   - Press `Win + R`, type `sysdm.cpl`, and press Enter
   - Click "Advanced" tab
   - Click "Environment Variables"
   - Under "User variables", find and select "Path", then click "Edit"
   - Click "New" and add your directory (e.g., `C:\Users\YourName\bin`)
   - Click "OK" to save all dialogs

3. **Restart your terminal** and run `verve` from anywhere

### Method 3: PowerShell Profile (Alternative)

Add this to your PowerShell profile to create an alias:

```powershell
# Open PowerShell profile
notepad $PROFILE

# Add this line (adjust path as needed)
Set-Alias verve "C:\Tools\verve\verve.exe"
```

## Usage

### Basic Usage

```bash
# Run with default settings
verve

# Run with specific options
verve --help
```

### Command Line Options

```bash
verve [OPTIONS]

Options:
  -g, --genconf          Reset your configuration file to the default
  -c, --config-path <PATH>  Specify a path to a custom config file
  -n, --noimage          Do not display any image or logo; display information only
  -l, --logo <VERSION>    Sets the version of Windows to derive the logo from
  -s, --stripansi         Output without any text effects or colors
  -a, --all              Display all built-in info segments
  --showdisks <DISKS>     Configure which disks are shown (comma-separated)
  --showpkgs <PKGS>      Configure which package managers are shown (comma-separated)
  -h, --help             Print help
  -V, --version          Print version
```

### Examples

```bash
# Display all information
verve --all

# Use Windows 10 logo
verve --logo "Windows 10"

# No colors or effects
verve --stripansi

# Show specific disks
verve --showdisks "C:,D:"

# Show specific package managers
verve --showpkgs "scoop,winget"
```

## Configuration

### Generate Default Config

```bash
verve --genconf
```

This creates a configuration file at `%USERPROFILE%\.config\verve\config.toml`

### Configuration Options

The config file supports the following options:

```toml
# verve configuration file
# noimage = false          # Hide logo/image
# logo = "Windows 11"      # Logo version (Windows 11, Windows 10, Windows 7, Microsoft)
# stripansi = false        # Disable colors and effects
# all = false             # Show all available information
# showdisks = ["C:"]      # Disks to display
# showpkgs = ["scoop", "choco", "winget"]  # Package managers to check
# info_items = [          # Information items to display
#   "title", "dashes", "os", "computer", "kernel", "uptime", 
#   "resolution", "terminal", "theme", "cpu", "gpu", "memory", 
#   "disk", "pwsh", "battery", "locale", "local_ip", "blank", "colorbar"
# ]
```

## Information Displayed

Verve can display the following information:

- **System**: OS, kernel, uptime, computer model
- **Hardware**: CPU, GPU, memory usage, disk space
- **Software**: Terminal, theme, PowerShell version
- **Network**: Local IP, public IP, weather
- **Packages**: Scoop, Chocolatey, Winget package counts
- **Visual**: Customizable Windows logos, color bars

## Logo Options

- `Windows 11` (default)
- `Windows 10` / `Windows 8.1` / `Windows 8`
- `Windows 7` / `Windows Vista` / `Windows XP`
- `Microsoft`

## Requirements

- Windows 10/11
- PowerShell (for some system information)
- Internet connection (for public IP and weather features)

## Troubleshooting

### "verve is not recognized as a command"

1. Ensure you've added the directory containing `verve.exe` to your PATH
2. Restart your terminal/command prompt
3. Try running with the full path: `C:\path\to\verve.exe`

### Missing system information

- Ensure you're running on Windows 10/11
- Some features require PowerShell to be available
- Network features require an internet connection

### Performance issues

- Use `--stripansi` for faster output
- Avoid using `--all` if you don't need all information
- Some package manager checks may be slow

## License

MIT License - see LICENSE file for details.

## Contributing

Contributions are welcome! Please feel free to submit issues and pull requests.

## Acknowledgments

Inspired by neofetch and other system information tools.
