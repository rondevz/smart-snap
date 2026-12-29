#!/usr/bin/env bash
# Exercise installation without access to the user's live GNOME settings.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
export CARGO_HOME=${CARGO_HOME:-"$HOME/.cargo"} RUSTUP_HOME=${RUSTUP_HOME:-"$HOME/.rustup"}
export HOME="$sandbox/Test User"
export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share"
export GSETTINGS_BACKEND=keyfile XDG_SESSION_TYPE=x11 DISPLAY=:999
unset WAYLAND_DISPLAY DBUS_SESSION_BUS_ADDRESS
source packaging/paths.sh
schema=org.gnome.settings-daemon.plugins.media-keys
custom="$schema.custom-keybinding:/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/smart-snap/"
key=(org.gnome.shell.keybindings show-screenshot-ui)
mkdir -p "$XDG_CONFIG_HOME"
gsettings set "${key[@]}" "['Print', '<Super>F10']"
initial=$(gsettings get "${key[@]}")
cargo build --locked --release --target-dir target --jobs 2
target/release/smart-snap shortcut enable
./install.sh
test -x "$bin"
test -s "$icon"
desktop-file-validate "$desktop"
gsettings get "$custom" command | grep -F "$bin"
cp "$backup" "$sandbox/original"
./install.sh
cmp "$backup" "$sandbox/original"
gsettings set "$custom" binding F11
if ./uninstall.sh; then exit 1; fi
test -x "$bin"
test -s "$backup"
gsettings set "$custom" binding Print
./uninstall.sh
test "$(gsettings get "${key[@]}")" = "$initial"
for path in "$bin" "$desktop" "$icon" "$backup"; do test ! -e "$path"; done
./install.sh
./uninstall.sh
test "$(gsettings get "${key[@]}")" = "$initial"
echo "Installation, migration, update, conflict and restoration checks passed."
