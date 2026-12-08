# DispCoup

[English](README.md) | **Русский**

**DispCoup** — компактная Linux-утилита для поворота дисплея на 0°, 90°, 180°
или 270°. Интерфейс вдохновлён AMI/Award BIOS начала 2000-х: синие служебные
полосы, пиксельный шрифт, крупные плитки и CRT-эффект. Окно удобно использовать
мышью, клавиатурой и на небольшом сенсорном экране.

Программа написана на Rust с `eframe/egui`. Конфиги KDE не изменяет: сохраняет
только собственные настройки в `~/.config/dispcoup/config.ini`, а поворот
выполняет через системный backend.

## Возможности

- Поворот всех активных выходов: 90° / 180° / 270° / 0°.
- Короткая анимация применения поворота.
- Светлая и тёмная темы.
- Акцентные цвета и CRT-эффект.
- Запуск из панели KDE (плазмоид), меню приложений или терминала.
- Поддержка KDE Wayland, X11/XFCE/LXQt и wlroots.
- Автоподгонка размера под маленькие экраны.
- Крупные плитки-кнопки, удобные для тачскрина.
- Размер окна от 60% до 140%.
- Автоматическое закрытие после успешного поворота.

## Зависимости

- Rust stable и `cargo`.
- Для KDE Wayland: `kscreen-doctor`.
- Для X11: `xrandr`.
- Для wlroots: `wlr-randr`.
- Шрифт Press Start 2P (OFL) включён в `assets/`.

Backend-зависимости нужны только для соответствующего типа сессии. DispCoup
устанавливается в домашний каталог, не требует `sudo` и не меняет конфигурацию
KDE.

### Debian/Ubuntu

```bash
sudo apt install build-essential pkg-config libwayland-dev libx11-dev \
  libxkbcommon-dev libegl1-mesa-dev libkscreen-bin x11-xserver-utils wlr-randr
```

`libkscreen-bin` содержит `kscreen-doctor`, а `x11-xserver-utils` — `xrandr`.

### Fedora

```bash
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config wayland-devel \
  libX11-devel libxkbcommon-devel mesa-libEGL-devel kscreen xrandr wlr-randr
```

### Arch Linux

```bash
sudo pacman -S base-devel pkgconf wayland libx11 libxkbcommon mesa \
  kscreen xorg-xrandr wlr-randr
```

## Сборка и установка

### EndeavourOS: готовый бинарник

Если нужно только запустить DispCoup, Rust и Cargo **не нужны**. Установи
инструменты backend, скачай бинарник релиза и положи его в `~/.local/bin`:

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

Используй backend своей сессии: `kscreen` для KDE Wayland, `xorg-xrandr` для
X11 или `wlr-randr` для wlroots. Скачанный файл — готовый бинарник релиза.

### EndeavourOS: сборка из исходников

На чистом EndeavourOS установи компилятор, системные библиотеки, инструменты
backend и Rust:

```bash
sudo pacman -Syu --needed base-devel pkgconf curl wayland libx11 \
  libxkbcommon mesa kscreen xorg-xrandr wlr-randr
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup component add rustfmt
```

Затем скачай исходники и собери DispCoup самостоятельно:

```bash
git clone https://github.com/CARDZE-ROSTRUM-git/dispcoup.git
cd dispcoup
cargo build --release
./target/release/dispcoup
```

При первой сборке Cargo сам скачает все Rust-crate из `Cargo.toml` и
`Cargo.lock`.

### Debian/Ubuntu: готовый бинарник

На чистом Debian или Ubuntu Rust не нужен, если используется готовый бинарник
релиза. Установи инструменты backend:

```bash
sudo apt update
sudo apt install curl ca-certificates x11-xserver-utils
# KDE Wayland:
sudo apt install libkscreen-bin
# wlroots (если пакет доступен в версии Debian/Ubuntu):
sudo apt install wlr-randr
```

Скачай и установи бинарник без `sudo`:

```bash
curl -fL -o /tmp/dispcoup \
  https://github.com/CARDZE-ROSTRUM-git/dispcoup/releases/latest/download/dispcoup
chmod +x /tmp/dispcoup
mkdir -p ~/.local/bin
install -m 755 /tmp/dispcoup ~/.local/bin/dispcoup
rm -f /tmp/dispcoup
dispcoup
```

Используй `libkscreen-bin` для KDE Wayland, `x11-xserver-utils` для X11 или
`wlr-randr` для wlroots. В старых версиях Debian имена пакетов могут отличаться.

### Debian/Ubuntu: сборка из исходников

Установи компилятор, системные библиотеки и инструменты поворота:

```bash
sudo apt update
sudo apt install build-essential pkg-config git curl ca-certificates \
  libwayland-dev libx11-dev libxkbcommon-dev libegl1-mesa-dev \
  libkscreen-bin x11-xserver-utils wlr-randr
```

Установи Rust и `rustfmt` в домашний каталог:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup component add rustfmt
```

Скачай исходники и собери проект:

```bash
git clone https://github.com/CARDZE-ROSTRUM-git/dispcoup.git
cd dispcoup
cargo build --release
./target/release/dispcoup
```

При первой сборке Cargo сам скачивает Rust-crate из `Cargo.toml` и `Cargo.lock`.

### Установка Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup component add rustfmt
```

Команда `cargo build --release` сама скачивает Rust-crate из `Cargo.toml` и
`Cargo.lock`; отдельно скачивать crate-зависимости не нужно.

### Сборка

```bash
git clone https://github.com/CARDZE-ROSTRUM-git/dispcoup.git
cd dispcoup
cargo build --release
```

Готовый бинарник находится в `target/release/dispcoup`. Запуск без установки:

```bash
./target/release/dispcoup
```

### Установка в домашний каталог

```bash
./install.sh
```

После установки запуск:

```bash
dispcoup
```

Установка выполняется в `~/.local`, не требует `sudo` и не меняет конфиги KDE.
Настройки хранятся в `~/.config/dispcoup/config.ini`. Плазмоид добавляется
вручную: ПКМ по панели → «Добавить виджеты» → **DispCoup**.

Если нужен только бинарник без интеграции с меню и панелью:

```bash
mkdir -p ~/.local/bin
install -m 755 target/release/dispcoup ~/.local/bin/dispcoup
~/.local/bin/dispcoup
```

## Удаление

```bash
rm -f ~/.local/bin/dispcoup
rm -f ~/.local/share/applications/dispcoup.desktop
rm -f ~/.local/share/icons/hicolor/scalable/apps/dispcoup.svg
rm -rf ~/.local/share/plasma/plasmoids/org.neko.dispcoup
```

Удаление файлов установки не удаляет `~/.config/dispcoup/config.ini`.

## Использование

```bash
dispcoup               # открыть окно
dispcoup --rotate 90   # повернуть без окна
```

Горячие клавиши: `1`–`4` — поворот, `F2` — настройки, `Esc` — выход.

## Настройки

Файл `~/.config/dispcoup/config.ini`:

```ini
theme=light   # light | dark
color=cyan    # white gray red orange yellow green cyan blue violet pink
auto_close=true
scale=1.0     # размер окна: 0.6..1.4
```

## Структура

```text
src/main.rs        приложение и отрисовка
assets/            шрифт и иконка
plasmoid/          виджет панели KDE Plasma 6
dispcoup.desktop
install.sh
```

## Лицензия

Код — MIT (см. `LICENSE`). Шрифт Press Start 2P — SIL Open Font License 1.1.
