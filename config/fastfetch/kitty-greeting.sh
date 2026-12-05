# fastfetch greeting for new kitty windows, with a random picture from ~/Pictures/fastfetch
# (no distro logo; no pictures -> text only). Load it from ~/.bashrc:
#   [ -f ~/.config/fastfetch/kitty-greeting.sh ] && . ~/.config/fastfetch/kitty-greeting.sh
if [ -n "$KITTY_WINDOW_ID" ]; then
  _ff_img=$(find ~/Pictures/fastfetch -maxdepth 1 -type f \( -iname '*.png' -o -iname '*.jpg' -o -iname '*.jpeg' -o -iname '*.webp' \) 2>/dev/null | shuf -n1)
  if [ -n "$_ff_img" ]; then
    # image height = number of info lines; width 2x, wider than the image so it gets stretched
    _ff_h=$(fastfetch --logo none --pipe true | wc -l)
    fastfetch --logo-type kitty --logo "$_ff_img" --logo-height "$_ff_h" --logo-width $((_ff_h * 2))
  else
    fastfetch --logo none
  fi
  unset _ff_img _ff_h
fi
