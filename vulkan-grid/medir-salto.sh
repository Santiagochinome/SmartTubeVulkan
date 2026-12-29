# abre el primer video del inicio y salta a 50%, 80%, 30% y 60% con las teclas numericas
export PATH="$PATH:$HOME/AppData/Local/Android/Sdk/platform-tools"; D="-s ${DEVICE:-192.168.1.8:5555}"
sleep 15; adb $D shell input keyevent 23; sleep 18; adb $D logcat -c
for k in 12 15 10 13; do adb $D shell "log -t VKPLAY salto; input keyevent $k"; sleep 9; done
adb $D logcat -d -v time -s VKPLAY:* | cut -c7-80
