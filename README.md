# DispCoup

**English** | [Русский](README.ru.md)

**DispCoup** is an open-source Linux utility for rotating displays to 0°, 90°,
180° or 270°. Its interface is inspired by early-2000s AMI/Award BIOS screens:
blue BIOS bars, a pixel font, large buttons and a CRT effect.

It is written in Rust with `eframe/egui`. DispCoup does not edit KDE settings;
it stores only its own configuration in `~/.config/dispcoup/config.ini` and
uses the selected system backend to rotate the display.

## Features

- Rotate active outputs to 0°, 90°, 180° or 270°.
- Light and dark themes, accent colors and CRT-style visuals.
- Launch from KDE Plasma, the application menu or a terminal.
- KDE Wayland, X11/XFCE/LXQt and wlroots support.
- Automatic sizing for small screens.
- Large touchscreen-friendly buttons.
- Window scale from 60% to 140%.
- Optional automatic close after a successful rotation.
- KDE Plasma widget in `plasmoid/`.

## Dependencies

### Build dependencies

- Rust stable, `cargo` and `rustfmt`.
- A C/C++ compiler and `pkg-config` for native Rust dependencies.
- Wayland/X11 development libraries used by `eframe`.

Install Rust, Cargo and rustfmt in your home directory:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup component add rustfmt
```

Cargo downloads the Rust crates listed in `Cargo.toml` and locked in
`Cargo.lock` automatically during `cargo build --release`; no manual crate
download is needed.

### Runtime backends

Install only the backend needed by your session:

- KDE Wayland: `kscreen-doctor`.
- X11: `xrandr`.
- wlroots: `wlr-randr`.

DispCoup installs into the home directory, needs no `sudo` and does not modify
KDE configuration files. The commands below use `sudo` only for system packages.

#### Debian/Ubuntu

```bash
sudo apt update
sudo apt install build-essential pkg-config libwayland-dev libx11-dev \
  libxkbcommon-dev libegl1-mesa-dev libkscreen-bin \
  x11-xserver-utils wlr-randr
```

`libkscreen-bin` provides `kscreen-doctor`; `x11-xserver-utils` provides
`xrandr`.

#### Fedora

```bash
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config wayland-devel \
  libX11-devel libxkbcommon-devel mesa-libEGL-devel kscreen xrandr wlr-randr
```

#### Arch Linux

```bash
sudo pacman -Syu --needed base-devel pkgconf wayland libx11 \
  libxkbcommon mesa kscreen xorg-xrandr wlr-randr
```

## Build and install

### EndeavourOS: ready-made binary

If you only want to run DispCoup, Rust and Cargo are **not** needed. Install
the display backend tools, download the release binary, and put it in your
user's `~/.local/bin`:

```bash
sudo pacman -Syu --needed curl kscreen xorg-xrandr wlr-randr
curl -fL -o /tmp/dispcoup \
  https://github.com/CARDZE-ROSTRUM-git/dispcoup/releases/latest/download/dispcoup
chmod +x /tmp/dispcoup
mkdir -p ~/.local/bin
install -m 755 /tmp/dispcoup ~/.local/bin/dispcoup
rm -f /tmp/dispcoup
dispcoup
```

Use the backend needed by your session: `kscreen` for KDE Wayland,
`xorg-xrandr` for X11, or `wlr-randr` for wlroots. The downloaded file is a
ready-to-run release binary.

### EndeavourOS: build from source

On a clean EndeavourOS installation, install the compiler, native libraries,
backend tools and Rust:

```bash
sudo pacman -Syu --needed base-devel pkgconf curl wayland libx11 \
  libxkbcommon mesa kscreen xorg-xrandr wlr-randr
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup component add rustfmt
```

Then clone and build DispCoup yourself:

```bash
git clone https://github.com/CARDZE-ROSTRUM-git/dispcoup.git
cd dispcoup
cargo build --release
./target/release/dispcoup
```

The first build downloads all Rust crates from `Cargo.toml`/`Cargo.lock`.

### Debian/Ubuntu: ready-made binary

For a clean Debian or Ubuntu installation, Rust is not needed when using the
prebuilt release binary. Install the backend tools first:

```bash
sudo apt update
sudo apt install curl ca-certificates x11-xserver-utils
# KDE Wayland:
sudo apt install libkscreen-bin
# wlroots (if available in your Debian/Ubuntu release):
sudo apt install wlr-randr
```

Download and install the binary without `sudo`:

```bash
curl -fL -o /tmp/dispcoup \
  https://github.com/CARDZE-ROSTRUM-git/dispcoup/releases/latest/download/dispcoup
chmod +x /tmp/dispcoup
mkdir -p ~/.local/bin
install -m 755 /tmp/dispcoup ~/.local/bin/dispcoup
rm -f /tmp/dispcoup
dispcoup
```

Use `libkscreen-bin` for KDE Wayland, `x11-xserver-utils` for X11, or
`wlr-randr` for wlroots. Package names can differ on older Debian releases.

### Debian/Ubuntu: build from source

Install the compiler, native libraries and display backends:

```bash
sudo apt update
sudo apt install build-essential pkg-config git curl ca-certificates \
  libwayland-dev libx11-dev libxkbcommon-dev libegl1-mesa-dev \
  libkscreen-bin x11-xserver-utils wlr-randr
```

Install Rust and rustfmt in your home directory:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup component add rustfmt
```

Clone and build:

```bash
git clone https://github.com/CARDZE-ROSTRUM-git/dispcoup.git
cd dispcoup
cargo build --release
./target/release/dispcoup
```

Cargo downloads the Rust crates from `Cargo.toml` and `Cargo.lock` during the
first build.

### Fedora

See the package list above, then install Rust with rustup and use the same
`git clone` and `cargo build --release` commands.

### Arch Linux / EndeavourOS

See the dedicated ready-made-binary and source-build instructions above.

```bash
git clone https://github.com/CARDZE-ROSTRUM-git/dispcoup.git
cd dispcoup
cargo build --release
```

The ready binary is `target/release/dispcoup`. Run it without installing:

```bash
./target/release/dispcoup
```

Install into your home directory:

```bash
./install.sh
```

Then launch it with:

```bash
dispcoup
```

The installer uses `~/.local`, does not require `sudo` and does not change KDE
configuration. Settings are stored in `~/.config/dispcoup/config.ini`.

The Plasma widget must be added manually: right-click the panel → **Add
Widgets** → **DispCoup**.

For a binary-only user install:

```bash
mkdir -p ~/.local/bin
install -m 755 target/release/dispcoup ~/.local/bin/dispcoup
~/.local/bin/dispcoup
```

## Uninstall

```bash
rm -f ~/.local/bin/dispcoup
rm -f ~/.local/share/applications/dispcoup.desktop
rm -f ~/.local/share/icons/hicolor/scalable/apps/dispcoup.svg
rm -rf ~/.local/share/plasma/plasmoids/org.neko.dispcoup
```

This removes installed files but keeps `~/.config/dispcoup/config.ini`.

## Usage

```bash
dispcoup               # open the window
dispcoup --rotate 90   # rotate without opening the window
```

Keyboard shortcuts: `1`–`4` rotate, `F2` opens Settings, and `Esc` exits.

## Configuration

The configuration file is `~/.config/dispcoup/config.ini`:

```ini
theme=light   # light | dark
color=cyan    # white gray red orange yellow green cyan blue violet pink
auto_close=true
scale=1.0     # window scale: 0.6..1.4
```

## Project layout

```text
src/main.rs        application and rendering
assets/            font and icon
plasmoid/          KDE Plasma 6 widget
dispcoup.desktop
install.sh
```

## License

The code is licensed under MIT; see `LICENSE`. Press Start 2P is distributed
under the SIL Open Font License 1.1.
