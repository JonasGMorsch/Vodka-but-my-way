#!/usr/bin/env python3
"""The other shape of a program in groups of 1,024 threads (see fewer_threads.py): parts in a row, a barrier behind each. A thread does each part for K
numbers one after the other, then goes to the barrier. What a part leaves for the next must be in the group's memory, or be the same for all threads, or be
made of the thread's number alone; else nothing is written. Wave operations see the same lanes as another wave of the larger group would have.

    python fewer_threads_row.py <program.compute.dxil> <new.dxil> [2]
SPDX-License-Identifier: GPL-3.0-or-later"""
import os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dxasm
src, to = sys.argv[1:3]; K = int(sys.argv[3]) if len(sys.argv) > 3 else 2; sys.setrecursionlimit(100000)
def bad(why): sys.exit('not of this shape: ' + why)
S = dxasm.text(src); S = S[S.index('target datalayout'):]; i = S.index('define void'); j = S.index('\n}', i); head, fn, tail = S[:i], S[i:j], S[j:]
L = fn.split('\n'); first = L[0]; name = lambda l: re.sub(r'%(\d+)\b', r'%v\1', re.split(r'  ; ', l)[0]); B = [['v0', []]]
for l in L[1:]:
    m = re.match(r'; <label>:(\d+)', l)
    if m: B.append(['v' + m[1], []])
    elif l.strip(): B[-1][1].append(name(l))
m = re.search(r'!\{i32 (\d+), i32 1, i32 1\}', tail); n = int(m[1])
# The thread's number: from its wave's first lane and its own lane (as the translator makes it), or as it is.
E = B[0][1]; k0 = None
for k, l in enumerate(E):
    if re.search(r'op\.(threadIdInGroup|flattenedThreadIdInGroup)', l): k0 = k; f = re.match(r'\s*%(\w+)', l)[1]
if k0 is None or sum(bool(re.search('hreadIdInGroup', l)) for _, c in B for l in c) != 1: bad('the thread number')
w = [re.match(p % f if '%s' in p else p, l) for p, l in ((r'\s*%%(\w+) = call i32 @dx.op.waveReadLaneFirst.i32\(i32 118, i32 %%%s\)', E[k0 + 1]),)]
if w[0]:
    a, b, c = E[k0 + 2:k0 + 5]; q = re.match(r'\s*%(\w+) = and i32 %' + w[0][1] + r', -(32|64)$', a); r = re.match(r'\s*%(\w+) = call i32 @dx.op.waveGetLaneIndex', b); t = q and r and re.match(r'\s*%(\w+) = add i32 (%' + q[1] + ', %' + r[1] + '|%' + r[1] + ', %' + q[1] + ')$', c)
    if not t: bad('how the thread number is made')
    tid, known = t[1], k0 + 5
else: tid, known = f, k0 + 1
# Parts: cut behind each barrier. Each piece of a block is a block; what the whole block jumped to, its last piece does.
P = [[]]; lastof = {}
for x, (b, c) in enumerate(B):
    cut = [k for k, l in enumerate(c) if '@dx.op.barrier' in l]; c0 = known if x == 0 else 0; nme = b if x else 'v0p'
    for z, k in enumerate(cut):
        P[-1].append([nme, c[c0:k], c[k]]); P.append([]); c0 = k + 1; nme = b + 'q' + str(z)
    P[-1].append([nme, c[c0:], None]); lastof[b] = nme
where = {b: r for r, p in enumerate(P) for b, _, _ in p}; D = {}
for r, p in enumerate(P):
    for b, c, _ in p:
        for l in c:
            d = re.match(r'\s*%(\w+) = (.*)', l)
            if d: D[d[1]] = (r, d[2])
firstof = lambda b: 'v0p' if b == 'v0' else b
for r, p in enumerate(P):
    for b, c, bar in p:
        if bar: continue
        for g in re.findall(r'label %(\w+)', c[-1]):
            if where[firstof(g)] != r: bad('a way from part %d into part %d' % (r, where[firstof(g)]))
    if r < len(P) - 1 and p[-1][2] is None: bad('part %d does not end in a barrier' % r)
used = lambda x: [u for u in re.findall(r'%(\w+)', x) if u in D or u == tid]; memo = {}
def differs(v):
    if v == tid: return True
    if v in memo: return memo[v]
    r = D[v][1]; memo[v] = True
    memo[v] = bool(re.match(r'phi|load|atomicrmw', r) or re.search(r'@dx\.op\.(wave|quad|atomic|.*hreadId|bufferUpdate)', r)) or any(differs(u) for u in used(r)); return memo[v]
def chain(v, all):
    if v == tid or not differs(v) or v in all: return all
    r = D[v][1]
    if not re.match(r'(shl|add|sub|and|or|xor|lshr|mul|icmp|select|getelementptr) ', r): bad('%%%s = %s goes from one part into another' % (v, r[:100]))
    for u in used(r): chain(u, all)
    all.append(v); return all
O = [first, 'v0:'] + E[:known] + ['  br label %H0']; count = 0
for r, p in enumerate(P):
    need = []
    for b, c, _ in p:
        for l in c:
            for u in used(l.split(' = ', 1)[-1] if re.match(r'\s*%\w+ = ', l) else l):
                if u != tid and D[u][0] != r: chain(u, need)
    count += len(need); mine = lambda l: re.sub(r'%(\w+)\b', lambda m: '%%r%d%s' % (r, m[1]) if m[1] == tid or m[1] in need else m[0], l)
    turn = ['  %%k%dn = add i32 %%k%d, 1' % (r, r), '  %%k%de = icmp eq i32 %%k%dn, %d' % (r, r, K), '  br i1 %%k%de, label %%X%d, label %%H%d' % (r, r, r)]
    O += ['', 'H%d:' % r, '  %%k%d = phi i32 [ 0, %%%s ], [ %%k%dn, %%T%d ]' % (r, 'v0' if r == 0 else 'X%d' % (r - 1), r, r), '  %%o%d = mul i32 %%k%d, %d' % (r, r, n // K), '  %%r%d%s = add i32 %%%s, %%o%d' % (r, tid, tid, r)] + [mine('  %' + v + ' = ' + D[v][1]) for v in need] + ['  br label %' + p[0][0]]
    for b, c, bar in p:
        O += ['', b + ':']
        for l in c:
            if '= phi' in l: l = re.sub(r'(, %)(\w+)( \])', lambda m: m[1] + lastof[m[2]] + m[3], l)
            l = re.sub(r'label %v0\b', 'label %v0p', l); O.append('  br label %%T%d' % r if l.strip() == 'ret void' else mine(l))
        if bar: O.append('  br label %%T%d' % r)
    O += ['', 'T%d:' % r] + turn + ['', 'X%d:' % r] + ([p[-1][2], '  br label %%H%d' % (r + 1)] if r < len(P) - 1 else ['  ret void'])
tail = tail[:m.start()] + '!{i32 %d, i32 1, i32 1}' % (n // K) + tail[m.end():]
new = dxasm.sign(dxasm.assemble(head + '\n'.join(O) + tail)); open(to, 'wb').write(new); print('%s: %d threads in place of %d, %d each, %d parts, %d values made again; %d bytes' % (src, n // K, n, K, len(P), count, len(new)))
