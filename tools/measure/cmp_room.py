"""Compare runs on transit + prison fps, texture queue waiting, and VRAM.
Usage: py cmp_room.py run192 run193
"""
import re, sys, statistics

ANSI = re.compile(r'\x1b\[[0-9;]*m')
FRAME = re.compile(r'(\d\d:\d\d:\d\d)\.\d+Z\s+INFO victory_gpu::host: (\d+\.\d+) fps, (\d+\.\d+) ms/frame \(([\d.]+) preparing.*?\), (\d+) draws')
QUEUE = re.compile(r'(\d\d:\d\d:\d\d)\.\d+Z.*textures picked by index, the queue: (\d+) slots, (\d+) of them due \(the oldest written (\d+) frames ago\), (\d+) waiting for their memory')
LANE = re.compile(r'that thread worked ([\d.]+) ms')
IDLE = re.compile(r"nothing of ours queued ([\d.]+) ms \(the card about (\d+)% busy")


def med(v):
    return round(statistics.median(v), 1) if v else None


for nn in sys.argv[1:]:
    rows, queue, lane, busy = [], [], [], []
    band = None
    for line in open(rf'@WORK@\victory-cache\logs\{nn}.err', encoding='utf-8', errors='replace'):
        line = ANSI.sub('', line)
        m = FRAME.search(line)
        if m:
            draws = int(m.group(5))
            band = 'boot' if draws < 20 else 'transit' if draws < 4000 else 'prison' if draws <= 7500 else 'deep'
            rows.append((band, float(m.group(2)), float(m.group(4))))
            continue
        m = QUEUE.search(line)
        if m and band:
            queue.append((band, int(m.group(5)), int(m.group(4))))
            continue
        m = LANE.search(line)
        if m and band == 'prison':
            lane.append(float(m.group(1)))
        m = IDLE.search(line)
        if m and band == 'prison':
            busy.append(int(m.group(2)))
    print(f'== {nn}')
    for b in ['transit', 'prison']:
        f = [r[1] for r in rows if r[0] == b]
        p = [r[2] for r in rows if r[0] == b]
        q = [x[1] for x in queue if x[0] == b]
        o = [x[2] for x in queue if x[0] == b]
        print(f'  {b:8s} n={len(f):3d} fps med {med(f)} min {min(f) if f else None} prep {med(p)} | waiting-for-memory med {med(q)} max {max(q) if q else None} | oldest due med {med(o)}')
    print(f'  prison lane {med(lane)} ms, card busy {med(busy)}%')
    try:
        us = open(rf'@WORK@\victory-cache\logs\{nn}.usage', encoding='utf-8', errors='replace').read()
        d = [float(x) for x in re.findall(r'D=([\d.]+)', us) if float(x) > 0]
        s = [float(x) for x in re.findall(r'S=([\d.]+)', us) if float(x) > 0]
        print(f'  dedicated max {max(d) if d else None} GB, shared max {max(s) if s else None} GB')
    except OSError:
        pass
