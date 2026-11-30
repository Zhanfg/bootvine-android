# Bootvine Android

Experimental native Android boot animation replacement for KernelSU. First target: OnePlus 13 (SM8750), ColorOS 17 / OxygenOS. No boot image changes, no SELinux permissive mode.

## Current status
- Read-only device probe, stage model, and experimental AOSP native renderer.
- No flashable replacement until the exact firmware ABI, SELinux context and pre-exec mount timing are verified.
- Native renderer is injected into AOSP BootAnimation, retaining the stock service lifecycle. It does not overlay the OEM animation.
- The display shows observed properties, not an invented percent or inferred completion time.
- Upstream Bootvine is inspiration; no upstream code vendored yet.

## Build
`cargo test` tests the stage model. `python3 -m unittest discover -s tests` tests the source integration.
For an appropriate AOSP platform checkout, run `python3 tools/integrate.py /path/to/frameworks/base/cmds/bootanimation`, then build `m bootanimation` in that platform tree. This is an experimental source integration, not a generic NDK build.

## Device probe
Run `adb push tools/probe.sh /data/local/tmp/bootvine-probe.sh` and `adb shell su -c 'sh /data/local/tmp/bootvine-probe.sh'`. Inspect output before sharing. No logs, serial, build fingerprint or user data collected. Probe after boot does not establish pre-exec timing.

See [bring-up](docs/bringup.md). GPL-3.0-or-later for original project code; AOSP files retain their own Apache-2.0 notices.
