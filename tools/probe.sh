#!/system/bin/sh
# Read-only post-boot discovery. No changes, no full logs.
set -u
echo '=== platform ==='
for key in ro.product.device ro.product.model ro.build.version.sdk ro.build.version.release ro.product.cpu.abi init.svc.bootanim init.svc.surfaceflinger init.svc.zygote init.svc.zygote_secondary sys.boot_completed service.bootanim.exit; do
  printf '%s=%s\n' "$key" "$(getprop "$key")"
done
uname -r
getenforce 2>/dev/null || :
echo '=== init definitions ==='
for dir in /system/etc/init /system_ext/etc/init /product/etc/init /vendor/etc/init /odm/etc/init; do
  [ -d "$dir" ] || continue
  grep -nE '^[[:space:]]*service[[:space:]]+[^[:space:]]*bootanim|^[[:space:]]*start[[:space:]]+[^[:space:]]*bootanim' "$dir"/*.rc 2>/dev/null || :
done
echo '=== executable ==='
for path in /system/bin/bootanimation /system_ext/bin/bootanimation /vendor/bin/bootanimation /product/bin/bootanimation; do
  [ -e "$path" ] || continue
  ls -lZ "$path"
  sha256sum "$path"
done
echo '=== mount evidence (post-boot only) ==='
grep -E ' /system(/bin/bootanimation)? | /system_ext | /vendor | /product ' /proc/1/mountinfo | cut -d ' ' -f 3-6
echo '=== done ==='
