# 🖥️ SUI - Shell User Interface

[![Rust](https://img.shields.io/badge/rust-v1.75+-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-active-brightgreen.svg)]()

**SUI** (Shell User Interface) is a powerful, premium TUI-based desktop environment designed for terminal-heavy workflows, headless servers, and Linux enthusiasts. It transforms your raw terminal into a fully functional "Desktop" with window management, system telemetry, and a custom design system.

![SUI Desktop Main Mockup](file:///home/paris/.gemini/antigravity/brain/f93601e9-8351-4abd-a50f-e23272e9925a/sui_desktop_main_1778245681498.png)

---

## ✨ Key Features

- **🪟 Advanced Window Management**: Support for multiple windows, snapping, cascading, and minimization.
- **📟 Integrated Terminal**: A fully functional terminal applet with command history and tab completion.
- **📈 Real-time Telemetry**: Detailed CPU, Memory, and Network monitoring with sparkline graphs and custom widgets.
- **🕒 Interactive Widgets**: Analog and digital clock styles, system info widgets, and even a built-in puzzle game!
- **🎨 Dynamic Themes**: Curated color palettes (Dark, Light, Retro, etc.) and animated backgrounds (Mountains, Cityscape, Waves).
- **🚀 Branding Support**: Native support for Linux distros (Arch, Debian, SUI-core) with custom icons and info.
- **⚙️ Comprehensive Settings**: Customize your experience directly within the SUI environment.

---

## 📸 Screenshots

### System Monitoring & Task Management
Monitor your server's health with style. High-resolution sparklines and a detailed task manager ensure you always know what's happening.

![SUI System Monitor Mockup](file:///home/paris/.gemini/antigravity/brain/f93601e9-8351-4abd-a50f-e23272e9925a/sui_system_monitor_1778245717736.png)

### 🎥 Visual Demo
*Video demonstration coming soon! Watch this space for a full walkthrough of SUI's features and performance.*

### Terminal & Desktop Flow
Seamlessly switch between apps, drag windows, and interact with desktop icons using just your keyboard or mouse.

---

## 🛠️ Installation

### Prerequisites
- **Rust**: Ensure you have the latest stable version of Rust installed.
- **Terminal**: A terminal emulator with TrueColor support (e.g., Alacritty, Kitty, WezTerm).

### Build from Source
```bash
# Clone the repository
git clone https://github.com/paris/SUI.git
cd SUI

# Build the project
cargo build --release

# Run SUI
./target/release/sui
```

### Installation Script
You can also use the provided installation script:
```bash
chmod +x install.sh
./install.sh
```

---

## ⌨️ Keybindings

| Key | Action |
|-----|--------|
| `Ctrl+Alt+Q` | Quit SUI |
| `Tab` | Cycle window focus |
| `Escape` | Close current menu / launcher |
| `Arrow Keys` | Move cursor / navigate menus |
| `Enter / Space` | Select / Click |
| `Ctrl+C` | Copy (in applets) / Interrupt |
| `≡ (Icon)` | Toggle Launcher (Start Menu) |

---

## 🗺️ Roadmap

- [ ] **Snap Packages**: Native support for more package managers.
- [ ] **Multi-Monitor Support**: Intelligent window spanning across terminal multiplexers.
- [ ] **Plugin API**: Allow developers to create custom SUI applets in Rust or WASM.
- [ ] **Network Control**: Built-in WiFi and Bluetooth management applets.

---

## 📜 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

*Designed with ❤️ for the Linux community.*
