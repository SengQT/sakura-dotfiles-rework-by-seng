#!/usr/bin/env bash
# App launcher. wofi resolves CSS @import paths from its working directory,
# so start it from here or the theme colours (and background) don't load.
cd "$HOME/.config/wofi" || exit 1
exec wofi --show drun -D single_click=true --style drun.css "$@"
