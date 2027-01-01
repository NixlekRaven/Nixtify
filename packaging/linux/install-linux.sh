#!/usr/bin/env bash
set -euo pipefail

# Portable Linux installer for Nixtify.
# Installs the release binary, desktop launcher, and icon into standard XDG user directories.
#
# Usage:
#   ./packaging/linux/install-linux.sh             # Install to app menu & ~/.local/bin
#   ./packaging/linux/install-linux.sh --desktop   # Also add a Desktop shortcut
#   ./packaging/linux/install-linux.sh --uninstall # Remove installed files

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BIN_SRC="$REPO_ROOT/target/release/Nixtify"
DESKTOP_SRC="$REPO_ROOT/packaging/linux/nixtify.desktop"
ICON_SRC="$REPO_ROOT/assets/nixtify-logo.png"

BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor/256x256/apps"
DESKTOP_DIR="$(xdg-user-dir DESKTOP 2>/dev/null || echo "$HOME/Desktop")"

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$BIN_DIR/Nixtify" "$APP_DIR/nixtify.desktop" "$ICON_DIR/nixtify.png" "$DESKTOP_DIR/Nixtify.desktop"
  echo "Removed Nixtify from $BIN_DIR, $APP_DIR, and $ICON_DIR."
  exit 0
fi

if [ ! -x "$BIN_SRC" ]; then
  echo "Building Nixtify in release mode..."
  (cd "$REPO_ROOT" && cargo build --locked --release -p nixtify)
fi

install -Dm755 "$BIN_SRC" "$BIN_DIR/Nixtify"
install -Dm644 "$DESKTOP_SRC" "$APP_DIR/nixtify.desktop"
if [ -f "$ICON_SRC" ]; then
  install -Dm644 "$ICON_SRC" "$ICON_DIR/nixtify.png"
fi

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" 2>/dev/null || true
fi

echo "Installed binary:   $BIN_DIR/Nixtify"
echo "Installed launcher: $APP_DIR/nixtify.desktop"
echo "Installed icon:     $ICON_DIR/nixtify.png"

if [ "${1:-}" = "--desktop" ] && [ -d "$DESKTOP_DIR" ]; then
  install -Dm755 "$APP_DIR/nixtify.desktop" "$DESKTOP_DIR/Nixtify.desktop"
  if command -v gio >/dev/null 2>&1; then
    gio set "$DESKTOP_DIR/Nixtify.desktop" metadata::trusted true 2>/dev/null || true
  fi
  echo "Added Desktop shortcut: $DESKTOP_DIR/Nixtify.desktop"
fi
