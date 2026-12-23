# code / cursor / antigravity shortcuts: no args opens the current folder, or an empty window when in ~
# Load it from ~/.bashrc:
#   [ -f ~/.config/bash/editors.sh ] && . ~/.config/bash/editors.sh
# The terminal closes once the editor opens; it stays open on failure, with flags (--version, --wait), or in an editor's own terminal
_editor() {
  local bin=$1 stay=; shift
  [[ $TERM_PROGRAM = vscode || " $*" = *" -"* ]] && stay=1
  # in ~, --new-window stops the editor from reopening the last folder
  if [ $# -eq 0 ]; then if [ "$PWD" = "$HOME" ]; then set -- --new-window; else set -- .; fi; fi
  # antigravity's /usr/bin link is the raw Electron binary, so detach it to keep the terminal free
  if [ "$bin" = antigravity ] && [ -x /usr/bin/antigravity ]; then setsid -f /usr/bin/antigravity "$@" >/dev/null 2>&1; else command "$bin" "$@"; fi || return
  [ -n "$stay" ] || exit 0
}
code()        { _editor code "$@"; }
cursor()      { _editor cursor "$@"; }
antigravity() { _editor antigravity "$@"; }
