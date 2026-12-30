"""Build T8V60 V4: SB2023 ROM + new OPTIMAL defaults (NVRAM StdDefaults/IntelSetup only; failsafe = IFR defaults, untouched; PEI untouched)."""
import hashlib
src = 'sb2023.rom'; out = 'T8V60_F2Patch_MySettingsV4_0-0-0mV_LOGO_SB2023.rom'
d = bytearray(open(src, 'rb').read())
base = 0x800260; assert d[0x800255:0x80025f] == b'IntelSetup'
# (offset, width, value, name) - offsets from the HII/IFR dump of this BIOS (bios-work/ifr.txt)
S = [
 (0x1237, 1, 1,   'DIMM profile = MANUAL'),
 (0x1248, 1, 11,  'Memory Frequency = 2133'),
 (0x1238, 1, 12,  'CAS Latency 12 (CD4 tested)'),
 (0x1239, 1, 12,  'tRP 12 (CD4)'),
 (0x123a, 1, 12,  'tRCD 12 (CD4)'),
 (0x123b, 1, 28,  'tRAS 28 (CD4)'),
 (0x123c, 1, 12,  'tWR 12 (CD4)'),
 (0x123d, 2, 196, 'tRFC 196 (CD4, user: was correct; watch ECC errors, 200 if they climb)'),
 (0x1244, 1, 40,  'tRC 40 (CD4)'),
 (0x123f, 1, 4,   'tRRD 4 (user-scale estimate: primaries ~25% under spec; 4 = DDR4 floor)'),
 (0x1242, 1, 16,  'tFAW 16 (= 4 x tRRD 4, the floor; CD4 12 is below 4 x tRRD)'),
 (0x1240, 1, 6,   'tRTP 6 (7.5ns x 0.75)'),
 (0x1241, 1, 4,   'tWTR 4 (estimate)'),
 (0x1243, 1, 10,  'tCWL 10 (CL-2)'),
 (0x1245, 1, 1,   'Command Timing 1N'),
 (0x0081, 1, 2,   'DCA Prefetch Delay 16 (CD4)'),
 (0x1383, 1, 1,   'Energy Efficient Turbo = Disable'),
 (0x1203, 1, 0,   'CKE Throttling = Off'),
 (0x1205, 1, 0,   'Opportunistic SR = Disabled'),
 (0x11c3, 1, 0,   'Patrol Scrub = Disable'),
 (0x1773, 1, 0,   'Uncore CLR Freq OVRD = Auto (user 12/02: Auto = 3.0 GHz, no PEI patch needed)'),
 (0x1246, 2, 0,   'Refresh Rate = 0 (auto tREFI)'),
]
for o, w, v, n in S:
    old = int.from_bytes(d[base+o:base+o+w], 'little')
    d[base+o:base+o+w] = v.to_bytes(w, 'little')
    print(f'{o:#06x} {old:4} -> {v:4}  {n}')
open(out, 'wb').write(d)

a = open(src, 'rb').read()
diff = [i for i in range(len(a)) if a[i] != d[i]]
print('bytes changed', len(diff), 'range', hex(min(diff)), hex(max(diff)), 'all inside IntelSetup defaults:', all(base <= i < base + 6052 for i in diff))
print('sha256', hashlib.sha256(d).hexdigest())
