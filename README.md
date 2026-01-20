# OMEN Backlight GUI

A simple, lightweight Rust application to control the 4-zone RGB keyboard backlight on HP OMEN laptops running Linux. Built with [egui](https://github.com/emilk/egui).

## ⚠️ Prerequisite (Critical)

This application relies on a specific sysfs interface (`fourzone_color`) that is not yet available in standard Linux kernels. 

**You must install this DKMS driver for this tool to function:**
👉 **[hp-omen-gaming-wmi-dkms](https://github.com/NevetScar/hp-omen-gaming-wmi-dkms)**

### Linux Distribution Notes
- **Arch Linux**: The linked repository contains a `PKGBUILD` for easy installation. This setup has been verified to work on Arch.
- **Other Distributions**: While tested on Arch, the functionality should be identical on other distributions (Debian, Fedora, etc.) provided you can install the DKMS module from the source in the linked repository.

## Features

- **4-Zone Control**: Independently set colors for all 4 keyboard zones.
- **Visual Color Picker**: Easy-to-use RGB color selection.
- **State Persistence**: Reads the current color configuration on startup.
- **Lightweight**: Native application with minimal resource usage.

## Requirements

- **Operating System**: Linux (Tested on Arch Linux).
- **Hardware**: HP OMEN Laptop with a 4-zone RGB keyboard.
- **Kernel Module**: The [patched hp-wmi](https://github.com/NevetScar/hp-omen-gaming-wmi-dkms) driver must be loaded.

## Installation

### 1. Install System Dependencies
You will need Rust installed, along with development libraries for graphical applications.

**Arch Linux:**
```bash
sudo pacman -S rust gtk3
```

**Ubuntu/Debian:**
```bash
sudo apt install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
```

**Fedora:**
```bash
sudo dnf install libxcb-devel libxkbcommon-devel openssl-devel
```

### 2. Build the Project
```bash
git clone https://github.com/NevetScar/OMEN-backlight-gui.git
cd OMEN-backlight-gui
cargo build --release
```

## Usage

Since this application writes directly to `/sys/`, it requires write permissions to the backlight file.

### Option 1: Running with Sudo
```bash
sudo ./target/release/omen-backlight-gui
```

### Option 2: Running without Sudo (Recommended)
Create a udev rule to allow your user to write to the backlight file without root:

1. Create the rule file:
   ```bash
   echo 'ACTION=="add", SUBSYSTEM=="platform", DRIVER=="hp-wmi", RUN+="/bin/sh -c '\''chgrp plugdev /sys/devices/platform/hp-wmi/fourzone_color && chmod g+w /sys/devices/platform/hp-wmi/fourzone_color'\'''" | sudo tee /etc/udev/rules.d/99-omen-backlight.rules
   ```
2. Reload rules:
   ```bash
   sudo udevadm control --reload-rules && sudo udevadm trigger
   ```
   *(Note: Ensure your user is in the `plugdev` group, or change `plugdev` to your primary group.)*

## Troubleshooting

- **"Failed to write to sysfs"**: Permission denied. Use the udev rule above or run with `sudo`.
- **Path not found**: Ensure you have installed the [required DKMS driver](https://github.com/NevetScar/hp-omen-gaming-wmi-dkms).

## Disclaimer

This is an unofficial tool and is not affiliated with HP. Use at your own risk.

