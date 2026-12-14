#!/usr/bin/env bash
# Measure release installations on a single portrait 1080 x 2400 Pixel 7 emulator.
set -euo pipefail
serial=${1:?Supply the emulator serial}
output=${2:?Supply the output directory}
shift 2
case "$serial" in emulator-*) ;; *) echo "Use an emulator for this benchmark" >&2; exit 2;; esac
device() { adb -s "$serial" "$@"; }
config="$(dirname "$0")/scroll.cfg"
mkdir -p "$output"
[[ "$(device shell wm size | tr -d '\r')" == "Physical size: 1080x2400" ]] || exit 2
[[ "$(device shell wm density | tr -d '\r')" == "Physical density: 420" ]] || exit 2
# Keep the start of each drag away from avatars, stars and the compose button.
case "${GESTURE:-drag}" in
    drag) cycle='input swipe 470 1770 470 645 620; sleep 0.42; input swipe 470 645 470 1770 620; sleep 0.42' ;;
    fling) cycle='input swipe 470 1550 470 1010 110; sleep 1.45; input swipe 470 1010 470 1550 110; sleep 1.45' ;;
    *) echo "Set GESTURE to drag or fling" >&2; exit 2 ;;
esac
if [[ $# -eq 0 ]]; then set -- compose day day compose; fi
for trial in "$@"; do
    case "$trial" in
        compose) component=com.example.reply/.ui.MainActivity ;;
        day) component=dev.daybrite.reply/dev.daybrite.day.bridge.DayActivity ;;
        *) exit 2 ;;
    esac
    pkg=${component%%/*}
    if device shell dumpsys package "$pkg" | grep -E '^ *pkgFlags=.*DEBUGGABLE' > /dev/null; then
        echo "Install a release build of $pkg before profiling" >&2
        exit 2
    fi
    prefix="$output/$trial-$(date +%s)"
    echo "Running $prefix on $serial"
    device shell am start -W -S -n "$component" > "$prefix.start"
    sleep 2
    device shell dumpsys window | grep 'mCurrentFocus=' | grep -F "$pkg" > "$prefix.focus"
    device shell "$cycle"
    sleep 1
    device exec-out screencap -p > "$prefix.before.png"
    device shell dumpsys gfxinfo "$pkg" reset > /dev/null
    dest="/data/misc/perfetto-traces/reply-$$-$(date +%s).perfetto-trace"
    device shell perfetto --background-wait --txt -c - -o "$dest" < "$config"
    device shell "$cycle; $cycle"
    sleep 1
    device shell dumpsys gfxinfo "$pkg" framestats > "$prefix.frames"
    device exec-out screencap -p > "$prefix.after.png"
    if [[ "${GESTURE:-drag}" == fling ]]; then sleep 2; else sleep 5; fi
    device pull "$dest" "$prefix.perfetto-trace"
    if [[ -s "$prefix.perfetto-trace" ]]; then
        device shell rm "$dest"
    fi
    grep -m 7 -E '^(Total frames|Janky frames:|[0-9]+th percentile|Number Slow UI)' "$prefix.frames"
done
