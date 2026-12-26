#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export JAVA_HOME=${JAVA_HOME:-$HOME/tools/jdk21} SDK=${SDK:-$HOME/tools/android-sdk}
export PATH="$JAVA_HOME/bin:$SDK/build-tools/35.0.0:$PATH"
apk=${1:-build/Kabewe-3.0.3-arm64.apk}
work=$(mktemp -d)
id=app.kabewe.smoke301
installed=0
cleanup(){
 if [ "$installed" = 1 ]; then adb uninstall "$id"; fi
 rm -rf "$work"
}
trap cleanup EXIT
test "$(adb shell getprop ro.serialno)" = "${KABEWE_TEST_SERIAL:?Set KABEWE_TEST_SERIAL to the expected hardware serial}"
test -z "$(adb shell pm path "$id")"
apksigner verify "$apk"
jar="$SDK/platforms/android-35/android.jar"
manifest=tests/ui/AndroidManifest.xml
if [[ "${LIVE_NETWORK:-0}" == 1 ]]; then
 sed '/<application /i\    <uses-permission android:name="android.permission.INTERNET"/>\n    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE"/>
 /<activity /i\        <service android:name="app.kabewe.engine.Collector" android:permission="android.permission.BIND_JOB_SERVICE" android:exported="true"/>' "$manifest" > "$work/AndroidManifest.xml"
 manifest="$work/AndroidManifest.xml"
fi
aapt2 link -o "$work/base.apk" --manifest "$manifest" -I "$jar"
mkdir "$work/classes" "$work/dex"
(cd android; bash bindings.sh "$work/classes")
javac --release 11 -cp "$jar:$work/classes" -d "$work/classes" tests/ui/Smoke.java
d8 --min-api 26 --lib "$jar" --classpath "$work/classes" --output "$work/dex" "$work/classes/app/kabewe/engine/Smoke.class"
cp "$work/dex/classes.dex" "$work/classes2.dex"
unzip -q "$apk" classes.dex lib/arm64-v8a/libkabewe.so -d "$work"
(cd "$work" && zip -q base.apk classes.dex classes2.dex lib/arm64-v8a/libkabewe.so)
zipalign -f -P 16 4 "$work/base.apk" "$work/test.apk"
export TEST_PASS=$(openssl rand -hex 18)
keytool -genkeypair -alias ui -keystore "$work/test.p12" -storepass:env TEST_PASS -keyalg RSA -dname CN=KabeweUITest -validity 2
apksigner sign --ks "$work/test.p12" --ks-pass env:TEST_PASS "$work/test.apk"
for f in classes.dex lib/arm64-v8a/libkabewe.so; do
 unzip -p "$work/test.apk" "$f" |cmp - "$work/$f"
done
sha256sum "$apk"
adb shell dumpsys window |grep 'mCurrentFocus=.*com.bbk.launcher2/' || exit 2
adb install --no-incremental "$work/test.apk"
installed=1
for attempt in 1 2; do
 timeout 245 adb shell am instrument -w -e live "${LIVE_NETWORK:-0}" "$id/app.kabewe.engine.Smoke" > "$work/result.txt" &
 monitor=$!
 for i in {1..150}; do
  if grep -q 'ready=yes' "$work/result.txt"; then break; fi
  kill -0 "$monitor" 2>/dev/null || break
  sleep .2
 done
 grep -q 'ready=yes' "$work/result.txt" || { cat "$work/result.txt"; exit 1; }
 for i in 1 2 3; do
  adb shell am start -W -n "$id/app.kabewe.engine.Home"
  for step in {1..20}; do
   if grep -q 'foreground=yes' "$work/result.txt"; then break 2; fi
   kill -0 "$monitor" 2>/dev/null || break 2
   sleep .25
  done
 done
 wait "$monitor"
 cat "$work/result.txt"
 if grep -q 'result=PASS' "$work/result.txt"; then exit 0; fi
 grep -q 'error=launch ' "$work/result.txt" || exit 1
done
exit 1
