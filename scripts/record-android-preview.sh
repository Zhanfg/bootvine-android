#!/usr/bin/env bash
set -euo pipefail
mkdir -p recording-output
out=recording-output
adb root
adb wait-for-device
adb shell id | tee "$out/device.txt"
grep -q 'uid=0' "$out/device.txt"
adb shell getprop ro.build.version.sdk >> "$out/device.txt"
adb shell getprop ro.product.cpu.abi >> "$out/device.txt"
adb shell wm size 1440x3168
adb shell wm density 560
adb shell wm size >> "$out/device.txt"
adb shell wm density >> "$out/device.txt"
adb shell input keyevent 82
adb shell mkdir -p /data/local/tmp/bootvine-recording/module /data/local/tmp/bootvine-recording/fixture
adb push target/recording/module/. /data/local/tmp/bootvine-recording/module/
adb push fixtures/recording/. /data/local/tmp/bootvine-recording/fixture/
adb shell chmod 755 /data/local/tmp/bootvine-recording/module/bin/bootvine-android
adb shell screenrecord --size 720x1584 --bit-rate 8000000 --time-limit 30 /data/local/tmp/bootvine-recording/preview.mp4 > "$out/record.log" 2>&1 &
record_pid=$!
sleep 2
set +e
timeout 35s adb shell '/data/local/tmp/bootvine-recording/module/bin/bootvine-android --mode preview --module-dir /data/local/tmp/bootvine-recording/module --root-prefix /data/local/tmp/bootvine-recording/fixture' > "$out/renderer.log" 2>&1
preview_status=$?
wait "$record_pid"
record_status=$?
adb pull /data/local/tmp/bootvine-recording/preview.mp4 "$out/bootvine-android16-synthetic-replay.mp4"
pull_status=$?
set -e
cat "$out/renderer.log"
printf 'preview_status=%s\nrecord_status=%s\npull_status=%s\n' "$preview_status" "$record_status" "$pull_status" >> "$out/device.txt"
test "$preview_status" = 0
test "$pull_status" = 0
grep -E 'frames=[1-9][0-9]*' "$out/renderer.log"
ffprobe -v error -show_entries format=duration,size -of default=nw=1 "$out/bootvine-android16-synthetic-replay.mp4" | tee "$out/video.txt"
