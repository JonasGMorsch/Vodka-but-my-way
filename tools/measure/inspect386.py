"""Report: R386 overlap/LIVE texture lines and light log, each with its frame; R383 phone pngs."""
import re, sys, os, bisect
L = '@WORK@/victory-cache/logs/'
run = sys.argv[1] if len(sys.argv) > 1 else 'run386'
ansi = re.compile(r'\x1b\[[0-9;]*m')
ts = re.compile(r'^(\S+Z)')
frames = []  # (timestamp, frame)
rows = []
for raw in open(L + run + '.err', encoding='utf-8', errors='replace'):
    s = ansi.sub('', raw).rstrip()
    m = ts.match(s)
    if not m:
        continue
    t = m.group(1)
    f = re.search(r'light (?:records|filters) frame (\d+)', s)
    if f:
        frames.append((t, int(f.group(1))))
    rows.append((t, s))
times = [t for t, _ in frames]
def frame_at(t):
    i = bisect.bisect_right(times, t) - 1
    return f'frame {frames[i][1]}' if i >= 0 else 'loading (before the light log starts)'
out = [f'# {run}: what to look at, by frame\n']
out.append('## Textures on top of a drawn screen (overlap log)\n')
out.append('Each line: when it happened, the texture the game reads, the screen the GPU draws under it.\n')
seen = set()
for t, s in rows:
    if 'overlaps a texture the host draws' in s or 'copied from it every frame' in s:
        body = s.split(': ', 1)[-1].split('draws: ')[-1]
        if body in seen:
            continue
        seen.add(body)
        out.append(f'- {frame_at(t)} ({t[11:19]}): {body}')
out.append('\n## Lights near the camera, per frame (cafe = camera near -1293, 400, 2)\n')
last = None
for t, s in rows:
    m = re.search(r'light records frame (\d+): (\d+) records, (\d+) within 15 m of camera \[([^\]]*)\]', s)
    if m:
        key = (m.group(2), m.group(3), m.group(4))
        if key != last:
            out.append(f'- frame {m.group(1)}: {m.group(2)} lights, {m.group(3)} within 15 m, camera [{m.group(4)}]')
            last = key
out.append('\n## Phone pictures already on disk (R383, same build line, frames + png)\n')
cap = L + 'run383_capture/'
if os.path.isdir(cap):
    for n in sorted(os.listdir(cap)):
        if re.match(r'frame-\d+\.png$', n) or '736x1280' in n or '512x1024' in n:
            out.append(f'- {cap}{n}')
dst = f'@WORK@/victory-cache/reports/{run}-inspect.md'
open(dst, 'w', encoding='utf-8').write('\n'.join(out) + '\n')
print(dst, len(out))
