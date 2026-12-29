#!/usr/bin/env bash
# Compila, firma con la clave de depuracion, instala en la caja y abre la pantalla Vulkan.
set -euo pipefail
cd "$(dirname "$0")"
bash build.sh
cd ..
export JAVA_HOME="C:\\Program Files\\Eclipse Adoptium\\jdk-17.0.21.10002-hotspot"
./gradlew.bat assembleStstableRelease -q   # si falla, se corta aca y no instala el APK viejo
SDK="$HOME/AppData/Local/Android/Sdk"
ADB="$SDK/platform-tools/adb.exe"
OUT=smarttubetv/build/outputs/apk/ststable/release
"$SDK/build-tools/37.0.0/apksigner.bat" sign --ks "$HOME/.android/debug.keystore" --ks-pass pass:android \
    --out "$OUT/vulkan-signed.apk" "$OUT"/SmartTube_stable_*_armeabi-v7a.apk
D="${DEVICE:-192.168.1.8:5555}"
"$ADB" -s $D install -r "$OUT/vulkan-signed.apk"
"$ADB" -s $D logcat -c
"$ADB" -s $D shell am start -n org.smarttube.vulkan/com.liskovsoft.smartyoutubetv2.tv.vulkan.VulkanHomeActivity
