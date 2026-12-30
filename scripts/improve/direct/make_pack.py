#!/usr/bin/env python3
"""The shader files of the Radeon native renderer (LARP_DIRECT=1), made on this PC out of the player's own game. They hold the game's programs: never share or commit them.

    python make_pack.py --lists <cache>/pipelines --card rdna2 --base-maker <their make-pack.exe> --base-choice <their amd-choice.txt> --maker <our make-pack.exe> --shaders <shader-replace> --out <folder>

--lists       `created-pipelines.bin` and `created-shaders.bin`, which a drive with the usual renderer writes down (loop.py keeps them in <work>/cache/pipelines)
--base-maker  make-pack of Hustler AMD (GPL-3.0-or-later). Our translator refuses some 50 programs, most of them trace rays; theirs makes them. docs/improvement-loop/RADEON-NATIVE.md says how to build it
--maker       ours: cargo build --release -p hustler-pack
--card        the card the programs are made for; our maker uses the same translator facts as the usual renderer on that card.
              Fast float maths and kills-go-on were tuned on RX 6000 and stay on for --card rdna2 (override with --amd-fast-fp/--kills-go-on);
              other cards keep the usual renderer's choices (RDNA 3: fast maths off, kills-go-on on except the glass program).
Steps: 1. theirs makes all programs. 2. Ours makes all it can anew, over them. 3. The 14 readers of the lighting's tile list get its writer's layout (without this: striped shadows).
4. RX 6000 only: the seven programs in groups of 1,024 and 512 threads that kept registers in the card's memory, in forms that do not (fewer_threads.py, or another profile of the translator).
5. The forms for joined draws (optional: about 0.3 to 0.5 fps on an RX 6800): mesh and pixel programs (join_ps.py writes `<name>.runs` and `<name>.pixels`), and what the pixel programs read. About 10 minutes on 32 threads, 2 GB of disk. Each step is left out if its result is there.
Then it prints the switches to play with. SPDX-License-Identifier: GPL-3.0-or-later"""
import argparse, os, shutil, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
# Programs that spill registers on RX 6000, and what cures them: another profile of our translator, fewer threads that do more each (script, how many), or both, in this order.
THREADS = {'b33d65393cc79e79': ('fewer_threads.py', '4'), 'eeed82b877b44b5f': ('fewer_threads.py', '4'), '6832a9da15c2e584': ('fewer_threads_row.py', '2')}
PROFILES = {'AggressiveRemat': ['6b82bc7d22016cb5', '6832a9da15c2e584'], 'NoFixedRemat': ['bc1eb8310f9259e8', 'ce9bffef35f184db'], 'AggressiveSinkRemat': ['1d434307d981352a']}
# Programs whose hand-written form was slower than the translated one in this renderer (RX 6800).
PLAIN = 'f22a76fcb967ee59,36f04a4ed0ad1d9b,940c2635dc1312f4,a25ed0e3d4d521ba,3592426e3e9142d8,b1317a69b11072be'


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for k in ('lists', 'base-maker', 'base-choice', 'maker', 'shaders', 'out'): a.add_argument('--' + k, required=True)
    a.add_argument('--card', required=True, choices=('rdna2', 'rdna3', 'rdna4')); a.add_argument('--threads', type=int, default=max(1, (os.cpu_count() or 2) - 2)); a.add_argument('--no-joined', action='store_true')
    a.add_argument('--amd-fast-fp', choices=('auto', 'on', 'off'), default='auto', help='LARP_AMD_FAST_FP for our maker; auto: on for rdna2 (as the RX 6000 files were made), the card default otherwise')
    a.add_argument('--kills-go-on', default=None, help='LARP_KILLS_GO_ON for our maker; default: all for rdna2 (as the RX 6000 files were made), the card default otherwise')
    o = a.parse_args()
    lists = os.path.abspath(o.lists); out = os.path.abspath(o.out); shaders = os.path.join(lists, 'created-shaders.bin'); os.makedirs(out, exist_ok=True); p = lambda n: os.path.join(out, n)
    if not os.path.isfile(shaders) or os.path.getsize(shaders) < 150e6: sys.exit('%s is missing or not complete (about 197 MB): drive a lap with the usual renderer first' % shaders)
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith('LARP_')}; env.update(RUST_LOG='warn', MAKE_PACK_NOT_WRITTEN=PLAIN, N=str(o.threads))
    fast = {'auto': '1' if o.card == 'rdna2' else None, 'on': '1', 'off': '0'}[o.amd_fast_fp]
    if fast is not None: env['LARP_AMD_FAST_FP'] = fast
    kills = o.kills_go_on if o.kills_go_on is not None else ('all' if o.card == 'rdna2' else None)
    if kills is not None: env['LARP_KILLS_GO_ON'] = kills

    def step(n, what, result, *command, **more):
        results = result if isinstance(result, tuple) else (result,)
        if all(os.path.exists(r) for r in results): print('[%d of 5] %s: there already' % (n, what)); return
        print('[%d of 5] %s ...' % (n, what), flush=True); t = time.time(); log = p('step-%d.log' % n)
        with open(log, 'w', encoding='utf-8') as f: code = subprocess.run(command, env={**env, **more}, stdout=f, stderr=subprocess.STDOUT, creationflags=0x40).returncode
        if code or not all(os.path.exists(r) for r in results): sys.exit('failed (%s): %s' % (code, log))
        print('         %.1f minutes' % ((time.time() - t) / 60))
    py = [sys.executable, '-I']; t = str(o.threads)
    if not os.path.exists(p('render.pack')):
        step(1, 'all programs, by the pack maker of Hustler AMD', p('base.pack'), o.base_maker, '--card', o.card, '--threads', t, '--choice', o.base_choice, lists, p('base.pack'))
        step(2, 'all this branch translates, over them', p('render.pack'), o.maker, '--card', o.card, '--threads', t, '--over', p('base.pack'), '--choice', os.path.join(HERE, 'choice.txt'), '--written', o.shaders, '--without', 'depth_of_field,vignette', shaders, p('render.pack'))
        for n in ('base.pack', 'base.pipelines'):
            if os.path.exists(p(n)): os.remove(p(n))
    step(3, 'one layout of the tile list for all', p(os.path.join('wide-tiles', 'ffd9788ba9fec033.compute.bindings')), *py, os.path.join(HERE, 'widen_tiles.py'), p('render.pack'), p('wide-tiles'))
    if o.card == 'rdna2':
        cured = p('cured'); os.makedirs(cured, exist_ok=True)
        # (Both kinds are made beside, and go into the folder of step 3 only when all seven are there.)
        import regs; f, R = regs.rows(p('render.pack'))
        made = {}
        for profile, hashes in PROFILES.items():
            folder = os.path.join(cured, profile); choice = os.path.join(cured, profile + '.txt'); open(choice, 'w').write(''.join(h + ' 3\n' for h in hashes))
            step(4, 'without registers in memory: ' + ' '.join(hashes), os.path.join(folder, hashes[-1] + '.compute.dxil'), o.maker, '--card', o.card, '--threads', '2', '--wave', '64', '--over', p('render.pack'), '--choice', choice,
                 '--without', 'depth_of_field,vignette', '--apart', folder, shaders, os.path.join(cured, 'none.pack'), LARP_SHADER_PROFILES='*=' + profile, MAKE_PACK_NOT_WRITTEN='')
            made.update((h, os.path.join(folder, h + '.compute')) for h in hashes)
            for h in set(hashes) - set(THREADS):
                for kind in ('dxil', 'bindings'): shutil.copyfile(os.path.join(folder, '%s.compute.%s' % (h, kind)), os.path.join(cured, '%s.compute.%s' % (h, kind)))
        for h, (script, each) in THREADS.items():
            row = R[(int(h, 16), 3, 0)]; name = os.path.join(cured, h + '.compute'); f.seek(row[0]); data = f.read(row[2])
            if h in made: shutil.copyfile(made[h] + '.dxil', name + '.was'); shutil.copyfile(made[h] + '.bindings', name + '.bindings')
            else: open(name + '.was', 'wb').write(regs.code(f, row)); open(name + '.bindings', 'wb').write(data)
            step(4, 'without registers in memory: ' + h, name + '.dxil', *py, os.path.join(HERE, script), name + '.was', name + '.dxil', each)
        for h in {*THREADS, *sum(PROFILES.values(), [])}:
            for kind in ('bindings', 'dxil'): shutil.copyfile(os.path.join(cured, '%s.compute.%s' % (h, kind)), p(os.path.join('wide-tiles', '%s.compute.%s' % (h, kind))))
    if not o.no_joined:
        step(5, 'the forms for joined draws, mesh and pixel programs', (p('render.runs'), p('render.pixels')), *py, os.path.join(HERE, 'join_ps.py'), p('render.pack'), p('render.runs'))
        step(5, 'what their pixel programs read', p('render.reads'), *py, os.path.join(HERE, 'ps_reads.py'), p('render.pack'), p('render.reads'))
    print('\nTo play and to measure with it:\n  LARP_DIRECT=1 LARP_PC_RENDER_PACK=%s LARP_PC_RENDER_SWAP=%s%s LARP_PC_SORT=64' % (p('render.pack'), p('wide-tiles'), '' if o.no_joined else ' LARP_PC_RUNS_FILE=' + p('render.runs')))
    print('The first start compiles for the card: 10 to 60 minutes.')


if __name__ == '__main__': main()
