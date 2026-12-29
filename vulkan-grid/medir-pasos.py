# Abre videos distintos desde la grilla y desglosa el tiempo de OK a primer cuadro.
# La mitad esperando sobre la tarjeta (con pedido adelantado) y la mitad al instante.
import subprocess, time, re, os, sys, statistics
ADB = os.path.expandvars(r'%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe')
def sh(c): return subprocess.run([ADB, '-s', os.environ.get('DEVICE', '192.168.1.8:5555'), 'shell', c], capture_output=True, text=True, errors='replace').stdout
def top(): return sh('dumpsys activity activities | grep -m1 topResumedActivity')
MARKS = [('pantalla', r'Displayed .*PlaybackActivity'), ('datos', r'VideoInfo'), ('preparar', r'estado=2'),
         ('pide_tramo', r'Load (media|init) chunk'), ('decodificador', r'decodificador=.*(VP9|vp9|avc|av0?1)'), ('cuadro', r'primer_cuadro')]
def stamp(l):
    h, m, s = re.search(r'(\d\d):(\d\d):(\d\d\.\d+)', l).groups(); return int(h)*3600 + int(m)*60 + float(s)
runs = {'esperando': [], 'al instante': []}
sh('input keyevent 20'); time.sleep(2)
for i in range(int(sys.argv[1]) if len(sys.argv) > 1 else 12):
    mode = 'esperando' if i % 2 == 0 else 'al instante'
    if i and i % 4 == 0: sh('input keyevent 20')
    else: sh('input keyevent 22')
    if mode == 'esperando': time.sleep(6)
    if 'VulkanHomeActivity' not in top(): print('la tele ya no esta en el inicio: paro'); break
    sh('logcat -c'); sh('log -t VKPLAY tecla_ok; input keyevent 23'); time.sleep(15)
    lines = sh('logcat -d -v time').splitlines()
    start = next((k for k, l in enumerate(lines) if 'tecla_ok' in l), None)
    if start is None: print('sin marca'); continue
    t0, got = stamp(lines[start]), {}
    for l in lines[start+1:]:
        for name, rx in MARKS:
            if name not in got and re.search(rx, l): got[name] = stamp(l) - t0
    dec = [l.split(' ms=')[1] for l in lines if 'decodificador=' in l and ' ms=' in l]
    fmt = [l.split('formato=')[1] for l in lines if 'formato=video' in l]
    print(mode, ' '.join('%s=%.2f' % (n, got[n]) for n, _ in MARKS if n in got), 'dec_ms=%s' % dec[:1], fmt[:1], flush=True)
    if 'cuadro' in got: runs[mode].append(got)
    for _ in range(3):
        if 'VulkanHomeActivity' in top(): break
        sh('input keyevent 4'); time.sleep(3)
    time.sleep(2)
for mode, rs in runs.items():
    if rs:
        print(mode, 'n=%d' % len(rs), ' '.join('%s=%.2f' % (n, statistics.median([r[n] for r in rs if n in r])) for n, _ in MARKS if any(n in r for r in rs)))
