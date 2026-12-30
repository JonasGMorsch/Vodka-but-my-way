import subprocess, time, re
def snap():
    out = subprocess.run(['powershell', '-NoProfile', '-Command',
        "(Get-Process victory -ErrorAction SilentlyContinue).Threads | ForEach-Object { '{0} {1}' -f $_.Id, $_.TotalProcessorTime.TotalMilliseconds }"],
        capture_output=True, text=True).stdout
    d = {}
    for l in out.splitlines():
        m = re.match(r'(\d+) ([\d.]+)', l.strip())
        if m: d[int(m.group(1))] = float(m.group(2))
    return d
a = snap(); time.sleep(30); b = snap()
rows = []
for tid, ms in b.items():
    if tid in a:
        rows.append((ms - a[tid], tid))
rows.sort(reverse=True)
print('top threads by CPU-ms in 30s window (30000 = 1 full core):')
for ms, tid in rows[:12]:
    print('  tid=%d  %7.0f ms  (%4.1f%% of a core)' % (tid, ms, ms / 300))
print('total threads:', len(b), 'sum: %.0f ms' % sum(ms for ms, _ in rows))
