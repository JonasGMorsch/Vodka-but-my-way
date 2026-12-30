"""Runs a command at idle priority on the last core only (threads 34, 35). What it starts inherits both. No window, no shell.
usage: lastcore.py <program> [arguments]"""
import ctypes, subprocess, sys
k = ctypes.WinDLL('kernel32', use_last_error=True)
k.GetCurrentProcess.restype = ctypes.c_void_p
k.SetProcessAffinityMask.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
k.SetPriorityClass.argtypes = [ctypes.c_void_p, ctypes.c_uint32]
me = k.GetCurrentProcess()
if not (k.SetProcessAffinityMask(me, 0xF00000000) and k.SetPriorityClass(me, 0x40)):
    sys.exit('lastcore: could not limit itself, nothing started (%d)' % ctypes.get_last_error())
sys.exit(subprocess.run(sys.argv[1:]).returncode)
