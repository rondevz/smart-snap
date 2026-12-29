# Shared per-user installation paths. Source from install.sh or uninstall.sh.
if (( EUID == 0 )); then
    echo "Run as your desktop user, without sudo." >&2
    exit 1
fi
app_id=io.github.rondevz.SmartSnap
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
bin="$HOME/.local/bin/smart-snap"
desktop="$data/applications/$app_id.desktop"
icon="$data/icons/hicolor/scalable/apps/$app_id.svg"
backup="${XDG_CONFIG_HOME:-"$HOME/.config"}/smart-snap/shortcut.backup"
marker="X-SmartSnap-Managed=true"
refresh_menu() {
    touch "$data/icons/hicolor" "$data/applications"
    if command -v update-desktop-database >/dev/null; then
        update-desktop-database "$data/applications" || echo "Menu cache refresh failed." >&2
    fi
}
