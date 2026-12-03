#!/usr/bin/env bash
set -euo pipefail
if [[ -f .git ]]; then
    pointer="$(sed -n 's/^gitdir: //p' .git | tr -d '\r')"
    if [[ "$pointer" =~ ^[A-Za-z]:/ ]]; then
        export GIT_DIR="$(wslpath -u "$pointer")"
        export GIT_WORK_TREE="$PWD"
    fi
fi
common="$(git rev-parse --path-format=absolute --git-common-dir)"
dev_root="$(dirname -- "$common")/dev"
mkdir -p "$dev_root/linux" "$dev_root/component-lab/linux"
stage_dev() {
    local temporary
    temporary="$(mktemp "$(dirname -- "$2")/.current.XXXXXX")"
    install -m 755 "$1" "$temporary"
    mv -f -- "$temporary" "$2"
}
stage_dev "$1" "$dev_root/linux/noryx-uptime-tools-linux-x64.AppImage"
stage_dev "$2" "$dev_root/component-lab/linux/noryx-component-lab"
hash="$(sha256sum "$1" | cut -d ' ' -f 1)"
commit="$(git rev-parse HEAD)"
dirty=false
[[ -z "$(git status --porcelain)" ]] || dirty=true
printf '{"diagnostics":true,"version":"%s","sha256":"%s","built_utc":"%s","source_commit":"%s","working_tree_changes":%s}\n' "$3" "$hash" "$(date -u +%FT%TZ)" "$commit" "$dirty" > "$dev_root/linux-build.json"
printf 'Current Linux development app: %s/linux/noryx-uptime-tools-linux-x64.AppImage\n' "$dev_root"
