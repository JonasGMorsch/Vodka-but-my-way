"""Microcode + real CPU clock check (no game). Busy-loops N worker processes for 8 s and samples
% Processor Performance (x 2.3 GHz base = real clock). Usage: py clockcheck.py [label]
Fast box (PEI unlock working) should show a much higher all-core clock than stock ~2.7-2.8 GHz."""
import multiprocessing as mp, subprocess, sys, time, winreg

def burn(t_end):
    x = 0
    while time.time() < t_end:
        x += 1

def perf(seconds=5):
    out = subprocess.run(['powershell', '-NoProfile', '-Command',
        f"(Get-Counter '\\Processor Information(_Total)\\% Processor Performance' -SampleInterval 1 -MaxSamples {seconds}).CounterSamples.CookedValue"],
        capture_output=True, text=True).stdout.split()
    v = [float(s.replace(',', '.')) for s in out if s.strip()]
    return sum(v) / len(v) if v else float('nan')

def microcode():
    k = winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r'HARDWARE\DESCRIPTION\System\CentralProcessor\0')
    cur = winreg.QueryValueEx(k, 'Update Revision')[0]
    prev = winreg.QueryValueEx(k, 'Previous Update Revision')[0]
    h = lambda b: hex(int.from_bytes(bytes(b)[4:8] if len(b) >= 8 else bytes(b), 'little')) if b else '?'
    return bytes(cur).hex(' '), bytes(prev).hex(' ')

if __name__ == '__main__':
    label = sys.argv[1] if len(sys.argv) > 1 else ''
    cur, prev = microcode()
    print(f'{label} microcode Update Revision [{cur}]  Previous (BIOS) [{prev}]')
    for n in (1, 8, 36):
        t_end = time.time() + 8
        ps = [mp.Process(target=burn, args=(t_end,)) for _ in range(n)]
        [p.start() for p in ps]
        time.sleep(1.5)
        pct = perf(5)
        [p.join() for p in ps]
        print(f'{label} {n:2d} busy threads: {pct:6.1f}% of base = {pct / 100 * 2.3:.2f} GHz')
        time.sleep(2)
