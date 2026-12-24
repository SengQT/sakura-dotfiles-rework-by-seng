# fastfetch greeting for new kitty windows, with a random picture from ~/Pictures/fastfetch
# (no distro logo; no pictures -> text only). Load it from ~/.bashrc:
#   [ -f ~/.config/fastfetch/kitty-greeting.sh ] && . ~/.config/fastfetch/kitty-greeting.sh
if [ -n "$KITTY_WINDOW_ID" ] && [ "$TERM_PROGRAM" != vscode ]; then
  _ff_img=$(find ~/Pictures/fastfetch -maxdepth 1 -type f \( -iname '*.png' -o -iname '*.jpg' -o -iname '*.jpeg' -o -iname '*.webp' \) 2>/dev/null | shuf -n1)

  _ff_greet() {
    if [ -n "$_ff_img" ]; then
      # image height = number of info lines; width 2x, wider than the image so it gets stretched
      local h
      h=$(fastfetch --logo none --pipe true | wc -l)
      fastfetch --logo-type kitty --logo "$_ff_img" --logo-height "$h" --logo-width $((h * 2))
    else
      fastfetch --logo none
    fi
    _ff_size=$(stty size 2>/dev/null)
  }

  # Kitty can't re-wrap a picture with the text when the window resizes (e.g. tiling
  # opens an editor next to it), so redraw the greeting at the new size. Only while the
  # screen holds nothing but the greeting and editor launches, so no output gets wiped.
  _ff_fresh=1
  _ff_check() {
    local n cmd
    read -r n cmd <<<"$(HISTTIMEFORMAT= history 1)"
    if [ -z "$n" ]; then _ff_fresh=; return; fi        # no history: can't tell, stay safe
    if [ -z "${_ff_hn+x}" ]; then _ff_hn=$n; return; fi # first prompt: last line is from the history file
    [ "$n" = "$_ff_hn" ] && return
    _ff_hn=$n
    case ${cmd%% *} in code | cursor | antigravity) ;; *) _ff_fresh= ;; esac
  }
  _ff_redraw() {
    _ff_check # a command that just ended counts before its pending resize does
    [ -n "$_ff_fresh" ] || return
    local s
    s=$(stty size 2>/dev/null)
    sleep 0.15 # tiling animates: wait for the size to settle
    [ -n "$s" ] && [ "$s" = "$(stty size 2>/dev/null)" ] && [ "$s" != "$_ff_size" ] || return
    printf '\e_Ga=d\e\\\e[H\e[2J\e[3J' # delete pictures, clear screen and scrollback
    _ff_greet
    printf '%s' "${PS1@P}"
  }

  _ff_greet
  PROMPT_COMMAND+=(_ff_check)
  trap _ff_redraw WINCH
fi
