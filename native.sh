#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p build
CARGO_PKG_VERSION=$(awk -F'"' '/^version = / {print $2;exit}' Cargo.toml)
test -n "$CARGO_PKG_VERSION"
grep -Fq "android:versionName=\"$CARGO_PKG_VERSION\"" android/AndroidManifest.xml
export CARGO_PKG_VERSION
rustc --target aarch64-linux-android --edition=2021 --crate-type cdylib \
  -C opt-level=s -C lto=fat -C panic=abort -C linker=rust-lld -C linker-flavor=ld.lld \
  -C link-arg=-z -C link-arg=max-page-size=16384 -C link-arg=-soname=libkabewe.so \
  -C link-arg=--no-undefined -C strip=symbols src/lib.rs -o build/libkabewe.so
