#!/usr/bin/env python3
"""The same program with another order inside its blocks, so that fewer values wait for their use at a time: for one that spills a few registers.
What touches memory, other threads or the wave stays in its order; plain arithmetic goes where the least is alive. No operation is added, changed or left out.

    python less_waiting.py <program.dxil> <new.dxil> [seed]
SPDX-License-Identifier: GPL-3.0-or-later"""
import random, re, sys
import dxasm
src, to = sys.argv[1:3]; rnd = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 0); seed = int(sys.argv[3]) if len(sys.argv) > 3 else 0
S = dxasm.text(src); S = S[S.index('target datalayout'):]; i = S.index('define void'); j = S.index('\n}', i); head, fn, tail = S[:i], S[i:j], S[j:]
L = fn.split('\n'); first = L[0]; name = lambda l: re.sub(r'%(\d+)\b', r'%v\1', re.split(r'  ; ', l)[0]); B = [['v0', []]]
for l in L[1:]:
    m = re.match(r'; <label>:(\d+)', l)
    if m: B.append(['v' + m[1], []])
    elif l.strip(): B[-1][1].append(name(l))
PURE = re.compile(r'(add|sub|mul|and|or|xor|shl|lshr|ashr|udiv|urem|fadd|fsub|fmul|fdiv|icmp|fcmp|select|bitcast|uitofp|sitofp|fptoui|fptosi|zext|sext|trunc|getelementptr|extractvalue) |call \S+ @dx\.op\.(unary|binary|tertiary|isSpecialFloat|legacyF)')
D = {}; U = {}
for b, c in B:
    for l in c:
        m = re.match(r'\s*%(\w+) = (.*)', l); ops = {u for u in re.findall(r'%(\w+)', m[2] if m else l)}
        if m: D[m[1]] = (b, m[2])
        for u in ops: U.setdefault(u, []).append((b, l))
wide = lambda v: 0 if v not in D or re.match(r'(icmp|fcmp|phi i1|select i1 \S+, i1|and i1|or i1|xor i1)', D[v][1]) or 'Handle' in D[v][1][:40] else 4 if 'ResRet' in D[v][1][:40] else 1
out = [first]
for b, c in B:
    phis = [l for l in c if '= phi' in l]; c = c[len(phis):]; last = c[-1]; c = c[:-1]; n = len(c); d = [None] * n; need = [set() for _ in c]; at = {}
    for k, l in enumerate(c):
        m = re.match(r'\s*%(\w+) = ', l)
        if m: d[k] = m[1]; at[m[1]] = k
    before = None
    for k, l in enumerate(c):
        r = re.sub(r'^\s*%\w+ = ', '', l).strip(); need[k] = {at[u] for u in re.findall(r'%(\w+)', r) if u in at}
        if not PURE.match(r):
            if before is not None: need[k].add(before)
            before = k
    users = [set() for _ in c]
    for k, q in enumerate(need):
        for x in q: users[x].add(k)
    # from the end: what is alive behind this place; next goes what ends the most lives upwards (its result) and begins the fewest (what it needs)
    outer = {u for u in D if u in at and any(x[0] != b or '= phi' in x[1] or x[1] is last for x in U.get(u, []))}
    alive = set(outer) | {u for u in re.findall(r'%(\w+)', last) if u in at}; left = [len(x) for x in users]; ready = [k for k in range(n) if not left[k]]; order = []; ops = [{u for u in re.findall(r'%(\w+)', re.sub(r'^\s*%\w+ = ', '', l)) if u in D} for l in c]; here = set(alive)
    while ready:
        def cost(k):
            gain = -wide(d[k]) if d[k] and d[k] in here else 0
            new = sum(wide(u) for u in ops[k] if u in at and u not in here)
            return (new + gain, -k if seed % 4 < 2 else -max((order.index(x) if x in order else 0) for x in users[k]) if users[k] else 0, rnd.random() if seed > 3 else 0)
        k = min(ready, key=cost) if n < 1500 else max(ready); ready.remove(k); order.append(k); here.discard(d[k]); here |= {u for u in ops[k] if u in at}
        for x in need[k]:
            left[x] -= 1
            if not left[x]: ready.append(x)
    assert len(order) == n
    out += ([''] if b != 'v0' else []) + [b + ':'] + phis + [c[k] for k in reversed(order)] + [last]
new = dxasm.sign(dxasm.assemble(head + '\n'.join(out) + tail)); open(to, 'wb').write(new)
