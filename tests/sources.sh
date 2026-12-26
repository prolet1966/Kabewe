#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export JAVA_HOME=${JAVA_HOME:-$HOME/tools/jdk21} SDK=${SDK:-$HOME/tools/android-sdk}
export PATH="$JAVA_HOME/bin:$SDK/build-tools/35.0.0:$PATH"
test "$(adb shell getprop ro.serialno)" = "${KABEWE_TEST_SERIAL:?Set KABEWE_TEST_SERIAL}"
sha256sum -c build/sha256.txt
echo "d732f9c2355c7be946e29a99cce82fac71945351c9ddea0825fc2ee67db7ab5c  ${BASELINE_APK:?}" | sha256sum -c -
dir=$(mktemp -d)
remote=
cleanup(){
 if [[ "$remote" =~ ^/data/local/tmp/kw30018\.[A-Za-z0-9]+$ ]]; then
  adb shell "cd '$remote' && rm -f classes.dex old/main.apk old/libkabewe.so new/main.apk new/libkabewe.so && rmdir old new && cd .. && rmdir '$remote'"
 fi
 rm -rf "$dir"
}
trap cleanup EXIT
jar="$SDK/platforms/android-35/android.jar"
mkdir "$dir/dex" "$dir/old" "$dir/new"
(cd android; bash bindings.sh "$dir/classes")
javac --release 11 -cp "$jar:$dir/classes" -d "$dir/classes" tests/device/{Gallery,Source}Probe.java
d8 --min-api 26 --lib "$jar" --classpath "$dir/classes" --output "$dir/dex" "$dir/classes/app/kabewe/engine/"*Probe*.class
cp "$BASELINE_APK" "$dir/old/main.apk"
cp build/Kabewe-3.0.3-arm64.apk "$dir/new/main.apk"
for t in old new; do unzip -p "$dir/$t/main.apk" lib/arm64-v8a/libkabewe.so > "$dir/$t/libkabewe.so"; done
remote=$(adb shell mktemp -d /data/local/tmp/kw30018.XXXXXX)
adb push "$dir/dex/classes.dex" "$dir/old" "$dir/new" "$remote/" >/dev/null
adb shell "cd '$remote' && chmod 400 classes.dex old/* new/*"
failed=0
for src in "${@:-5}"; do
 [[ "$src" =~ ^(2|4|5|9|10|13)$ ]] || exit 2
 usb_env=
 if [[ "${USB:-0}" == 1 ]]; then usb_env="KABEWE_USB=1"; fi
 item_env="KABEWE_ITEM_INDEX=${ITEM:-0}"
 for t in old new; do
  action=
  if [[ "$t" == new && "${DOWNLOAD:-0}" == 1 ]]; then action=download; fi
  if [[ "$t" == new && "${COLLECT:-0}" == 1 ]]; then action=collect; fi
  echo "$t provider=$src"
  adb shell "cd '$remote' && $usb_env $item_env LD_LIBRARY_PATH=$remote/$t CLASSPATH=$remote/classes.dex:$remote/$t/main.apk app_process / app.kabewe.engine.SourceProbe $src $action" || { echo "check failed for $t/$src"; failed=1; }
 done
done
exit "$failed"
