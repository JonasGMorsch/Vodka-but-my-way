#!/usr/bin/env python3
"""The improvement loop: the PC flies the same route again and again, tries one change at a time, keeps what helps and goes on.

    python loop.py setup                      once: where the build, the game and VIrage are
    python loop.py check                      starts nothing: is everything there, is the PC quiet enough
    python loop.py noise                      four starts of the same build: how much this PC differs from itself
    python loop.py improve                    takes candidates.json one by one; go on where it stopped by starting it again
    python loop.py improve --status           what was kept, dropped and is left; starts nothing
    python loop.py ab "A:" "B:LARP_X=1" --starts 6       two or more sets of switches (or builds: "B:exe=C:\\path\\vodka.exe")
    python loop.py laps "A:" "B:LARP_PC_SORT=0"          one start, a switch turned between laps (switches of the direct renderer only)
    python loop.py route <name> <points.txt>  makes a camera route from points anywhere on the map
    python loop.py report                     RESULTS.md without names of people, PCs or folders, to post

Read docs/improvement-loop/README.md (people) or docs/improvement-loop/AGENT-GUIDE.md (agents) first. Standard library only, Python 3.10 or newer, Windows.
Every run starts a new game without a save. The loop never reads or writes a save, and works in a folder of its own outside the checkout.
SPDX-License-Identifier: GPL-3.0-or-later"""
import argparse, collections, csv, hashlib, json, math, os, re, shutil, statistics as st, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
CONFIG = os.path.join(HERE, 'config.local.json')          # ignored by Git: it has the paths of this PC
VIRAGE = 'https://github.com/VIrage-bench/VIrage/releases/tag/v0.7.3.post1'
GAME = 'game_scarlett_master.exe'
STAGED = 'vodka-loop.exe'                                  # AMD's driver keeps compiled shaders by the program's name: every build runs under this one
# Switches the direct renderer reads again while the game runs (LARP_PC_LIVE). All others are read once, at the start.
LIVE = set('''LARP_FG_LAYER LARP_FG_PATCHES LARP_PC_BY_CARD LARP_PC_FINER_MIB LARP_PC_FRAME_HELPERS LARP_PC_HOME_READS LARP_PC_HOME_SHADING LARP_PC_KNOWN_BUFFERS
LARP_PC_KNOWN_FRAMES LARP_PC_POOL_PACE_MS LARP_PC_RAYS_AHEAD LARP_PC_RAYS_BESIDE LARP_PC_RAYS_EARLY LARP_PC_RAYS_SPLIT LARP_PC_RUNS LARP_PC_SORT LARP_PC_TEXTURE_JOBS_US
LARP_PC_TEXTURE_WAIT_MS LARP_PC_VIEWS_TWICE LARP_PC_WAIT_COPIES LARP_PC_WAIT_ENDS LARP_PC_WAIT_PROGRAMS LARP_TITLE_BORROWED'''.split())
# In this order: what decides first. name, words, +1 = more is better, the least difference that counts.
MEASURES = (('over50', 'frames over 50 ms', -1, 1.0), ('low1', '1% low', 1, 0.7), ('fps', 'fps', 1, 0.3), ('cpu', 'processor ms a frame', -1, 4.0), ('ram', 'GB of RAM', -1, 0.3))
LOST = re.compile(r"0x887A000[567]|DXGI_ERROR_DEVICE_(REMOVED|HUNG|RESET)|card's device is gone")


def say(*x): print(time.strftime('%H:%M:%S'), *x, flush=True)


def config():
    if not os.path.exists(CONFIG): sys.exit('not set up yet: python loop.py setup')
    c = json.load(open(CONFIG, encoding='utf-8')); c['runs'] = os.path.join(c['work'], 'runs'); c['logs'] = os.path.join(c['work'], 'logs'); return c


# ---- setup and checks ------------------------------------------------------------------------------------------------------------------------------

def setup(o):
    def ask(given, words, good):
        while True:
            p = (given or input(words + ': ')).strip().strip('"'); given = ''
            if good(p): return os.path.abspath(p)
            print('  not there:', p)
    exe = ask(o.exe, 'The build to improve (vodka.exe)', os.path.isfile)
    game = ask(o.game, 'The game folder (with %s)' % GAME, lambda p: os.path.isfile(os.path.join(p, GAME)))
    virage = ask(o.virage, 'The unpacked VIrage folder (with virage.exe; %s)' % VIRAGE, lambda p: os.path.isfile(os.path.join(p, 'virage.exe')))
    work = os.path.abspath((o.work or input('A folder for results and caches, outside the checkout, 40 GB free on an SSD: ')).strip().strip('"'))
    top = os.path.dirname(os.path.dirname(HERE)).lower()
    if (work.lower() + os.sep).startswith(top + os.sep): sys.exit('the folder for results must be outside the checkout: it gets caches and logs that must never be committed')
    replace = next((p for p in (o.shaders, os.path.join(os.path.dirname(exe), 'shader-replace'), os.path.join(os.path.dirname(os.path.dirname(HERE)), 'shaders', 'replace')) if p and os.path.isdir(p)), '')
    for d in ('runs', 'logs', 'cache', 'data', 'mods', 'stage', os.path.join('settings', 'storage', 'settings')): os.makedirs(os.path.join(work, d), exist_ok=True)
    ini = os.path.join(work, 'settings', 'settings.ini')
    if o.settings and os.path.isfile(o.settings): shutil.copyfile(o.settings, ini)
    elif not os.path.exists(ini): open(ini, 'w', encoding='utf-8').write('upscaler = fsr\nupscaler_mode = performance\n')
    c = dict(exe=exe, game=game, virage=virage, work=work, shaders=replace, resolution=o.resolution, console=o.console, sensors=o.sensors or '', base='', track='lap-night')
    json.dump(c, open(CONFIG, 'w', encoding='utf-8'), indent=1); lap_routes(config()); print('written:', CONFIG); check(o)


def lap_routes(c):
    "The last 45 s of VIrage's fast-drive, the densest streets of it, by night and by day. Made from the VIrage of this PC, so that nothing of it has to be copied into this repository."
    src = open(os.path.join(c['virage'], 'tracks', 'zones', 'fast-drive.toml'), encoding='utf-8').read()
    P = [[float(x) for x in m.split(',')] for m in re.findall(r'^\s*\[\s*([-\d.]+(?:\s*,\s*[-\d.]+){5})\s*\]', src, re.M)]
    if len(P) < 460: sys.exit("VIrage's fast-drive.toml is not as expected: %d points" % len(P))
    start = P[-1][0] - 45; lap = [[p[0] - start] + p[1:] for p in P if p[0] >= start - 1e-6]
    for name, hour in (('lap-night', 22), ('lap-day', 12)): write_route(c, name, lap, hour)


def write_route(c, name, points, hour=12, passes=1):
    one = '[[passes]]\nname = "lap%d"\nhour = %d\nweather = "sunny"\n'
    text = '# made by scripts/improve/loop.py\n[route]\nmotion = "camera"\n\n' + '\n'.join(one % (i + 1, hour) for i in range(passes)) + '\n[path]\nsamples = [\n' + ''.join('    [%s],\n' % ', '.join('%.3f' % x for x in p) for p in points) + ']\n'
    path = os.path.join(c['work'], name + '.toml'); open(path, 'w', encoding='utf-8').write(text); return path


def points_of(path):
    text = open(path, encoding='utf-8').read(); hour = int(re.search(r'hour = (\d+)', text)[1])
    return [[float(x) for x in m.split(',')] for m in re.findall(r'^\s*\[\s*([-\d.]+(?:\s*,\s*[-\d.]+){5})\s*\]', text, re.M)], hour


def route(o):
    "points.txt: one point a line, `x y z pitch heading [seconds from the point before]`. Between them the camera moves evenly, ten points a second."
    c = config(); P = []; t = 0.0
    for l in open(o.points, encoding='utf-8'):
        v = [float(x) for x in l.split('#')[0].split()]
        if not v: continue
        if len(v) not in (5, 6): sys.exit('5 or 6 numbers a line: ' + l.strip())
        if P: t += v[5] if len(v) == 6 else 3.0
        P.append([t] + v[:5])
    if len(P) < 2: sys.exit('two points at least')
    out = []
    for a, b in zip(P, P[1:]):
        turn = (b[5] - a[5] + 180) % 360 - 180; n = max(1, round((b[0] - a[0]) * 10))
        for i in range(n):
            f = i / n; out.append([a[0] + (b[0] - a[0]) * f] + [a[k] + (b[k] - a[k]) * f for k in (1, 2, 3, 4)] + [(a[5] + turn * f + 180) % 360 - 180])
    out.append(P[-1]); print(write_route(c, o.name, out, o.hour), '%.0f s, %d points. Fly it: --track %s' % (P[-1][0], len(out), o.name))


def running(): return [n for n in (STAGED, 'vodka.exe', 'vodka-continued.exe', 'larp.exe', 'virage.exe') if n in tasks()]


def tasks(): return subprocess.run(['tasklist', '/NH', '/FO', 'CSV'], capture_output=True, text=True, errors='replace').stdout.lower()


def machine():
    "what a reader needs to know of this PC. No names of people or computers."
    ps = "$c=Get-CimInstance Win32_Processor|Select -First 1;$g=Get-CimInstance Win32_VideoController|?{$_.PNPDeviceID -like 'PCI*'};$o=Get-CimInstance Win32_OperatingSystem;" \
         "ConvertTo-Json -Compress @{cpu=$c.Name.Trim();cores=$c.NumberOfCores;threads=$c.NumberOfLogicalProcessors;gpu=@($g|%{$_.Name+', driver '+$_.DriverVersion});ram=[math]::Round($o.TotalVisibleMemorySize/1MB);os=$o.Caption+' '+$o.Version}"
    try: return json.loads(subprocess.run(['powershell', '-NoProfile', '-Command', ps], capture_output=True, text=True, timeout=60).stdout)
    except (ValueError, subprocess.SubprocessError): return {}


def check(o=None):
    c = config(); bad = []
    for k, p in (('the build', c['exe']), ('the game', os.path.join(c['game'], GAME)), ('VIrage', os.path.join(c['virage'], 'virage.exe')), ('the lap', os.path.join(c['work'], 'lap-night.toml'))):
        ok = os.path.isfile(p); print('%-10s %s' % (k, 'ok' if ok else 'MISSING: ' + p)); bad += [] if ok else [k]
    if not c['shaders']: print('shaders    MISSING: no shader-replace folder beside the build (setup --shaders <folder>)'); bad.append('shaders')
    free = shutil.disk_usage(c['work']).free / 2 ** 30; print('disk       %.0f GB free%s' % (free, '' if free >= 15 else ': 15 at the least')); bad += [] if free >= 15 else ['disk']
    r = running(); print('running    ' + (', '.join(r) + ': close it first' if r else 'nothing in the way')); bad += r
    m = machine(); print('this PC    %s, %s threads, %s GB, %s, %s' % tuple(m.get(k, '?') for k in ('cpu', 'threads', 'ram', 'gpu', 'os')))
    print('sensors    ' + ('yes' if c['sensors'] else 'no: power and load are left out (setup --sensors <LibreHardwareMonitorLib.dll>, administrator window)'))
    if o is not None and getattr(o, 'what', '') == 'check' and bad: sys.exit(1)
    return not bad


# ---- one start of the game -------------------------------------------------------------------------------------------------------------------------

def switches(text):
    "NAME=value after NAME=value; a value may hold spaces (a path) and commas (a list)"
    return {k: v.rstrip('; ,') for k, v in (kv.split('=', 1) for kv in re.split(r'[;,\s]+(?=[A-Za-z_]\w*=)', text.strip()) if '=' in kv)}


def words(d): return ' '.join('%s=%s' % x for x in d.items())


def start(c, label, env, track, timeout=1200):
    "One start: a new game without a save, the route, and out. -> the run's folder, or None"
    if running(): sys.exit('%s is running: one game at a time' % ', '.join(running()))
    env = dict(env); exe = env.pop('exe', c['exe']); stage = os.path.join(c['work'], 'stage')
    # The build and what lies beside it are linked, not copied; only the program gets the name all builds share.
    here = os.path.join(stage, hashlib.sha256(exe.lower().encode()).hexdigest()[:8]); os.makedirs(here, exist_ok=True)
    for n in os.listdir(os.path.dirname(exe)):
        s, d = os.path.join(os.path.dirname(exe), n), os.path.join(here, n)
        if n.lower().endswith('.dll') and not os.path.exists(d): shutil.copyfile(s, d)
    staged = os.path.join(here, STAGED); shutil.copyfile(exe, staged)
    e = {k: v for k, v in os.environ.items() if not k.upper().startswith(('LARP_', 'VICTORY_'))}
    e.update(LARP_GAME_DIR=c['game'], LARP_CACHE_DIR=os.path.join(c['work'], 'cache'), LARP_DATA_DIR=os.path.join(c['work'], 'data'), LARP_SHADER_REPLACE=c['shaders'], LARP_LOG='info', NO_COLOR='1',
             LARP_RESOLUTION=c['resolution'], LARP_FRAME_GENERATION='0', LARP_MODS_DIR=os.path.join(c['work'], 'mods'), LARP_MODS_DIR_ONLY='1', LARP_PIPELINE_WORKERS=str(max(4, os.cpu_count() - 2)))
    for k, v in env.items():
        if v == '': e.pop(k, None)
        else: e[k] = v.replace('{work}', c['work'])
    path = os.path.join(c['work'], track + '.toml'); path = path if os.path.isfile(path) else track
    old = set(os.listdir(c['runs'])); side = []; log = open(os.path.join(c['logs'], label + '.log'), 'w', encoding='utf-8', errors='replace')
    side.append(subprocess.Popen([sys.executable, '-I', os.path.join(HERE, 'game_cpu.py'), os.path.join(c['logs'], 'cpu-%s.csv' % label), STAGED, '40'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=0x08000000))
    if c['sensors']: side.append(subprocess.Popen(['powershell', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', os.path.join(HERE, 'sensors.ps1'), '-Dll', c['sensors'], '-Out', os.path.join(c['logs'], 'sensors-%s.csv' % label), '-Process', STAGED[:-4]], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=0x08000000))
    p = subprocess.Popen([os.path.join(c['virage'], 'virage.exe'), '--track', path, '--executable', staged, '--game', os.path.join(c['game'], GAME), '--title-settings', os.path.join(c['work'], 'settings'),
                          '--tools', os.path.join(c['virage'], 'tools'), '--runs', c['runs'], '--cache', os.path.join(c['work'], 'cache'), '--mods-dir', os.path.join(c['work'], 'mods'), '--env-prefix', 'LARP_',
                          '--startup-timeout', '3600', '--arg=--console', '--arg=' + c['console']], cwd=c['virage'], env=e, stdout=log, stderr=subprocess.STDOUT)
    return p, side, old


def finish(c, label, env, p, side, old):
    code = p.wait()
    for s in side:
        try: s.wait(30)
        except subprocess.TimeoutExpired: s.kill()
    new = sorted(set(os.listdir(c['runs'])) - old); run = new[-1] if new else None
    lost = bool(run and os.path.exists(f := os.path.join(c['runs'], run, 'victory.log')) and LOST.search(open(f, encoding='utf-8', errors='replace').read()))
    with open(os.path.join(c['logs'], 'starts.csv'), 'a', newline='', encoding='utf-8') as f: csv.writer(f).writerow([time.strftime('%Y-%m-%d %H:%M'), label, run or '', code, 'CARD LOST' if lost else '', words(env)])
    if lost: say('%s: THE GRAPHICS CARD STOPPED ANSWERING. Waiting 60 s: Windows gives up after five of these in a minute.' % label); time.sleep(60)
    return run, code, lost


# ---- reading a run ---------------------------------------------------------------------------------------------------------------------------------

def low(v, share):
    "1000 / mean of the slowest share of frames in ms"
    k = max(1, int(len(v) * share)); return 1000 * k / sum(sorted(v, reverse=True)[:k])


def real(iv, generated=None):
    "frame times of the game's own frames: with generated pictures two presents belong to one"
    if generated is None:
        e = sum(iv[i] < .6 * iv[i - 1] and iv[i] < .6 * iv[i + 1] for i in range(1, len(iv) - 1)); generated = e > .35 * len(iv)
    return [iv[j] + iv[j + 1] for j in range(0, len(iv) - 1, 2)] if generated else iv


def read(c, run, label):
    "-> the laps of a run, each a dict of numbers"
    D = os.path.join(c['runs'], run); f = os.path.join(D, 'scenario.jsonl')
    if not os.path.exists(f) or not os.path.exists(os.path.join(D, 'presents.csv')): return []
    ev = [json.loads(l) for l in open(f, encoding='utf-8') if l.strip()]; hz = ev[0]['qpc_hz']; laps = []; b = None
    for x in ev:
        if x['event'] == 'phase' and x['name'] == 'flight': b = x['qpc_ticks']
        if x['event'] == 'finish' and x['name'] == 'flyover' and b: laps.append((b, x['qpc_ticks'])); b = None
    P = [(int(r['qpc_ticks'] or 0), r['swap_chain']) for r in csv.DictReader(open(os.path.join(D, 'presents.csv'), encoding='utf-8'))]
    K, busy = [], []; k = os.path.join(c['logs'], 'cpu-%s.csv' % label)
    if os.path.exists(k):
        for l in open(k, encoding='utf-8', errors='replace'):
            t = l.rstrip().split(',')
            if t[0].isdigit(): K.append((int(t[0]), int(t[2]), float(t[6]) if len(t) > 6 and t[6] else None))
    log = open(os.path.join(D, 'victory.log'), encoding='utf-8', errors='replace').read() if os.path.exists(os.path.join(D, 'victory.log')) else ''
    n = re.findall(r'frames shown, (\d+) generated', log); gen = True if n and int(n[-1]) > 100 else None
    cpu = lambda t: next((x[1] + (t - x[0]) * (y[1] - x[1]) / (y[0] - x[0]) for x, y in zip(K, K[1:]) if x[0] <= t <= y[0]), None)
    R = []
    for i, (b, e) in enumerate(laps):
        rows = [x for x in P if b <= x[0] < e]
        if len(rows) < 100: continue
        chain = collections.Counter(s for _, s in rows).most_common(1)[0][0]; t = [q for q, s in rows if s == chain]; v = real([(y - x) * 1000 / hz for x, y in zip(t, t[1:])], gen); x, y = cpu(b), cpu(e); m = [r[2] for r in K if b <= r[0] <= e and r[2]]
        R.append(dict(label=label, run=run, lap=i + 1, fps=1000 * len(v) / sum(v), low1=low(v, .01), low01=low(v, .001), longest=max(v), over50=sum(z > 50 for z in v), under30=100 * sum(z for z in v if z > 33.4) / sum(v),
                      cpu=(y - x) / 1e4 / len(v) if x and y else None, ram=st.mean(m) if m else None, **sensors(c, label, b, e, hz)))
    return R


def sensors(c, label, b, e, hz):
    f = os.path.join(c['logs'], 'sensors-%s.csv' % label)
    if not os.path.exists(f): return {}
    r = list(csv.reader(open(f, encoding='utf-8', errors='replace')))
    if len(r) < 3: return {}
    h = r[0]; rows = [x for x in r[1:] if len(x) == len(h) and b <= float(x[0]) * hz / 1e7 <= e] if h[0] == 'qpc_100ns' else []

    def mean(p):
        i = next((k for k, n in enumerate(h) if re.search(p, n)), None); v = [float(x[i]) for x in rows if i is not None and x[i]]; return st.mean(v) if v else None
    return dict(cpu_w=mean(r'CPU Package\|Power'), cpu_load=mean(r'CPU Total\|Load'), gpu_w=mean(r'GPU (Package|Core|Power)\|Power'), gpu_load=mean(r'GPU Core\|Load'))


def average(rs, k):
    v = [r[k] for r in rs if r.get(k) is not None]; return st.mean(v) if v else None


def table(c, title, groups, R):
    f = lambda x, d=1: '-' if x is None else '%.*f' % (d, x)
    T = ['', '### %s, %s' % (time.strftime('%Y-%m-%d %H:%M'), title), '', '| setting | laps | fps | 1% low | 0.1% low | longest ms | frames over 50 ms | processor ms a frame | RAM GB | processor W | card W |', '|' + '---|' * 11]
    for name, env in groups:
        q = [r for r in R if r['v'] == name]
        if q: T.append('| %s | %d | %s | %s | %s | %s (worst %s) | %s | %s | %s | %s | %s |' % (name, len(q), f(average(q, 'fps')), f(average(q, 'low1')), f(average(q, 'low01')), f(average(q, 'longest'), 0), f(max(r['longest'] for r in q), 0), f(average(q, 'over50')), f(average(q, 'cpu'), 0), f(average(q, 'ram')), f(average(q, 'cpu_w'), 0), f(average(q, 'gpu_w'), 0)))
    T += [''] + ['- **%s**: `%s`' % (n, words(e) or 'as it is') for n, e in groups] + ['- each lap, in the order flown (fps / 1%% low): %s' % ', '.join('%s %.1f / %.1f' % (r['v'], r['fps'], r['low1']) for r in R)]
    return '\n'.join(T) + '\n'


def judge(a, b):
    "a: laps of what is kept, b: with the change -> verdict and why. A difference counts when it is larger than the laps differ among themselves."
    if len(a) < 2 or len(b) < 2: return 'failed', 'fewer than two good laps on a side'
    better = small = None; why = []
    for key, name, sign, least in MEASURES:
        x, y = [r[key] for r in a if r.get(key) is not None], [r[key] for r in b if r.get(key) is not None]
        if len(x) < 2 or len(y) < 2: continue
        gain = sign * (st.mean(y) - st.mean(x)); noise = max(least, (st.stdev(x) + st.stdev(y)) / 2); why.append('%s %.1f -> %.1f' % (name, st.mean(x), st.mean(y)))
        if gain < -noise and not better: return 'worse', '; '.join(why)
        if gain > noise and not better: better = name
        if gain > 0 and min(sign * v for v in y) > max(sign * v for v in x): small = small or name
    return ('kept' if better else 'small' if small else 'no change'), '; '.join(why)


# ---- comparing -------------------------------------------------------------------------------------------------------------------------------------

def order(n, starts):
    "A B B A A B ...: neither side always comes first, and a slow drift of the PC falls on both"
    out = []
    while len(out) < starts: out += list(range(n)) + list(range(n))[::-1]
    return out[:starts]


def compare(c, tag, groups, starts, track):
    "separate starts -> laps. A first one warms up and does not count: it may compile shaders."
    R = []; lost = 0
    for i, k in enumerate([len(groups) - 1] + order(len(groups), starts)):
        name, env = groups[k]; label = '%s-%d-%s' % (tag, i, re.sub(r'\W+', '', name)); e = {**switches(c['base']), **env}; say('start %d of %d: %s%s' % (i, starts, name, ' (warming up, not counted)' if i == 0 else ''))
        run, code, gone = finish(c, label, e, *start(c, label, e, track)); lost += gone; L = read(c, run, label) if run and not gone else []
        if not L: say('  no lap came through (exit %s): %s' % (code, os.path.join(c['logs'], label + '.log'))); continue
        say('  %.1f fps, 1%% low %.1f, longest %.0f ms' % (L[0]['fps'], L[0]['low1'], L[0]['longest']))
        if i: R += [dict(r, v=name) for r in L]
    return R, lost


def laps(c, tag, groups, count, track):
    "ONE start, a switch turned between laps while the game runs: the same start, memory and files for both, so it sees smaller differences than separate starts do"
    for _, env in groups:
        for k in env:
            if k not in LIVE: sys.exit('%s is read at the start only: use ab' % k)
    P, hour = points_of(os.path.join(c['work'], track + '.toml')); write_route(c, 'laps', P, hour, count); live = os.path.join(c['work'], 'live.txt'); O = [0] + order(len(groups), count - 1)

    def turn(i): open(live + '.new', 'w').write('\n'.join('%s=%s' % x for x in groups[O[i]][1].items()) + '\n'); os.replace(live + '.new', live)
    turn(0); e = {**switches(c['base']), 'LARP_PC_LIVE': live}; label = tag + '-laps'; p, side, old = start(c, label, e, 'laps'); seen = due = 0; turned = None; run = None
    while p.poll() is None:
        time.sleep(.5); run = run or next(iter(set(os.listdir(c['runs'])) - old), None); f = run and os.path.join(c['runs'], run, 'scenario.jsonl')
        if not f or not os.path.exists(f): continue
        n = open(f, encoding='utf-8').read().count('"event":"finish","name":"flyover"')
        if seen < n < count:
            seen = n; turn(n); say('lap %d: %s' % (n + 1, groups[O[n]][0]))
            if O[n] != O[n - 1]: due += 1; turned = time.time()
        if turned and time.time() - turned > 4:
            turned = None; said = open(os.path.join(c['runs'], run, 'victory.log'), encoding='utf-8', errors='replace').read().count('live switches: ')
            if said < due: say('the game does not say that a switch was turned: this would compare a thing with itself. Closing it.'); subprocess.run(['taskkill', '/IM', STAGED], capture_output=True)
    run, code, gone = finish(c, label, e, p, side, old); L = read(c, run, label) if run else []
    return [dict(r, v=groups[O[r['lap'] - 1]][0]) for r in L if r['lap'] > 1], int(gone)


def keep(c, title, groups, R, extra=''):
    T = table(c, title, groups, R) + extra + '\n'; f = os.path.join(c['work'], 'RESULTS.md'); new = not os.path.exists(f)
    with open(f, 'a', encoding='utf-8') as h:
        if new: m = machine(); h.write('# Results of the improvement loop\n\n%s, %s cores, %s threads, %s GB RAM, %s, %s\nOutput %s, console profile %s. fps = the game\'s own frames. 1%% low = 1000 / mean of the slowest 1%% of frames in ms.\n' % (m.get('cpu', '?'), m.get('cores', '?'), m.get('threads', '?'), m.get('ram', '?'), '; '.join(m.get('gpu', ['?'])), m.get('os', '?'), c['resolution'], c['console']))
        h.write(T)
    print(T)


def groups_of(texts):
    G = [(t.partition(':')[0], switches(t.partition(':')[2])) for t in texts]
    if len({n for n, _ in G}) < len(G) or not all(n for n, _ in G): sys.exit('each setting needs a name of its own: "A:" "B:LARP_X=1"')
    return G


def next_tag(c, s='t'):
    f = os.path.join(c['work'], 'tags.txt'); n = int(open(f).read()) + 1 if os.path.exists(f) else 1; open(f, 'w').write(str(n)); return '%s%d' % (s, n)


def do_ab(o):
    c = config(); check() or sys.exit(1); G = groups_of(o.settings); tag = next_tag(c); R, lost = compare(c, tag, G, o.starts, o.track or c['track'])
    extra = '\n'.join('- %s against %s: **%s** (%s)' % ((n, G[0][0]) + judge([r for r in R if r['v'] == G[0][0]], [r for r in R if r['v'] == n])) for n, _ in G[1:]); keep(c, '%s: separate starts, route %s' % (tag, o.track or c['track']), G, R, extra + ('\n- THE CARD WAS LOST in %d starts' % lost if lost else ''))


def do_laps(o):
    c = config(); check() or sys.exit(1); G = groups_of(o.settings); tag = next_tag(c); R, lost = laps(c, tag, G, o.laps, o.track or c['track'])
    keep(c, '%s: one start, route %s' % (tag, o.track or c['track']), G, R, '\n'.join('- %s against %s: **%s** (%s)' % ((n, G[0][0]) + judge([r for r in R if r['v'] == G[0][0]], [r for r in R if r['v'] == n])) for n, _ in G[1:]))


def do_noise(o):
    c = config(); check() or sys.exit(1); G = [('A', {}), ('same', {})]; tag = next_tag(c, 'noise'); R, _ = compare(c, tag, G, 4, c['track']); v = [r['fps'] for r in R]
    keep(c, '%s: the same build and switches four times' % tag, G, R, '- **Nothing smaller than %.1f fps is a result on this PC** (the largest difference between two equal starts)' % (max(v) - min(v)) if len(v) > 1 else '- not enough laps')


def do_improve(o):
    c = config(); f = os.path.join(c['work'], 'improve-state.json'); S = json.load(open(f)) if os.path.exists(f) else dict(kept='', done={}); C = json.load(open(o.candidates, encoding='utf-8'))['candidates']; m = {} if o.status else machine()
    left = [x for x in C if x['name'] not in S['done'] and (not o.group or o.group in x['for'])]
    if not o.status:
        check() or sys.exit(1)
        for x in left[:o.most]:
            if x.get('direct') and 'LARP_DIRECT' not in {**switches(c['base']), **switches(S['kept'])}: say('%s: for the direct renderer only, passed over' % x['name']); continue
            if x.get('card') and not re.search(x['card'], ' '.join(m.get('gpu', [])), re.I): say('%s: not for this card, passed over' % x['name']); continue
            old = switches(S['kept']); new = {**old, **switches(x['set'])}; tag = next_tag(c, 'im'); say('== %s: %s (%s)' % (tag, x['name'], x['set']))
            R, lost = compare(c, tag, [('kept', old), ('new', new)], o.starts, o.track or c['track']); v, why = judge([r for r in R if r['v'] == 'kept'], [r for r in R if r['v'] == 'new'])
            if lost: v, why = 'failed', 'the graphics card stopped answering in %d starts; %s' % (lost, why)
            if v == 'kept': S['kept'] = words(new)
            S['done'][x['name']] = dict(verdict=v, why=why, set=x['set'], tag=tag, look=bool(x.get('look'))); json.dump(S, open(f, 'w'), indent=1)
            keep(c, '%s: candidate %s' % (tag, x['name']), [('kept', old), ('new', new)], R, '- **%s**: %s' % (v, why)); say('-> %s: %s%s' % (v, why, '. LOOK AT THE PICTURE before you play with it' if v == 'kept' and x.get('look') else ''))
            if not R: sys.exit('nothing was measured: read the logs before going on')
    print('\nkept so far: ' + (S['kept'] or 'nothing yet'))
    for v in ('kept', 'small', 'no change', 'worse', 'failed'):
        for n, d in S['done'].items():
            if d['verdict'] == v: print('  %-10s %-26s %s' % (v, n, d['why']))
    print('to try: ' + (', '.join(x['name'] for x in C if x['name'] not in S['done']) or 'none'))
    small = [d['set'] for d in S['done'].values() if d['verdict'] == 'small']
    if len(small) > 1: print('small gains may add up. Try them together:\n  python loop.py ab "kept:%s" "all:%s"' % (S['kept'], ' '.join([S['kept']] + small).strip()))


def clean(text, c):
    "takes out what names a person, a computer or a folder"
    for p in sorted({c[k] for k in ('exe', 'game', 'virage', 'work', 'shaders', 'sensors') if c.get(k)} | {os.path.dirname(c['exe'])}, key=len, reverse=True): text = re.sub(re.escape(p), '<folder>', text, flags=re.I)
    text = re.sub(r'[A-Za-z]:\\[^\s`|<>"]*', '<folder>', text)
    for n in {os.environ.get('USERNAME', ''), os.environ.get('COMPUTERNAME', ''), os.environ.get('USERDOMAIN', '')}:
        if len(n) > 2: text = re.sub(r'\b%s\b' % re.escape(n), '<name>', text, flags=re.I)
    return text


def do_report(o):
    c = config(); f = os.path.join(c['work'], 'RESULTS.md')
    if not os.path.exists(f): sys.exit('no results yet')
    p = os.path.join(c['work'], 'REPORT.md'); open(p, 'w', encoding='utf-8').write(clean(open(f, encoding='utf-8').read(), c)); print(p, '\nRead it before you post it. Search the open issues and pull requests first.')


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); s = a.add_subparsers(dest='what', required=True)
    p = s.add_parser('setup'); [p.add_argument('--' + k, default='') for k in ('exe', 'game', 'virage', 'work', 'shaders', 'settings', 'sensors')]; p.add_argument('--resolution', default='2560x1440'); p.add_argument('--console', default='series-x', choices=('series-x', 'series-s'))
    s.add_parser('check'); s.add_parser('noise'); s.add_parser('report')
    p = s.add_parser('improve'); p.add_argument('--status', action='store_true'); p.add_argument('--group', default='', help='only candidates for: cpu, ram, card, stutter'); p.add_argument('--starts', type=int, default=6); p.add_argument('--most', type=int, default=99); p.add_argument('--track', default=''); p.add_argument('--candidates', default=os.path.join(HERE, 'candidates.json'))
    p = s.add_parser('ab'); p.add_argument('settings', nargs='+'); p.add_argument('--starts', type=int, default=6); p.add_argument('--track', default='')
    p = s.add_parser('laps'); p.add_argument('settings', nargs='+'); p.add_argument('--laps', type=int, default=9); p.add_argument('--track', default='')
    p = s.add_parser('route'); p.add_argument('name'); p.add_argument('points'); p.add_argument('--hour', type=int, default=12)
    o = a.parse_args(); dict(setup=setup, check=check, noise=do_noise, improve=do_improve, ab=do_ab, laps=do_laps, route=route, report=do_report)[o.what](o)


if __name__ == '__main__': main()
