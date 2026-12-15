#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "=== building vapourust-app (release) ==="
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" cargo build --release -p vapourust-app

BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_SVG_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"
ICON_64_DIR="$HOME/.local/share/icons/hicolor/64x64/apps"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_SVG_DIR" "$ICON_64_DIR"

install -m 755 target/release/vapourust-app "$BIN_DIR/vapourust"
install -m 644 crates/vapourust-ui/assets/vapourust-mark.svg "$ICON_SVG_DIR/vapourust.svg"
install -m 644 crates/vapourust-ui/assets/vapourust-mark-64.png "$ICON_64_DIR/vapourust.png"

cat > "$APP_DIR/vapourust.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Vapourust
Comment=Native Linux Steam Client
Exec=$BIN_DIR/vapourust
Icon=vapourust
StartupWMClass=vapourust
Categories=Game;
Terminal=false
MimeType=x-scheme-handler/steam;
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" || true
fi

echo "installed: $BIN_DIR/vapourust"
echo "desktop:   $APP_DIR/vapourust.desktop"
