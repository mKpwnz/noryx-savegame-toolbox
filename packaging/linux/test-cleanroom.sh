#!/usr/bin/env bash
set -euo pipefail
if [[ ${1:-} == --inside ]]; then
    root="${2:?Missing cleanroom}"
    mount --make-rprivate /
    mount -t proc proc "$root/proc"
    chroot "$root" /bin/sh -c 'if /raw-elf --verify-assets > /tmp/raw.stdout 2> /tmp/raw.stderr; then echo "Raw ELF unexpectedly works in minimal system" >&2; exit 1; fi; /Tools.AppImage --appimage-extract-and-run --verify-assets'
    exit
fi
cd -- "$(dirname -- "$0")/../.."
project_root="$PWD"
image="${1:?Pass AppImage}"
root="$(mktemp -d "$project_root/target/linux/cleanroom.XXXXXX")"
mkdir -p "$root/bin" "$root/usr/bin" "$root/lib/x86_64-linux-gnu" "$root/lib64" "$root/tmp" "$root/proc" "$root/dev"
install -m 755 "$image" "$root/Tools.AppImage"
install -m 755 target/linux/release/noryx-uptime-tools-linux-x64 "$root/raw-elf"
install -m 755 /bin/dash "$root/bin/sh"
install -m 755 /usr/bin/dirname /usr/bin/readlink "$root/usr/bin/"
for library in libc.so.6 libm.so.6 libdl.so.2 libpthread.so.0 librt.so.1 libgcc_s.so.1; do
    install -m 755 "/lib/x86_64-linux-gnu/$library" "$root/lib/x86_64-linux-gnu/$library"
done
install -m 755 /lib64/ld-linux-x86-64.so.2 "$root/lib64/ld-linux-x86-64.so.2"
: > "$root/dev/null"
unshare -Ur -m -p -f -- bash "$project_root/packaging/linux/test-cleanroom.sh" --inside "$root" > "$root/result.json"
grep -q '"launcher_environment_restored": true' "$root/result.json"
cat "$root/result.json"
printf 'Cleanroom (C runtime only, no host desktop libraries): %s\n' "$root"
cat "$root/tmp/raw.stderr"
