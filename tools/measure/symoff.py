"""py symoff.py EXE OFFSET... : function name (+disp) at module offsets, via dbghelp + the exe's pdb."""
import ctypes, sys
from ctypes import wintypes as w
d = ctypes.WinDLL('dbghelp')
k = ctypes.WinDLL('kernel32')
h = k.GetCurrentProcess()
d.SymSetOptions(0x2 | 0x10)  # undecorate, load lines
d.SymInitializeW.argtypes = [w.HANDLE, w.LPCWSTR, w.BOOL]
import os; d.SymInitializeW(h, os.path.dirname(os.path.abspath(sys.argv[1])), False)
BASE = 0x10000000
d.SymLoadModuleExW.restype = ctypes.c_uint64
d.SymLoadModuleExW.argtypes = [w.HANDLE, w.HANDLE, w.LPCWSTR, w.LPCWSTR, ctypes.c_uint64, w.DWORD, ctypes.c_void_p, w.DWORD]
b = d.SymLoadModuleExW(h, None, sys.argv[1], None, BASE, 0, None, 0)
class SYM(ctypes.Structure):
    _fields_ = [('SizeOfStruct', w.ULONG), ('TypeIndex', w.ULONG), ('Reserved', ctypes.c_uint64 * 2), ('Index', w.ULONG), ('Size', w.ULONG),
                ('ModBase', ctypes.c_uint64), ('Flags', w.ULONG), ('Value', ctypes.c_uint64), ('Address', ctypes.c_uint64), ('Register', w.ULONG),
                ('Scope', w.ULONG), ('Tag', w.ULONG), ('NameLen', w.ULONG), ('MaxNameLen', w.ULONG), ('Name', ctypes.c_wchar * 1024)]
for off in sys.argv[2:]:
    s = SYM(); s.SizeOfStruct = 88; s.MaxNameLen = 1000
    disp = ctypes.c_uint64()
    ok = d.SymFromAddrW(h, ctypes.c_uint64(b + int(off, 16)), ctypes.byref(disp), ctypes.byref(s))
    print(off, (s.Name + f' +{disp.value:#x}') if ok else 'not found')
