#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
project_root="$PWD"
[[ $# -le 1 ]] || { printf 'Usage: bash build-macos.sh [arm64|x64]\n' >&2; exit 2; }
architecture="${1:-arm64}"
case "$architecture" in
    arm64)
        target=aarch64-apple-darwin
        macho_architecture=arm64
        linker_variable=CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER
        ;;
    x64)
        target=x86_64-apple-darwin
        macho_architecture=x86_64
        linker_variable=CARGO_TARGET_X86_64_APPLE_DARWIN_LINKER
        ;;
    *) printf 'Usage: bash build-macos.sh [arm64|x64]\n' >&2; exit 2 ;;
esac
[[ "$(uname -s)" == Darwin ]] || { printf 'Run this build on macOS with full Xcode.\n' >&2; exit 2; }
for tool in cargo rustc rustup jq xcrun iconutil codesign ditto plutil lipo otool; do
    command -v "$tool" >/dev/null || { printf 'Missing build tool: %s\n' "$tool" >&2; exit 2; }
done
xcrun --find metal
xcrun --find metallib
host="$(rustc -vV | sed -n 's/^host: //p')"
case "$host" in
    aarch64-apple-darwin|x86_64-apple-darwin) ;;
    *) printf 'A macOS Apple Silicon or Intel host is required: %s\n' "$host" >&2; exit 2 ;;
esac
rustup target list --installed | grep -Fx "$target" >/dev/null || {
    printf 'Missing Rust target. Install with: rustup target add %s\n' "$target" >&2
    exit 2
}
SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
export SDKROOT
[[ -d "$SDKROOT" ]] || { printf 'The macOS SDK directory is unavailable.\n' >&2; exit 2; }
linker="$(xcrun --sdk macosx --find clang)"
export "$linker_variable=$linker"
export CARGO_TARGET_DIR="$project_root/target/cargo-macos-$architecture"
export MACOSX_DEPLOYMENT_TARGET=14.0
output="$project_root/target/macos/$architecture"
mkdir -p "$output" dist
xcrun swift -framework CoreGraphics build-support/macos-graphics.swift > "$output/graphics-capabilities.json"
cat "$output/graphics-capabilities.json"
cargo fmt --all --check
cargo metadata --locked --format-version 1 --no-deps > "$output/workspace.json"
version="$(jq -er '.packages[] | select(.name == "noryx-uptime-tools") | .version' "$output/workspace.json")"
package_id="$(jq -er '.packages[] | select(.name == "noryx-uptime-tools") | .id' "$output/workspace.json")"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { printf 'Expected a stable patch version.\n' >&2; exit 2; }
cargo run --manifest-path tools/notices/Cargo.toml --locked --target "$host" -- "$project_root" "$target" "$output/THIRD_PARTY_NOTICES.txt"
export NORYX_NOTICES_FILE="$output/THIRD_PARTY_NOTICES.txt"
cargo clippy -p noryx-uptime-tools --target "$target" --all-targets --no-default-features --locked -- -D warnings
cargo test -p noryx-uptime-tools --target "$host" --no-default-features --locked
cargo build -p noryx-uptime-tools --target "$target" --release --no-default-features --locked --message-format json-render-diagnostics > "$output/build.jsonl"
binary="$CARGO_TARGET_DIR/$target/release/noryx-uptime-tools"
[[ "$(lipo -archs "$binary")" == "$macho_architecture" ]] || { printf 'Expected a %s-only macOS executable.\n' "$macho_architecture" >&2; exit 2; }
otool -L "$binary" > "$output/linked-libraries.txt"
otool -l "$binary" > "$output/macho-load-commands.txt"
if [[ "$host" == "$target" ]]; then
    "$binary" --verify-assets > "$output/asset-verification.json"
    jq -e --arg version "$version" '.platform == "macos" and .version == $version and .embedded_notices and (.preview_tools == false)' "$output/asset-verification.json" >/dev/null
else
    jq -n --arg host "$host" --arg target "$target" --arg version "$version" --arg architecture "$architecture" \
        '{host:$host,target:$target,version:$version,architecture:$architecture,runtime_verified:false,reason:"The delivery architecture differs from the native host"}' > "$output/cross-verification.json"
fi
icon_source="$(jq -s -er --arg id "$package_id" '[.[] | select(.reason == "build-script-executed" and .package_id == $id) | .out_dir] | unique | if length == 1 then .[0] else error("Expected one Tools build-script output") end' "$output/build.jsonl")"
bundle="$output/NORYX Uptime Tools.app"
[[ ! -L "$bundle" ]] || { printf 'App bundle must not be a symlink.\n' >&2; exit 2; }
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources" "$output/Noryx.iconset"
install -m 755 "$binary" "$bundle/Contents/MacOS/noryx-uptime-tools"
for size in 16 32 128 256 512; do
    install -m 644 "$icon_source/noryx-$size.png" "$output/Noryx.iconset/icon_${size}x${size}.png"
    doubled=$((size * 2))
    install -m 644 "$icon_source/noryx-$doubled.png" "$output/Noryx.iconset/icon_${size}x${size}@2x.png"
done
iconutil --convert icns --output "$bundle/Contents/Resources/Noryx.icns" "$output/Noryx.iconset"
cat > "$bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
    <key>CFBundleIdentifier</key><string>com.noryx.uptime-tools</string>
    <key>CFBundleName</key><string>NORYX Uptime Tools</string>
    <key>CFBundleDisplayName</key><string>NORYX | Uptime Tools</string>
    <key>CFBundleExecutable</key><string>noryx-uptime-tools</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleIconFile</key><string>Noryx.icns</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSPrincipalClass</key><string>NSApplication</string>
</dict></plist>
PLIST
plutil -lint "$bundle/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$bundle"
codesign --verify --deep --strict --verbose=2 "$bundle"
[[ "$(lipo -archs "$bundle/Contents/MacOS/noryx-uptime-tools")" == "$macho_architecture" ]] || { printf 'Bundle executable architecture mismatch.\n' >&2; exit 2; }
if [[ "$host" == "$target" ]]; then
    "$bundle/Contents/MacOS/noryx-uptime-tools" --verify-assets > "$output/bundle-verification.json"
    jq -e --arg version "$version" '.platform == "macos" and .version == $version and .embedded_notices and (.preview_tools == false)' "$output/bundle-verification.json" >/dev/null
fi
delivery="$project_root/dist/noryx-uptime-tools-$version-macos-$architecture"
mkdir -p "$delivery"
archive="$delivery/noryx-uptime-tools-macos-$architecture.zip"
ditto -c -k --sequesterRsrc --keepParent "$bundle" "$archive"
shopt -s nullglob dotglob
entries=("$delivery"/*)
[[ ${#entries[@]} -eq 1 && "${entries[0]}" == "$archive" && -f "$archive" && ! -L "$archive" ]] || { printf 'macOS delivery must contain only the Tools app archive.\n' >&2; exit 2; }
shasum -a 256 "$archive" > "$output/SHA256SUMS.txt"
printf 'Built macOS candidate: %s\nHost: %s | Target: %s\nAd-hoc signed; Apple notarization and native GUI/game validation are still required.\n' "$archive" "$host" "$target"
