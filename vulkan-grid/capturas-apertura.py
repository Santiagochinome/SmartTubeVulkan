# Abre el video enfocado varias veces con cada metodo y guarda capturas, para buscar imagen rota.
import subprocess, time, os, sys
ADB = os.path.expandvars(r'%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe')
def adb(*a): return subprocess.run([ADB, '-s', '192.168.1.8:5555', *a], capture_output=True)
def sh(c): return adb('shell', c).stdout.decode(errors='replace')
def top(): return sh('dumpsys activity activities | grep -m1 topResumedActivity')
def back():
    for _ in range(4):
        if 'PlaybackActivity' not in top(): return
        sh('input keyevent 4'); time.sleep(3)
def shot(name):
    d = adb('exec-out', 'screencap', '-p').stdout; open(os.path.join(sys.argv[1], name), 'wb').write(d[d.find(b'\x89PNG'):])
back()
for i in range(8):
    mode = 'junto' if i % 2 == 0 else 'aparte'
    sh('setprop log.tag.VKAPARTE %s' % ('DEBUG' if mode == 'aparte' else 'INFO'))
    sh('input keyevent 23')
    for j, wait in enumerate((9, 5, 5)):
        time.sleep(wait); shot('%d-%s-%d.png' % (i, mode, j))
    back(); time.sleep(3)
    print(i, mode, flush=True)
sh('setprop log.tag.VKAPARTE INFO')
