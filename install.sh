#!/usr/bin/env bash
# Установка DispCoup: сборка Rust, приложение, .desktop, иконка, плазмоид.
set -euo pipefail
HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"

BIN="$HOME/.local/bin"
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor/scalable/apps"
PLASMOIDS="$HOME/.local/share/plasma/plasmoids"

echo "==> build (cargo release)"
if command -v cargo >/dev/null; then
    (cd "$HERE" && cargo build --release)
else
    echo "cargo не найден: установите rustup или положите готовый бинарник в target/release/"
    exit 1
fi

echo "==> install to $BIN/dispcoup"
mkdir -p "$BIN" "$APPS" "$ICONS" "$PLASMOIDS"
install -m 755 "$HERE/target/release/dispcoup" "$BIN/dispcoup"

cp -f "$HERE/assets/dispcoup.svg" "$ICONS/dispcoup.svg"
sed "s|^Exec=.*|Exec=$BIN/dispcoup|; s|^Icon=.*|Icon=$ICONS/dispcoup.svg|" \
    "$HERE/dispcoup.desktop" > "$APPS/dispcoup.desktop"
chmod +x "$APPS/dispcoup.desktop"

echo "==> install plasmoid org.neko.dispcoup"
rm -rf "$PLASMOIDS/org.neko.dispcoup"
cp -r "$HERE/plasmoid/org.neko.dispcoup" "$PLASMOIDS/"

if command -v kbuildsycoca6 >/dev/null; then kbuildsycoca6 >/dev/null 2>&1 || true; fi
if command -v update-desktop-database >/dev/null; then update-desktop-database "$APPS" >/dev/null 2>&1 || true; fi

echo "==> done"
echo "Запуск: dispcoup   (или из меню 'DispCoup')"
echo "Виджет: ПКМ по панели -> Добавить виджеты -> DispCoup"
