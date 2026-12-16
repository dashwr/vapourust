#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "=== building vapourust-app and vapourust-webview (release) ==="
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" cargo build --release -p vapourust-app -p vapourust-webview --bin vapourust-web

BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_SVG_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"
PIXMAPS_DIR="$HOME/.local/share/pixmaps"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_SVG_DIR" "$PIXMAPS_DIR"

install -m 755 target/release/vapourust-app "$BIN_DIR/vapourust"
install -m 755 target/release/vapourust-web "$BIN_DIR/vapourust-web"
install -m 644 crates/vapourust-ui/assets/vapourust-mark.svg "$ICON_SVG_DIR/vapourust.svg"
install -m 644 crates/vapourust-ui/assets/vapourust-mark-256.png "$PIXMAPS_DIR/vapourust.png"

for s in 16 32 64 128 256; do
    ICON_DIR="$HOME/.local/share/icons/hicolor/${s}x${s}/apps"
    mkdir -p "$ICON_DIR"
    install -m 644 "crates/vapourust-ui/assets/vapourust-mark-${s}.png" "$ICON_DIR/vapourust.png"
done

if command -v gio >/dev/null 2>&1; then
    gio set "$BIN_DIR/vapourust" metadata::custom-icon "file://$ICON_SVG_DIR/vapourust.svg" || true
fi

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
rm -f "$HOME/.cache/icon-cache.kcache"
if command -v kbuildsycoca6 >/dev/null 2>&1; then
    kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi

echo "installed: $BIN_DIR/vapourust"
echo "desktop:   $APP_DIR/vapourust.desktop"
