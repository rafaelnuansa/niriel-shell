#!/bin/sh
# Emits waybar JSON: landscape battery glyph (bolt variant while charging), percent, class = state, tooltip with charge limit.
b=$(ls -d /sys/class/power_supply/BAT* 2>/dev/null | head -1)
[ -n "$b" ] || exit 0
cap=$(cat "$b/capacity"); st=$(cat "$b/status")
lim=$(cat "$b/charge_control_end_threshold" 2>/dev/null || echo 100)
i=$(( (cap + 5) / 10 + 1 ))
case "$st" in
  Charging|Full|"Not charging") set -- 󰢟 󰢜 󰂆 󰂇 󰂈 󰢝 󰂉 󰢞 󰂊 󰂋 󰂅 ;;
  *)             set -- 󰂎 󰁺 󰁻 󰁼 󰁽 󰁾 󰁿 󰂀 󰂁 󰂂 󰁹 ;;
esac
shift $((i - 1)); icon=$1
state=normal
case "$st" in Charging|Full|"Not charging") state=charging ;; *) [ "$cap" -le 30 ] && state=low; [ "$cap" -le 15 ] && state=critical ;; esac
printf '{"text":"%s %s%%","tooltip":"%s · %s%%\\nCharge limit: %s%%","class":["%s"]}\n' "$icon" "$cap" "$st" "$cap" "$lim" "$state"
