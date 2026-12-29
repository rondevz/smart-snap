#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
source packaging/paths.sh
if ! grep -Fxq "$marker" "$desktop" 2>/dev/null; then
    echo "No managed Smart Snap installation found."
    exit 0
fi
if [[ ! -f "$backup" ]] && gsettings get org.gnome.settings-daemon.plugins.media-keys custom-keybindings | grep -Fq '/custom-keybindings/smart-snap/'; then
    echo "Shortcut backup missing. Check GNOME keyboard settings before removal." >&2
    exit 1
fi
"$bin" shortcut disable
rm -f -- "$desktop" "$icon" "$bin"
refresh_menu
echo "Smart Snap removed. Your project files have been preserved."
