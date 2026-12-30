"""Port the per-draw target dump (ours capture.rs after_draw / save_draw_dumps, draw.rs calls) into guest."""
O = '@WORK@/victory-fork-privado-AMD-BR-main/crates/victory-gpu/src/'
M = '@WORK@/guest-src/d3d12/crates/leonida-gpu/src/'
ours = open(O + 'capture.rs', encoding='utf-8').read()
cap = open(M + 'capture.rs', encoding='utf-8').read()
assert 'fn after_draw' not in cap
i = ours.index('/// Per-draw dump (`VICTORY_DRAW_DUMP')
j = ours.index('/// At the present of frame `frame`: saves the noted targets.')
block = ours[i:j].replace('VICTORY_DRAW_DUMP', 'LEONIDA_DRAW_DUMP')
a = '/// At the present of frame `frame`: saves the noted targets.\npub(crate) fn dump_targets(frame: u64) {\n'
assert cap.count(a) == 1
cap = cap.replace(a, block + a + '    save_draw_dumps(frame);\n')
open(M + 'capture.rs', 'w', encoding='utf-8', newline='').write(cap)
d = open(M + 'draw.rs', encoding='utf-8').read().split('\n')
out = []
n = 0
for l in d:
    out.append(l)
    s = l.strip()
    if s in ('self.drew(crate::pipeline::host_pipeline(self.pipeline as This));', 'self.drew(Some(p));'):
        ind = l[:len(l) - len(l.lstrip())]
        out.append(ind + '#[cfg(feature = "diagnostics")]')
        out.append(ind + 'crate::capture::after_draw(list, &self.targets, crate::pipeline::host_pipeline(self.pipeline as This));')
        n += 1
open(M + 'draw.rs', 'w', encoding='utf-8', newline='').write('\n'.join(out))
print('ported, draw sites', n)
