#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Makes the hand-written compute programs in `ported/` and puts them into the folder of LARP_PC_RENDER_SWAP. The Radeon native renderer then runs them in the
place of the pack's.

    python scripts/improve/direct/ported.py --pack <folder>/render.pack --out <folder>/wide-tiles

They have the shape of PengVIn's programs (https://git.gtahub.st/Panzanella/PengVIn, GPL-3.0-or-later), written anew for what our translation binds. Each reads its
buffers in the order of OUR translation: where your pack binds a program otherwise, that one is left out and named. Files of the folder that are there already are
kept unless --force is given. Needs dxc of the Windows SDK 10.0.26100 or newer, and Python 3.9.
"""
import argparse, glob, hashlib, os, struct, subprocess, sys, tempfile

# program: (first 16 digits of the sha256 of its bindings in the pack it was written for, extra flags of dxc)
KNOWN = {
    '2809db6c31de483d': ('f88b55a11ffa98b2', []),
    '2fe078146e7045ff': ('10c9acd2181e2be1', []),
    '5a51983c7d66607b': ('1aa2036424a476cf', []),
    '6d7fe7745ab9c6d8': ('d19150412b3c0045', ['-Gis', '-Qstrip_reflect', '-Qstrip_debug']),
    '940c2635dc1312f4': ('c82f61a027a25086', []),
    'a53a7977fe762268': ('5525d83eeff7ff69', []),
    'b1317a69b11072be': ('f457e00fe101c5c3', []),
    'f22a76fcb967ee59': ('af85c44d68f6f482', []),
    'f607780aa8e502d0': ('7e24a9a30e489305', []),
}
COMPUTE = 3


def programs(pack):
    """hash -> (bindings, code) of the compute programs in KNOWN"""
    with open(pack, 'rb') as f:
        head = f.read(16)
        if head[:8] != b'HUSTLER2':
            sys.exit(f'{pack} is not a pack of this renderer')
        table = f.read(56 * struct.unpack_from('<I', head, 8)[0])
        found = {}
        for at in range(0, len(table), 56):
            row = table[at:at + 56]
            name = '%016x' % struct.unpack_from('<Q', row)[0]
            if row[8] != COMPUTE or name not in KNOWN or name in found:
                continue
            start, size, bindings = struct.unpack_from('<Q', row, 16)[0], struct.unpack_from('<I', row, 12)[0], struct.unpack_from('<I', row, 48)[0]
            f.seek(start)
            found[name] = (f.read(bindings), size)
        return found


def compiler():
    base = os.path.join(os.environ.get('ProgramFiles(x86)', r'C:\Program Files (x86)'), 'Windows Kits', '10', 'bin')
    every = [p for p in glob.glob(os.path.join(base, '10.*', 'x64', 'dxc.exe')) if int(p.split(os.sep)[-3].split('.')[2]) >= 26100]
    return max(every, default=None)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('--pack', required=True); a.add_argument('--out', required=True); a.add_argument('--dxc', default=None); a.add_argument('--force', action='store_true')
    a = a.parse_args(); dxc = a.dxc or compiler() or sys.exit('no dxc of the Windows SDK 10.0.26100 or newer found: name it with --dxc')
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ported'); os.makedirs(a.out, exist_ok=True); found = programs(a.pack); made = []; left = []
    with tempfile.TemporaryDirectory() as t:
        jobs = []
        for name, (want, flags) in KNOWN.items():
            to = os.path.join(a.out, name + '.compute')
            if name not in found: left.append(f'{name}: not in the pack'); continue
            if hashlib.sha256(found[name][0]).hexdigest()[:16] != want: left.append(f'{name}: this pack binds it in another way'); continue
            if os.path.exists(to + '.dxil') and not a.force: left.append(f'{name}: there already (--force makes it anew)'); continue
            o = os.path.join(t, name + '.dxil')
            jobs.append((name, to, o, subprocess.Popen([dxc, '-T', 'cs_6_6', '-E', 'main', '-HV', '2021', '-Wno-conversion', *flags, '-Fo', o, os.path.join(here, name + '.compute.hlsl')], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, errors='replace')))
        for name, to, o, p in jobs:
            said = p.communicate()[1]
            if p.returncode or not os.path.exists(o): left.append(f'{name}: dxc refused it: {said.strip().splitlines()[0] if said.strip() else p.returncode}'); continue
            with open(o, 'rb') as f: code = f.read()
            with open(to + '.bindings', 'wb') as f: f.write(found[name][0])
            with open(to + '.dxil', 'wb') as f: f.write(code)
            made.append(name)
    print(f'{len(made)} made in {a.out}: {" ".join(made)}'); [print('left out ' + l) for l in left]
    return 0 if made or all('there already' in l for l in left) else 1


if __name__ == '__main__':
    sys.exit(main())
