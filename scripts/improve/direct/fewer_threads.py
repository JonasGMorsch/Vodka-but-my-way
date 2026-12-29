#!/usr/bin/env python3
"""Programs in groups of 1,024 threads that spill registers into the card's memory, with a quarter of the threads that do four each.

AMD's driver keeps a whole group on one unit of the card at once: 1,024 threads leave each 64 registers, whatever a program needs. This is for the shape of
the game's hit tests: every thread looks at some triangles and writes its best hit into the group's memory (A); a knock-out round, one step behind each
barrier, in which thread t < s takes the better one of t and t + s (B); thread 0 writes the result (C). Between the barriers a thread's work does not touch
another's, so one thread can do that of four one after the other. The script checks the shape, and that nothing which differs from thread to thread goes
from one part into the next but through the group's memory; else it writes nothing.

    python fewer_threads.py <program.compute.dxil> <new.dxil> [4]
SPDX-License-Identifier: GPL-3.0-or-later"""
import os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dxasm
src, to = sys.argv[1:3]; K = int(sys.argv[3]) if len(sys.argv) > 3 else 4
S = dxasm.text(src); S = S[S.index('target datalayout'):]                                  # (what dxc prints in front of the module is only for people)
i = S.index('define void'); j = S.index('\n}', i); head, fn, tail = S[:i], S[i:j], S[j:]
L = [re.sub(r'\s+; preds = .*', '', l) for l in fn.split('\n')]; first, L = L[0], L[1:]
def bad(why): sys.exit('not of this shape: ' + why)
# Names in the place of numbers: then nothing has to be counted anew.
name = lambda l: re.sub(r'%(\d+)\b', r'%v\1', re.split(r'  ; ', l)[0])
B = [['v0', []]]
for l in L:
    m = re.match(r'; <label>:(\d+)', l)
    if m: B.append(['v' + m[1], []])
    elif l.strip(): B[-1][1].append(name(l))
at = {b: n for n, (b, _) in enumerate(B)}; code = dict(B); target = lambda l: re.findall(r'label %(\w+)', l)
bar = [b for b, c in B if any('@dx.op.barrier' in l for l in c)]
if len(bar) != 2: bad('%d barriers' % len(bar))
end, latch = bar; T = [re.match(r'\s*%(\w+) = call i32 @dx.op.threadIdInGroup', l) for l in code['v0']]; tid = [m[1] for m in T if m]
if len(tid) != 1 or sum('threadIdInGroup' in l for _, c in B for l in c) != 1: bad('the thread number')
tid = tid[0]
if '@dx.op.barrier' not in code[end][-2] or len(target(code[end][-1])) != 1: bad('the end of the first part')
step = target(code[end][-1])[0]; body = [b for b, _ in B[at[step]:at[latch]]]; after = [b for b, _ in B[at[latch]:]]; before = [b for b, _ in B[:at[end] + 1]]
if B[at[end] + 1][0] != step or target(code[latch][-1])[1:] != [step] or '@dx.op.barrier' not in code[latch][0]: bad('the knock-out round')
for part in (before, body, after):
    for b in part:
        out = set(target(code[b][-1])) - set(part)
        if out - ({step} if part is before else {latch} if part is body else {step}): bad('a way out of a part: %s %s' % (b, out))
if any(re.search(r'waveRead|waveActive|quad|atomic|@dx.op.(raw)?[bB]ufferStore|textureStore', l) for b in before + body for l in code[b]): bad('a part has effects of its own')
D = {}
for b, c in B:
    for l in c:
        m = re.match(r'\s*%(\w+) = (.*)', l)
        if m: D[m[1]] = (b, m[2])
used = lambda r: [u for u in re.findall(r'%(\w+)', r) if u in D]
# What differs from thread to thread: made of the thread's number or of the group's memory, or chosen by the way taken (a phi, but where all agree).
memo = {}
def differs(v):
    if v in memo: return memo[v]
    b, r = D[v]; memo[v] = True
    memo[v] = v == tid or 'addrspace(3)*' in r and r.startswith('load') or r.startswith('phi') or any(differs(u) for u in used(r)); return memo[v]
sys.setrecursionlimit(100000)
# The addresses of the thread's own places, made in the last block of A, are made again in B from the number it works for there.
chain = []
def again(v):
    b, r = D[v]
    if v == tid or v in chain or not differs(v): return
    if b != end or not re.match(r'(shl|add|sub|and|or|lshr|mul|getelementptr) ', r): bad('%%%s = %s goes from the first part into the round' % (v, r[:90]))
    [again(u) for u in used(r)]; chain.append(v)
for b in body:
    for l in code[b]:
        r = l.split(' = ', 1)[-1]
        if '= phi' in l and b == step: continue
        for u in used(r):
            if D[u][0] in before: again(u)
for b in after:
    for l in code[b]:
        for u in used(l.split(' = ', 1)[-1]):
            if D[u][0] in before + body and differs(u) and not (u == tid or D[u][0] == step and '= phi' in '= ' + D[u][1]): bad('%%%s goes into the last part' % u)
zero = [l for b in after for l in code[b] if re.search(r'%' + tid + r'\b', l)]
if len(zero) != 1 or not re.search(r'icmp eq i32 (0, %' + tid + '|%' + tid + r', 0)$', zero[0]): bad('the last part asks for other threads than the first')
m = re.search(r'!\{i32 (\d+), i32 1, i32 1\}', tail); n = int(m[1])
if n % K or K & K - 1: bad('%d threads' % n)
O = [first, 'v0:', '  %lane = call i32 @dx.op.threadIdInGroup.i32(i32 95, i32 0)', '  %of = mul i32 %lane, ' + str(K), '  br label %A', '', 'A:', '  %k = phi i32 [ 0, %v0 ], [ %k1, %' + end + ' ]', '  %' + tid + ' = add i32 %of, %k']
pred = lambda l, a, b: re.sub(r'(\[ [^\]]*, )%' + a + r' \]', r'\1%' + b + ' ]', l) if '= phi' in l else l
for b in before:
    if b != 'v0': O += ['', b + ':']
    c = [pred(l, 'v0', 'A') for l in code[b] if 'threadIdInGroup' not in l]
    O += c if b != end else c[:-2] + ['  %k1 = add i32 %k, 1', '  %kd = icmp eq i32 %k1, ' + str(K), '  br i1 %kd, label %A9, label %A', '', 'A9:', c[-2], c[-1]]
mine = lambda l: re.sub(r'%(\w+)\b', lambda m: '%t' + m[1] if m[1] in chain or m[1] == tid else m[0], l)
for b in body:
    c = code[b]
    if b == step:
        phis = [l for l in c if '= phi' in l]; c = c[len(phis):]
        O += ['', step + ':'] + [pred(l, end, 'A9') for l in phis] + ['  br label %B', '', 'B:', '  %j = phi i32 [ 0, %' + step + ' ], [ %j1, %B9 ]', '  %t' + tid + ' = add i32 %of, %j'] + [mine('  %' + v + ' = ' + D[v][1]) for v in chain]
    else: O += ['', b + ':']
    O += [mine(pred(l, step, 'B')).replace('label %' + latch, 'label %B9') for l in c]
O += ['', 'B9:', '  %j1 = add i32 %j, 1', '  %jd = icmp eq i32 %j1, ' + str(K), '  br i1 %jd, label %' + latch + ', label %B']
for b in after: O += ['', b + ':'] + [re.sub(r'%' + tid + r'\b', '%lane', l) for l in code[b]]
tail = tail[:m.start()] + '!{i32 %d, i32 1, i32 1}' % (n // K) + tail[m.end():]
new = dxasm.assemble(head + '\n'.join(O) + tail)
new = dxasm.sign(new) if hasattr(dxasm, 'sign') else new
open(to, 'wb').write(new); print('%s: %d threads in place of %d, %d each; %d values made again in the round; %d bytes' % (src, n // K, n, K, len(chain), len(new)))
