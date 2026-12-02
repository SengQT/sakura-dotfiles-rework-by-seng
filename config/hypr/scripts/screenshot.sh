#!/usr/bin/env bash
# Screenshots: saved to ~/Pictures/Screenshots AND copied to the clipboard, then a
# notification with a preview. Click it (or "Annotate") to draw on it in satty;
# "Open folder" shows the file.
#   screenshot.sh snip     Super+Shift+S (like Windows) / Shift+Print:
#                          drag to select an area, or click a window to take just it
#   screenshot.sh full     Print         whole screen
#   screenshot.sh window   Ctrl+Print    the active window
dir="$(xdg-user-dir PICTURES 2>/dev/null || echo "$HOME/Pictures")/Screenshots"
mkdir -p "$dir"
file="$dir/Screenshot_$(date +%F_%H-%M-%S).png"

case "${1:-full}" in
    snip|area)
        # the windows you can see, so a click (instead of a drag) picks one; Esc = cancel
        geom=$(hyprctl -j monitors | python3 -c '
import json, subprocess, sys
shown = {m["activeWorkspace"]["id"] for m in json.load(sys.stdin)}
for c in json.loads(subprocess.run(["hyprctl", "-j", "clients"], capture_output=True, text=True).stdout):
    if c["workspace"].get("id") in shown and c["mapped"] and not c["hidden"]:
        print("%d,%d %dx%d" % (*c["at"], *c["size"]))' | slurp -d) || exit 0 ;;
    window) geom=$(hyprctl activewindow -j | python3 -c 'import json,sys
w=json.load(sys.stdin); print("%d,%d %dx%d" % (*w["at"], *w["size"]))' 2>/dev/null) || exit 1 ;;
    *)      geom="" ;;
esac
if [[ -n "$geom" ]]; then grim -g "$geom" "$file"; else grim "$file"; fi || exit 1
wl-copy --type image/png <"$file"

(
    act=$(notify-send -a "Screenshot" -i "$file" "Screenshot saved" \
        "Copied to clipboard · ${file/#$HOME/\~}" \
        --action=default=Annotate --action=edit=Annotate --action=folder="Open folder" --wait)
    case "$act" in
        default|edit)
            if command -v satty >/dev/null; then
                satty --filename "$file" --output-filename "$file" \
                      --copy-command wl-copy --early-exit --initial-tool arrow
            else
                xdg-open "$file"
            fi ;;
        folder) xdg-open "$dir" ;;
    esac
) >/dev/null 2>&1 &
disown
