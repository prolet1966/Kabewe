#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:${JAVA_HOME:-$HOME/tools/jdk21}/bin:$PATH" SDK="${SDK:-$HOME/tools/android-sdk}" JAVA_HOME="${JAVA_HOME:-$HOME/tools/jdk21}"
base=android
cargo test --offline --locked
cargo build --offline --release --locked
bash native.sh
stage=$(mktemp -d "$PWD/build/stage.XXXXXX")
trap 'rm -rf "$stage"' EXIT
cp -r "$base"/{res,bindings,bindings.sh,AndroidManifest.xml,build.sh} "$stage/"
mkdir -p "$stage/lib/arm64-v8a"
cp build/libkabewe.so "$stage/lib/arm64-v8a/"
(cd android; bash bindings.sh "$stage/abi")
sed 's/Framing/Reference/g' tests/reference/Framing.java > "$stage/Reference.java"
"$JAVA_HOME/bin/javac" --release 11 -cp "$stage/abi" -d "$stage/classes" tests/*.java "$stage/Reference.java"
for t in PanTest FramingTest Parity PolicyTest PixelsTest RetryTest StageTest; do
 "$JAVA_HOME/bin/java" -Xcheck:jni -Djava.library.path="$PWD/target/release" -cp "$stage/classes:$stage/abi" "app.kabewe.engine.$t"
done
apk=$PWD/build/Kabewe-3.0.3-unsigned.apk
bash "$stage/build.sh" AndroidManifest.xml "$apk"
unzip -p "$apk" lib/arm64-v8a/libkabewe.so |cmp - build/libkabewe.so
bt=$SDK/build-tools/35.0.0
"$bt/zipalign" -c -P 16 4 "$apk"
"$bt/aapt2" dump badging "$apk" > build/badging.txt
grep "^package: name='app.kabewe.engine' versionCode='30018' versionName='3.0.3'" build/badging.txt
unzip -p "$apk" classes.dex > "$stage/out.dex"
if grep -aq QaService "$stage/out.dex"; then exit 1; fi
sha256sum "$apk"
