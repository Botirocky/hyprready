#!/usr/bin/env bash
hyprctl -j binds | jq -r '
  def mods: . as $m
    | [[64, "Super"], [4, "Ctrl"], [8, "Alt"], [1, "Shift"]]
    | map(select((($m / .[0]) | floor) % 2 == 1) | .[1]);
  def name: if .keycode > 9 and .keycode < 20 then ((.keycode - 9) % 10 | tostring)
    else (.key | sub("^XF86"; "") | sub("^mouse:272$"; "Left click") | sub("^mouse:273$"; "Right click")
      | sub("^mouse_down$"; "Scroll down") | sub("^mouse_up$"; "Scroll up")) end;
  .[] | select(.description != "")
  | "\((.modmask | mods) + [name] | join(" + "))\t\(.description)"' |
    awk -F '\t' '{ printf "%-28s %s\n", $1, $2 }' |
    rofi -dmenu -i -p Shortcuts -theme-str 'element { children: [ element-text ]; }' >/dev/null
