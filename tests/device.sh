#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export JAVA_HOME=${JAVA_HOME:-$HOME/tools/jdk21} SDK=${SDK:-$HOME/tools/android-sdk}
export PATH="$JAVA_HOME/bin:$PATH"
bt="$SDK/build-tools/35.0.0"
jar="$SDK/platforms/android-35/android.jar"
apk=build/Kabewe-3.0.2-arm64.apk
sha256sum -c reports/sha256.txt
work=$(mktemp -d)
remote=
cleanup() {
 if [[ "$remote" =~ ^/data/local/tmp/kw30014\.[A-Za-z0-9]+$ ]]; then
  adb shell "cd '$remote' && rm -f classes.dex main.apk libkabewe.so integrity.csv && cd .. && rmdir '$remote'" || true
 fi
 rm -rf "$work"
}
trap cleanup EXIT
mkdir "$work/dex" "$work/classes"
"$bt/aapt2" compile --dir android/res -o "$work/res.zip"
"$bt/aapt2" link -o "$work/res.apk" --manifest android/AndroidManifest.xml -I "$jar" --java "$work/gen" "$work/res.zip"
find android/src "$work/gen" -name '*.java' ! -name QaService.java > "$work/source"
javac --release 11 -cp "$jar" -d "$work/classes" @"$work/source" tests/device/*.java
"$bt/d8" --min-api 26 --lib "$jar" --classpath "$work/classes" --output "$work/dex" "$work/classes/app/kabewe/engine/"*Probe*.class
awk 'BEGIN{print "slot,in_source_album,,,,,orientation"}{print $1",true,,,,,"$2}' tests/orientation.txt > "$work/integrity.csv"
test "$(adb shell getprop ro.serialno)" = "${KABEWE_TEST_SERIAL:?Set KABEWE_TEST_SERIAL to the expected hardware serial}"
remote=$(adb shell mktemp -d /data/local/tmp/kw30014.XXXXXX)
unzip -p "$apk" lib/arm64-v8a/libkabewe.so > "$work/libkabewe.so"
cp "$apk" "$work/main.apk"
adb push "$work/dex/classes.dex" "$work/main.apk" "$work/libkabewe.so" "$work/integrity.csv" "$remote/" >/dev/null
adb shell "cd '$remote' && chmod 400 classes.dex main.apk libkabewe.so && sha256sum main.apk"
for test in ScheduleProbe GalleryProbe RuntimeProbe; do
 adb shell "cd '$remote' && LD_LIBRARY_PATH=$remote CLASSPATH=$remote/classes.dex:$remote/main.apk app_process / app.kabewe.engine.$test"
done
