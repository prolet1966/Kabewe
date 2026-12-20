#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export JAVA_HOME=${JAVA_HOME:-$HOME/tools/jdk21}
export PATH="$JAVA_HOME/bin:$PATH"
bt=${SDK:-$HOME/tools/android-sdk}/build-tools/35.0.0
keys=${KABEWE_KEYS:-$HOME/.local/share/kabewe/qa-30007}
apk=build/Kabewe-3.0.2-arm64.apk
"$bt/apksigner" sign --ks "$keys/qa.p12" --ks-key-alias qa --ks-pass "file:$keys/qapass" --v2-signing-enabled true --v3-signing-enabled true --v4-signing-enabled false --out "$apk" build/Kabewe-3.0.2-unsigned.apk
"$bt/apksigner" verify --verbose --print-certs "$apk" > reports/signature.txt
grep -F 'certificate SHA-256 digest: ce5a4c4349e766a475f5c754242ee6f87c2b81c2f326da1afe6eb2c2444956ae' reports/signature.txt
grep -E 'Verified using v[23] scheme.*true' reports/signature.txt | grep -c true | grep -x 2
"$bt/zipalign" -c -P 16 4 "$apk"
"$bt/aapt2" dump badging "$apk" >reports/package.txt
grep "^package: name='app.kabewe.engine' versionCode='30014' versionName='3.0.2'" reports/package.txt
unzip -p "$apk" lib/arm64-v8a/libkabewe.so|cmp - build/libkabewe.so
sha256sum "$apk" |tee reports/sha256.txt
