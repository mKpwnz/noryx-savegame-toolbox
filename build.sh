#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
project_root="$PWD"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$project_root/target/cargo-linux"
mkdir -p target/linux dist
cargo fmt --all --check
cargo metadata --locked --format-version 1 --filter-platform x86_64-unknown-linux-gnu > target/linux/metadata.json
cargo run --manifest-path tools/notices/Cargo.toml --locked -- "$project_root" x86_64-unknown-linux-gnu "$project_root/target/linux/THIRD_PARTY_NOTICES.txt"
export NORYX_NOTICES_FILE="$project_root/target/linux/THIRD_PARTY_NOTICES.txt"
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo build -p noryx-uptime-tools --release --no-default-features --locked
cargo build -p noryx-component-lab --release --locked
binary="$CARGO_TARGET_DIR/release/noryx-uptime-tools"
"$binary" --verify-assets > target/linux/asset-verification.json
version="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
destination="dist/noryx-uptime-tools-$version-linux-appimage-x64"
mkdir -p "$destination" target/linux/release
bash packaging/linux/build-appimage.sh "$binary" "$project_root/$destination/noryx-uptime-tools-linux-x64.AppImage"
verify_delivery() (
    shopt -s nullglob dotglob
    entries=("$1"/*)
    [[ ${#entries[@]} -eq 1 && "${entries[0]}" == "$1/noryx-uptime-tools-linux-x64.AppImage" && -f "${entries[0]}" && ! -L "${entries[0]}" ]] || {
        printf '%s\n' 'Public delivery must contain only the Uptime Tools AppImage.' >&2
        exit 1
    }
)
verify_delivery "$destination"
cp target/linux/appimage-verification.json target/linux/public-appimage-verification.json
grep -q '"preview_tools": false' target/linux/public-appimage-verification.json
install -m 755 "$binary" target/linux/release/noryx-uptime-tools-linux-x64
install -m 755 "$destination/noryx-uptime-tools-linux-x64.AppImage" target/linux/release/noryx-uptime-tools-linux-x64.AppImage
install -m 755 "$CARGO_TARGET_DIR/release/noryx-component-lab" target/linux/release/noryx-component-lab
cargo build -p noryx-uptime-tools --release --features diagnostics --locked
mkdir -p target/linux/development
install -m 755 "$binary" target/linux/development/noryx-uptime-tools-linux-x64
development_image="$project_root/target/linux/development/noryx-uptime-tools-linux-x64.AppImage"
bash packaging/linux/build-appimage.sh "$binary" "$development_image"
cp target/linux/appimage-verification.json target/linux/development-asset-verification.json
grep -q '"preview_tools": true' target/linux/development-asset-verification.json
bash build-support/dev-output.sh "$development_image" "$CARGO_TARGET_DIR/release/noryx-component-lab" "$version"
sha256sum "$destination/noryx-uptime-tools-linux-x64.AppImage" > target/linux/SHA256SUMS.txt
printf 'Built Linux AppImage: %s/%s/noryx-uptime-tools-linux-x64.AppImage\n' "$project_root" "$destination"
mkdir -p target/update-test
rustfmt --edition 2024 --check tools/update-test.rs
rustc --edition 2024 -D warnings -O tools/update-test.rs -o target/update-test/noryx-uptime-tools-update-test
