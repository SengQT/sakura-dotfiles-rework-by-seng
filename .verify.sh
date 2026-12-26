set -euo pipefail

git ls-files -co --exclude-standard | while IFS= read -r file; do
  [ -f "$file" ] || continue
  case $file in
    *.lua) luac -p "$file" ;;
    *.py) python3 -I -c 'import ast, sys; ast.parse(open(sys.argv[1]).read())' "$file" ;;
    *) if head -c 64 "$file" | head -n 1 | grep -aqE '^#!.*\b(ba)?sh\b'; then bash -n "$file"; fi ;;
  esac
done

system/test-login-looks
system/test-theme-contrast
system/test-optional-steps
system/test-gpu-boost
lua system/test-window-keys.lua config/hypr/hyprland.lua

checks=()
for app in config/*/rust/app; do
  (
    cd "$app"
    cargo fmt --check
    cargo clippy --locked --quiet -- -D warnings
    cargo test --locked --quiet
  ) &
  checks+=($!)
done
for check in "${checks[@]}"; do wait "$check"; done
