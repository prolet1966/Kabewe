#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p build
rustc --target aarch64-linux-android --edition=2021 --crate-type cdylib \
  -C opt-level=s -C lto=fat -C panic=abort -C linker=rust-lld -C linker-flavor=ld.lld \
  -C link-arg=-z -C link-arg=max-page-size=16384 -C link-arg=-soname=libkabewe.so \
  -C link-arg=--no-undefined -C strip=symbols src/lib.rs -o build/libkabewe.so
