"""Build to-team/fg-cpu-pack-20261202: frame generation (FSR PC + AMD FG) port for rdna3-tester's 02-12 tree + CPU-native starter."""
import os, shutil, re, sys
O = r'@WORK@\victory-fork-privado-AMD-BR-main'
P = r'@WORK@\to-team\fg-cpu-pack-20261202'
if os.path.exists(P):
    sys.exit('pack exists: ' + P)
def cp(rel, dst):
    d = os.path.join(P, dst, rel); os.makedirs(os.path.dirname(d), exist_ok=True); shutil.copy2(os.path.join(O, rel), d)
for rel in ['crates/victory-gpu/src/framegen.rs', 'crates/victory-gpu/src/framegen/camera.rs', 'crates/victory-gpu/src/external.rs',
            'crates/victory-hle/src/modules/fidelityfx.rs']:
    cp(rel, '01-framegen/new-files')
for rel in ['crates/victory-loader/src/cpu_native.rs']:
    cp(rel, '02-cpu-native/new-files')
for rel in ['crates/victory-loader/src/console_insn.rs', 'crates/victory-loader/src/console_insn_decode.rs']:
    cp(rel, '02-cpu-native/reference-unchanged')
def lines(rel):
    return open(os.path.join(O, rel), encoding='utf8').read().split('\n')
def hunk(rel, ranges, note):
    L = lines(rel); out = [f'// FILE: {rel}', f'// {note}', '']
    for a, b, why in ranges:
        out += [f'// ---- ours {rel}:{a}-{b}  ({why})'] + L[a - 1:b] + ['']
    return '\n'.join(out)
def find(rel, pat, start=1):
    L = lines(rel)
    for i in range(start - 1, len(L)):
        if re.search(pat, L[i]): return i + 1
    raise SystemExit(f'not found {pat} in {rel}')
H = os.path.join(P, '01-framegen', 'hunks'); os.makedirs(H)
host = 'crates/victory-gpu/src/host.rs'
a = find(host, r'/// AMD frame generation, when on'); b = find(host, r'^fn framegen_ahead', a) + 3
c = find(host, r'if let Some\(fg\) = &mut p.framegen \{', b)
d = find(host, r'Frame generation presents through its proxy', c)
e = find(host, r'Frame generation reads the last submitted upscale', d)
f = find(host, r'if generated && let Some\(fg\)', e)
g = find(host, r'let \(swap_chain, framegen\) = match crate::framegen::enabled', f)
open(os.path.join(H, 'host.rs.txt'), 'w', encoding='utf8').write(hunk(host, [
    (a, b, 'Presenter field + VICTORY_FRAMEGEN_AHEAD switch; add `framegen` field to your Presenter struct'),
    (c, c + 2, 'resize: disable FG before ResizeBuffers'),
    (d, d + 1, 'present from the one list while FG is on'),
    (e, e + 7, 'before copy.close(): HUD-less capture + prepare'),
    (f, f + 7, 'after swap_chain.Present: presented()/disable'),
    (g, g + 11, 'swap chain creation: FG proxy swap chain or plain; then add `framegen,` to the Presenter { .. } literal'),
], 'Frame generation hooks in the presenter. Match by the surrounding code in your host.rs (line numbers differ, ours 13271 vs yours 11239 lines).'))
dr = 'crates/victory-gpu/src/draw.rs'; a = find(dr, r'A host compute library bound its own pipeline')
open(os.path.join(H, 'draw.rs.txt'), 'w', encoding='utf8').write(hunk(dr, [(a, a + 7, 'new method on the draw state (impl that has set_pipeline)')], 'Add next to set_pipeline().'))
th = 'crates/victory-gpu/src/list/thin.rs'; a = find(th, r'pub\(crate\) fn for_external')
open(os.path.join(H, 'list-thin.rs.txt'), 'w', encoding='utf8').write(hunk(th, [(a - 6, a + 20, 'thin list -> host list for an external recorder')], 'Add to list/thin.rs (needs front(), held(), hand_over(), recording.moved as in your thin.rs).'))
lib = 'crates/victory-gpu/src/lib.rs'
open(os.path.join(H, 'gpu-lib.rs.txt'), 'w', encoding='utf8').write('// FILE: crates/victory-gpu/src/lib.rs\n// add the two module lines:\npub mod external;\nmod framegen;\n')
hm = 'crates/victory-hle/src/modules/mod.rs'; a = find(hm, r'^pub mod fidelityfx'); b = find(hm, r'if fidelityfx::serving')
open(os.path.join(H, 'hle-modules-mod.rs.txt'), 'w', encoding='utf8').write(hunk(hm, [(a, a, 'module'), (b - 1, b + 2, 'register in the module list (inside the fn that builds `all`)')], 'HLE module registry.'))
rr = 'apps/victory/src/run.rs'; a = find(rr, r'The title.s FidelityFX upscale \(1280x720'); b = find(rr, r'loading the PC FSR upscaler from', a) + 1
open(os.path.join(H, 'run.rs.txt'), 'w', encoding='utf8').write(hunk(rr, [(a, b, 'BEFORE victory_loader::load(...) (the import registry is built at the first lookup)')], 'App startup: select the PC upscaler.'))
shutil.copy2(os.path.join(O, 'crates/victory-hle/Cargo.toml'), os.path.join(H, 'victory-hle-Cargo.toml.ours'))
print('ok', P)
