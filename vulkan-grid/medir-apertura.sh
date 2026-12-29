# abre el video enfocado del inicio y muestra los pedidos, errores y tiempos
export PATH="$PATH:$HOME/AppData/Local/Android/Sdk/platform-tools"; D="-s ${DEVICE:-192.168.1.8:5555}"
sleep 15; adb $D logcat -c; adb $D shell 'log -t VKPLAY tecla_ok; input keyevent 23'; sleep 25
adb $D logcat -d -v time | grep -E "VKPLAY|Load (init|media) chunk|sin cabecera|Initialized format not found|ExoPlaybackException|Source error" | cut -c7-190 | head -24
