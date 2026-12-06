#!/usr/bin/env bash
# Keyboard language pill for waybar (custom/lang) + the Super+Space switch.
#   lang.sh          print the current language as waybar JSON: EN or 中
#   lang.sh toggle   switch English <-> Chinese (pinyin) and refresh the pill
# fcitx5-remote prints 2 while the Chinese input method is on, 1 for English, nothing if fcitx5 isn't running.
if [[ $1 == toggle ]]; then
    fcitx5-remote -t
    pkill -RTMIN+9 -x waybar
    exit 0
fi
case $(fcitx5-remote 2>/dev/null) in
    2) echo '{"text":"中","class":"zh","tooltip":"Chinese (Pinyin)\nSuper+Space: English\nRight-click: input settings"}' ;;
    1) echo '{"text":"EN","class":"en","tooltip":"English (US)\nSuper+Space: 中文\nRight-click: input settings"}' ;;
    *) echo '{"text":"EN","class":"off","tooltip":"English (US)\nChinese input (fcitx5) is not running"}' ;;
esac
