#!/usr/bin/env bash
choice="$(printf 'Lock\nSuspend\nLog out\nRestart\nShut down\n' |
    rofi -dmenu -i -p Power -l 5 -theme-str 'element { children: [ element-text ]; }')"
case "$choice" in
    Lock) loginctl lock-session ;;
    Suspend) systemctl suspend ;;
    'Log out') hyprctl dispatch 'hl.dsp.exit()' ;;
    Restart) systemctl reboot ;;
    'Shut down') systemctl poweroff ;;
esac
