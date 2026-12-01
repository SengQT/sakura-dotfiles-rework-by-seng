#!/usr/bin/env bash
# Toggle Bluetooth from the bar (right-click on the Bluetooth icon).
# Turning on also clears an rfkill soft-block, otherwise "power on" silently fails.
if bluetoothctl show | grep -q "Powered: yes"; then
    bluetoothctl power off
else
    rfkill unblock bluetooth
    sleep 1
    bluetoothctl power on || notify-send "Bluetooth" "Couldn't turn on Bluetooth — the adapter isn't responding."
fi
