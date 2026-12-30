"""Names ntdll/KernelBase/kernel32 addresses by their nearest export (system DLLs share their base across
processes within one boot). from symexp import name; name('ntdll.dll!0x00007ff9...')"""
import ctypes, struct, bisect
_k32 = ctypes.WinDLL('kernel32'); _k32.LoadLibraryW.restype = ctypes.c_void_p
_tab = {}
def _exports(dll):
    if dll in _tab: return _tab[dll]
    base = _k32.LoadLibraryW(dll)
    rd = lambda off, n: ctypes.string_at(base + off, n)
    e = struct.unpack('<I', rd(0x3c, 4))[0]; exp = struct.unpack('<I', rd(e + 24 + 112, 4))[0]
    nf, nn, af, an, ao = struct.unpack('<IIIII', rd(exp + 20, 20))
    f = struct.unpack('<%dI' % nf, rd(af, 4 * nf)); n = struct.unpack('<%dI' % nn, rd(an, 4 * nn)); o = struct.unpack('<%dH' % nn, rd(ao, 2 * nn))
    t = sorted((base + f[o[i]], ctypes.string_at(base + n[i]).decode()) for i in range(nn))
    _tab[dll] = ([a for a, _ in t], [x for _, x in t]); return _tab[dll]
def name(frame):
    mod, _, a = frame.partition('!')
    if mod.lower() not in ('ntdll.dll', 'kernelbase.dll', 'kernel32.dll') or not a.startswith('0x'): return frame
    addrs, names = _exports(mod); x = int(a, 16); i = bisect.bisect_right(addrs, x) - 1
    return f'{mod}!{names[i]}+{x - addrs[i]:#x}' if i >= 0 else frame
