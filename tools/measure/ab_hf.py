"""#3859 heap-feed A/B (12/08, larp-hf, CPU-bound 848x480): per run, over the standing window (local times,
logs are UTC = local + 3 h), with the CPU-trace stretch skipped:
- fps, ms/frame, ms preparing, draws, card busy from the 5 s frame lines;
- present-interval percentiles (the 5 s "times between presents" lines: median of each window's p50/p95/p99, and the max);
- the A/B counter lines: sends, copies, announced pieces per frame; writers_done calls and waits, the wait histogram
  (summed counts) and the max wait.
usage: py -I ab_hf.py"""
import re, os, statistics as st, datetime as dt

LD = r'@WORK@\runners\Larp-amd124\logs'
DAY = '2026-12-08'
# name, log, stand from, stand to, (trace from, trace to) - local times
RUNS = [
    ('1 OFF', 'play-hf-4k-defer0-unlocked0-1-OFF-20261208-174643.log', '17:42:00', '17:46:20', ('17:43:24', '17:43:57')),
    ('2 ON', 'play-hf-4k-defer0-unlocked1-2-ON-20261208-175444.log', '17:48:25', '17:54:20', ('17:51:25', '17:51:58')),
    ('3 ON', 'play-hf-4k-defer0-unlocked1-3-ON-20261208-180335.log', '17:58:45', '18:03:10', ('18:00:15', '18:00:47')),
    ('4c OFF', 'play-hf-4k-defer0-unlocked0-4-OFF-20261208-182155.log', '18:15:30', '18:21:30', ('18:18:35', '18:19:09')),
]
ANSI = re.compile(r'\x1b\[[0-9;]*m')
TS = re.compile(r'^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)\.\d+Z')


def local(ts):
    return dt.datetime.fromisoformat(ts) - dt.timedelta(hours=3)


def t(s):
    return dt.datetime.fromisoformat(f'{DAY}T{s}')


BUCKETS = ['<10us', '<100us', '<1ms', '<10ms', '>=10ms']
for name, log, a, b, skip in RUNS:
    a, b, s0, s1 = t(a), t(b), t(skip[0]), t(skip[1])
    frame, pres, ab = [], [], []
    for line in open(os.path.join(LD, log), encoding='utf-8', errors='replace'):
        line = ANSI.sub('', line)
        m = TS.match(line)
        if not m:
            continue
        when = local(m.group(1))
        if not (a <= when <= b) or (s0 <= when <= s1):
            continue
        if m2 := re.search(r'host: ([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) ms preparing.*?(\d+) draws/frame.*?card about (\d+)% busy', line):
            frame.append(tuple(float(x) for x in m2.groups()))
        elif m2 := re.search(r'times between presents over (\d+) frames: shortest [\d.]+ ms, median ([\d.]+), 95th percentile ([\d.]+), 99th ([\d.]+), longest ([\d.]+)', line):
            pres.append(tuple(float(x) for x in m2.groups()))
        elif m2 := re.search(r'heap feed A/B per frame: ([\d.]+) sends, ([\d.]+) copies sent from ([\d.]+) announced pieces; writers_done ([\d.]+) calls,\s+([\d.]+) waited \(mean ([\d.]+) us, max ([\d.]+) us since the last line; waits <10us (\d+) <100us (\d+) <1ms (\d+) <10ms (\d+) >=10ms (\d+)\)', line):
            ab.append(tuple(float(x) for x in m2.groups()))
    mean = lambda i, rows: st.mean(r[i] for r in rows)
    print(f'== {name}: {len(frame)} frame lines, {len(pres)} present lines, {len(ab)} counter lines')
    print(f'  fps {mean(0, frame):.2f} (5 s range {min(r[0] for r in frame):.1f}-{max(r[0] for r in frame):.1f}), '
          f'{mean(1, frame):.1f} ms/frame, preparing {mean(2, frame):.2f} ms, draws {mean(3, frame):.0f}, card busy {mean(4, frame):.0f}%')
    print(f'  presents (title frames): median of windows p50 {st.median(r[1] for r in pres):.1f} ms, p95 {st.median(r[2] for r in pres):.1f}, '
          f'p99 {st.median(r[3] for r in pres):.1f}; worst window p99 {max(r[3] for r in pres):.1f}, longest {max(r[4] for r in pres):.1f} ms')
    hist = [int(sum(r[7 + i] for r in ab)) for i in range(5)]
    waited = sum(hist)
    calls_pf = mean(3, ab)
    print(f'  per frame: {mean(0, ab):.1f} sends, {mean(1, ab):.0f} copies sent from {mean(2, ab):.0f} pieces; '
          f'writers_done {calls_pf:.1f} calls, {mean(4, ab):.2f} waited')
    print(f'  waits: {waited} past zero spins; ' + ', '.join(f'{k} {v}' for k, v in zip(BUCKETS, hist))
          + f'; max {max(r[6] for r in ab):.1f} us')
