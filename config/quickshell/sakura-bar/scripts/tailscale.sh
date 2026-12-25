#!/usr/bin/env bash
case ${1-} in
    up) cmd=(tailscale up) ;;
    down) cmd=(tailscale down) ;;
    *)
        command -v tailscale >/dev/null || { echo missing; exit 0; }
        state=$(timeout 3 tailscale status --json --peers=false | sed -n 's/^ *"BackendState": "\(.*\)",$/\1/p')
        echo "${state:-Unavailable}"
        exit 0 ;;
esac
if ! out=$(timeout 20 "${cmd[@]}" 2>&1); then
    notify-send "Tailscale" "Couldn't turn it $([[ $1 == up ]] && echo on || echo off). ${out:-No answer after 20 seconds.}"
fi
