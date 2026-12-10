#!/usr/bin/env bash
# One line for the bar: kind|name|signal%   (kind: wifi, eth, off). Wi-Fi is asked from iwd.
for d in /sys/class/net/*; do
    n=${d##*/}
    [[ -d $d/wireless && $(<"$d/operstate") == up ]] || continue
    ssid=$(iwctl station "$n" show 2>/dev/null | sed 's/\x1b\[[0-9;]*m//g' | awk -F'  +' '/Connected network/ {print $3}')
    q=$(awk -v n="$n:" '$1 == n {print int($3 * 100 / 70)}' /proc/net/wireless)
    echo "wifi|$ssid|${q:-0}"; exit 0
done
for d in /sys/class/net/*; do
    n=${d##*/}
    [[ $n == lo || $n == tailscale* || -d $d/wireless || ! -e $d/device ]] && continue
    [[ $(<"$d/operstate") == up ]] && { echo "eth|$n|0"; exit 0; }
done
echo "off||0"
