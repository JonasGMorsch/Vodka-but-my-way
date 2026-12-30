"""Cores spent (inclusive: anywhere on the sampled stack) in chosen functions, for one process,
from `xperf -a dumper -symbols` texts; one column per dump. Also: title-thread vs larp-thread split.
usage: py -I xperf_compare_funcs.py <dump>:<process.exe> [<dump>:<process.exe> ...]"""
import sys, collections
WATCH = [
    ('list calls translated (larp_gpu::list::*)', 'larp_gpu::list::'),
    ('  draw::State::bind', 'larp_gpu::draw::State::bind'),
    ('  HostList::marker', 'larp_gpu::host::HostList::marker'),
    ('  string formatting (fmt::format_inner)', 'alloc::fmt::format::format_inner'),
    ('deferred translation (list::thin::)', 'larp_gpu::list::thin::'),
    ('heap feed (heapfeed::written)', 'larp_gpu::heapfeed::written'),
    ('mutex waits (Mutex::lock_contended)', 'Mutex::lock_contended'),
    ('WaitOnAddress', 'WaitOnAddress'),
    ('console instruction emulation', 'larp_loader::console_insn::emulate'),
    ('  VirtualQuery', 'KernelBase.dll!VirtualQuery'),
    ('APU Opus decode (apu::decode_into_scratch)', 'larp_hle::modules::apu::decode_into_scratch'),
    ('DSP (dsp::XDspSubmitCommand)', 'larp_hle::modules::dsp::XDspSubmitCommand'),
    ('AMD driver (amdxc64)', 'amdxc64.dll'),
    ('D3D12Core', 'D3D12Core.dll'),
]
def load(path, proc):
    proc = proc.lower(); total = 0; t0 = t1 = None
    hits = collections.Counter(); title = 0; pending = False; seen = set(); start = {}
    with open(path, encoding='utf-8', errors='replace') as fh:
        for line in fh:
            s = line.lstrip()
            if s.startswith('SampledProfile,'):
                p = [x.strip() for x in s.split(',')]
                pending = len(p) >= 8 and p[1].isdigit() and proc + ' (' in p[2].lower()
                if pending:
                    ts = int(p[1]); t0 = ts if t0 is None else t0; t1 = ts; total += 1; seen = set()
                    if p[6].startswith('larp-image'): title += 1
                    for i, (_, key) in enumerate(WATCH):
                        if key in p[7]: seen.add(i); hits[i] += 1
            elif s.startswith('Stack,') and pending:
                p = s.split(',', 5)
                if len(p) < 6: continue
                f = p[5]
                for i, (_, key) in enumerate(WATCH):
                    if i not in seen and key in f: seen.add(i); hits[i] += 1
            else:
                pending = False
    span = (t1 - t0) / 1e6 * 1000
    return total / span, title / span, {i: hits[i] / span for i in range(len(WATCH))}
cols = [load(*a.rsplit(':', 1)) for a in sys.argv[1:]]
names = [a.rsplit(':', 1)[0] for a in sys.argv[1:]]
print('| cores (1 kHz samples, 5 s) | ' + ' | '.join(names) + ' |')
print('|---|' + '---|' * len(cols))
print('| whole process | ' + ' | '.join(f'{c[0]:.2f}' for c in cols) + ' |')
print('| threads started by the title | ' + ' | '.join(f'{c[1]:.2f}' for c in cols) + ' |')
for i, (label, _) in enumerate(WATCH):
    print(f'| {label} | ' + ' | '.join(f'{c[2][i]:.2f}' for c in cols) + ' |')
