#!/usr/bin/env bash
state() {
    case $(timeout 3 systemctl show -p LoadState,ActiveState --value gpu-cool.service nvidia-powerd.service | xargs) in
        "not-found "*) echo missing ;;
        "loaded active "*) echo off ;;
        "loaded inactive loaded active") echo on ;;
        *) echo failed ;;
    esac
}
case ${1-} in
    on) unit=nvidia-powerd.service ;;
    off) unit=gpu-cool.service ;;
    *) state; exit 0 ;;
esac
out=$(sudo -n /usr/bin/systemctl start "$unit" 2>&1)
actual=$(state)
[[ $actual == "$1" ]] && exit 0
case $actual in
    failed) now="The cooling limit may not be active." ;;
    *) now="It is still $actual." ;;
esac
notify-send "GPU boost" "Couldn't turn it $1. $now${out:+ $out}"
exit 1
