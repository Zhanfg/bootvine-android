# Bring-up gate
Target OnePlus 13 / SM8750. Public Android 16 branch references (not Android 17 firmware):
- https://github.com/OnePlusOSS/android_kernel_common_oneplus_sm8750 — e1b346b6b4f4096eb342ae3684838a942fd6f6c4
- https://github.com/OnePlusOSS/android_kernel_oneplus_sm8750 — 6028f47faddaa27700f8dd3a1d83906ea8f27170
- https://github.com/OnePlusOSS/android_kernel_modules_and_devicetree_oneplus_sm8750
- https://github.com/OnePlusOSS/kernel_manifest/tree/oneplus/sm8750

Kernel sources do not establish userspace init ordering or private SurfaceComposer ABI.
AOSP reference: https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/cmds/bootanimation/
KSU mounting: https://kernelsu.org/guide/module.html

1. Collect read-only device probe; identify the actual init service and executable.
2. Obtain matching vendor firmware metadata and ELF dependencies, without publishing firmware blobs.
3. Build native renderer in matching platform tree; verify ELF, symbols, SELinux labels.
4. Establish mount-before-exec on cold boot with diagnostic-only instrumentation.
5. Test real replacement on a recoverable device with a known stock recovery path, no permissive mode.
6. Validate normal exit, surface cleanup, repeated cold boots, OTA mismatch, module disable and safe mode.

The current renderer is single-primary-display experimental code. The Rust library is not linked into the renderer yet. Shutdown continues using the existing AOSP path. The probe is not a module and does not change mounts.
