#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
MANIFEST="${1:-AndroidManifest.xml}"
OUTCORE="${2:-build/kabewe-engine-unsigned.apk}"
WORK=$(mktemp -d /tmp/kabewe-engine-build.XXXXXX)
trap 'rm -rf "$WORK"' EXIT
SDK="${SDK:-${ANDROID_HOME:-$HOME/tools/android-sdk}}"
BT="$SDK/build-tools/${BUILD_TOOLS:-35.0.0}"
if [[ -n "${JAVA_HOME:-}" ]]; then export PATH="$JAVA_HOME/bin:$PATH"; fi
AAPT2="$BT/aapt2"
ANDROID_JAR="$SDK/platforms/android-35/android.jar"
D8="$BT/lib/d8.jar"
ZIPALIGN="$BT/zipalign"
"$AAPT2" compile --dir res -o "$WORK/compiled.zip"
"$AAPT2" link -o "$WORK/base.apk" --manifest "$MANIFEST" -I "$ANDROID_JAR" --java "$WORK/gen" "$WORK/compiled.zip" >/dev/null
mkdir -p "$WORK/classes" "$WORK/dex"
mapfile -t SOURCES < <(find src "$WORK/gen" -name '*.java')
javac -source 11 -target 11 -encoding UTF-8 -cp "$ANDROID_JAR" -d "$WORK/classes" "${SOURCES[@]}" 2>"$WORK/javac.log" || { cat "$WORK/javac.log"; exit 1; }
java -cp "$D8" com.android.tools.r8.D8 --min-api 26 --lib "$ANDROID_JAR" --output "$WORK/dex" $(find "$WORK/classes" -name '*.class') 2>"$WORK/d8.log" || { cat "$WORK/d8.log"; exit 1; }
cp "$WORK/dex/classes.dex" "$WORK/classes.dex"
cp -r lib "$WORK/lib"
(cd "$WORK" && zip -q -r base.apk classes.dex lib)
"$ZIPALIGN" -f 4 "$WORK/base.apk" "$WORK/aligned.apk"
mkdir -p "$(dirname "$OUTCORE")"
cp "$WORK/aligned.apk" "$OUTCORE"
echo "built $OUTCORE"
