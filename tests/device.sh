#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export JAVA_HOME=${JAVA_HOME:-$HOME/tools/jdk21} SDK=${SDK:-$HOME/tools/android-sdk}
export PATH="$JAVA_HOME/bin:$PATH"
bt="$SDK/build-tools/35.0.0"
jar="$SDK/platforms/android-35/android.jar"
apk=build/Kabewe-3.0.3-arm64.apk
sha256sum -c build/sha256.txt
work=$(mktemp -d)
remote=
cleanup() {
 if [[ "$remote" =~ ^/data/local/tmp/kw30018\.[A-Za-z0-9]+$ ]]; then
  adb shell "cd '$remote' && rm -f classes.dex main.apk libkabewe.so integrity.csv compat/wall-3 compat/wall-4 compat/prefs old/base.apk old/libkabewe.so && { [ ! -d old ] || rmdir old; } && { [ ! -d compat ] || rmdir compat; } && cd .. && rmdir '$remote'" || true
 fi
 rm -rf "$work"
}
trap cleanup EXIT
mkdir "$work/dex" "$work/classes"
(cd android; bash bindings.sh "$work/classes")
javac --release 11 -cp "$jar:$work/classes" -d "$work/classes" tests/device/*.java
"$bt/d8" --min-api 26 --lib "$jar" --classpath "$work/classes" --output "$work/dex" "$work/classes/app/kabewe/engine/"*Probe*.class
awk 'BEGIN{print "slot,in_source_album,,,,,orientation"}{print $1",true,,,,,"$2}' tests/orientation.txt > "$work/integrity.csv"
test "$(adb shell getprop ro.serialno)" = "${KABEWE_TEST_SERIAL:?Set KABEWE_TEST_SERIAL to the expected hardware serial}"
remote=$(adb shell mktemp -d /data/local/tmp/kw30018.XXXXXX)
unzip -p "$apk" lib/arm64-v8a/libkabewe.so > "$work/libkabewe.so"
cp "$apk" "$work/main.apk"
adb push "$work/dex/classes.dex" "$work/main.apk" "$work/libkabewe.so" "$work/integrity.csv" "$remote/" >/dev/null
adb shell "cd '$remote' && chmod 400 classes.dex main.apk libkabewe.so && sha256sum main.apk"
for test in MirrorProbe ScheduleProbe GalleryProbe Utf8Probe RuntimeProbe; do
 adb shell "cd '$remote' && LD_LIBRARY_PATH=$remote CLASSPATH=$remote/classes.dex:$remote/main.apk app_process / app.kabewe.engine.$test"
done
if [[ -n "${BASELINE_APK:-}" ]]; then
 echo "d732f9c2355c7be946e29a99cce82fac71945351c9ddea0825fc2ee67db7ab5c  $BASELINE_APK" | sha256sum -c -
 mkdir "$work/old"
 unzip -p "$BASELINE_APK" lib/arm64-v8a/libkabewe.so >"$work/old/libkabewe.so"
 cp "$BASELINE_APK" "$work/old/base.apk"
 adb push "$work/old" "$remote/" >/dev/null
 adb shell "cd '$remote' && chmod 400 old/base.apk old/libkabewe.so && LD_LIBRARY_PATH=$remote/old CLASSPATH=$remote/classes.dex:$remote/old/base.apk app_process / app.kabewe.engine.UpgradeProbe seed"
 adb shell "cd '$remote' && LD_LIBRARY_PATH=$remote CLASSPATH=$remote/classes.dex:$remote/main.apk app_process / app.kabewe.engine.UpgradeProbe verify"
fi
