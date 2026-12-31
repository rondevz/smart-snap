#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
source packaging/paths.sh
if ! grep -Fxq "$marker" "$desktop" 2>/dev/null; then
    for path in "$bin" "$desktop" "$icon"; do
        if [[ -e "$path" || -L "$path" ]]; then
            echo "Refusing to replace an unmanaged file: $path" >&2
            exit 1
        fi
    done
fi

cargo build --locked --release --target-dir target --jobs "${CARGO_BUILD_JOBS:-2}"
mkdir -p "$(dirname "$bin")" "$(dirname "$desktop")" "$(dirname "$icon")"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
# Desktop entry arguments have both Exec-level and key-file escaping.
python3 - "$bin" "$app_id" "$marker" >"$stage/$app_id.desktop" <<'PY'
import sys
path, app_id, marker = sys.argv[1:]
if any(c in path for c in '\r\n'):
    sys.exit('Unsupported newline in executable path')
arg = ''.join(('\\' if c in '\\"$`' else '') + c for c in path)
arg = arg.replace('\\', '\\\\').replace('%', '%%')
print(f'''[Desktop Entry]
Type=Application
Name=Smart Snap
Comment=Capture and annotate a screen region
Exec="{arg}" capture
Icon={app_id}
Terminal=false
Categories=Graphics;
Keywords=Screenshot;Capture;Annotate;
StartupNotify=false
{marker}''')
PY
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$stage/$app_id.desktop"
fi

# Replace each file by rename so running clipboard owners keep their executable.
targets=("$bin" "$icon" "$desktop")
sources=(target/release/smart-snap packaging/smart-snap.svg "$stage/$app_id.desktop")
modes=(755 644 644)
count=0
rollback() {
    for ((i=count-1; i>=0; i--)); do
        if [[ -f "$stage/$i" ]]; then
            mv -f -- "$stage/$i" "${targets[i]}"
        else
            rm -f -- "${targets[i]}"
        fi
    done
}
trap rollback ERR
for i in "${!targets[@]}"; do
    dest=${targets[i]}
    if [[ -f "$dest" ]]; then cp -p -- "$dest" "$stage/$i"; fi
    tmp=$(mktemp "$dest.XXXXXXXX")
    install -m "${modes[i]}" "${sources[i]}" "$tmp"
    mv -fT -- "$tmp" "$dest"
    count=$((i+1))
done
"$bin" shortcut enable
trap - ERR
refresh_menu
echo "Smart Snap installed at $bin. Use Print Screen for Studio or Shift+Print Screen to capture one monitor."
