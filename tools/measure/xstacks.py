# Parses "xperf -a dumper -symbols" SampledProfile + Stack lines -> per-sample stacks for victory.exe.
import sys, collections, re
path = sys.argv[1]
samples = {}   # (ts,tid) -> (thread start image fn, leaf)
stacks = collections.defaultdict(list)
for l in open(path, errors='replace'):
    p = [x.strip() for x in l.split(',')]
    if p[0] == 'SampledProfile' and len(p) > 7 and 'victory.exe' in p[2]:
        samples[(p[1], p[3])] = p[6]
    elif p[0] == 'Stack' and len(p) > 5 and p[1] != 'TimeStamp':
        stacks[(p[1], p[2])].append(p[5])
out = []
for k, start in samples.items():
    out.append((k[1], start, stacks.get(k, [])))
import pickle; pickle.dump(out, open(path + '.pkl', 'wb'))
print('victory samples', len(out), 'with stacks', sum(1 for o in out if o[2]))
