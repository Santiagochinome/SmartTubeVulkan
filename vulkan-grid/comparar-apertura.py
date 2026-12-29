# Abre varias veces el video enfocado, alternando el metodo junto/aparte, y mide de OK a primer cuadro.
import subprocess, time, re, os, statistics
ADB = os.path.expandvars(r'%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe')
def sh(c): return subprocess.run([ADB, '-s', '192.168.1.8:5555', 'shell', c], capture_output=True, text=True, errors='replace').stdout
def top(): return sh('dumpsys activity activities | grep -m1 topResumedActivity')
def stamp(line):
    h, m, s = re.search(r'(\d\d):(\d\d):(\d\d\.\d+)', line).groups(); return int(h)*3600 + int(m)*60 + float(s)
res = {'junto': [], 'aparte': []}
time.sleep(15)
for i in range(12):
    mode = 'junto' if i % 2 == 0 else 'aparte'
    sh('setprop log.tag.VKAPARTE %s' % ('DEBUG' if mode == 'aparte' else 'INFO'))
    sh('logcat -c'); sh('log -t VKPLAY tecla_ok; input keyevent 23'); time.sleep(14)
    log = sh('logcat -d -v time')
    t0 = [l for l in log.splitlines() if 'tecla_ok' in l]; t1 = [l for l in log.splitlines() if 'primer_cuadro' in l]
    inits = log.count('Load init chunk'); errors = sum(log.count(x) for x in ('format not found', 'ExoPlaybackException', 'llego sin cabecera'))
    start = re.search(r'Load media chunk: track=2, rn=\d+, startTimeMs=(-?\d+)', log)
    took = stamp(t1[0]) - stamp(t0[0]) if t0 and t1 else None
    print(mode, 'tardo=%s' % ('%.2f' % took if took else 'NO ARRANCO'), 'pedidos_cabecera=%d' % inits, 'errores=%d' % errors, flush=True)
    if took: res[mode].append(took)
    for _ in range(3):
        if 'PlaybackActivity' not in top(): break
        sh('input keyevent 4'); time.sleep(3)
    time.sleep(3)
sh('setprop log.tag.VKAPARTE INFO')
for k, v in res.items():
    if v: print(k, 'mediana=%.2f min=%.2f max=%.2f n=%d' % (statistics.median(v), min(v), max(v), len(v)))
