import ctypes,sys,runpy
k=ctypes.windll.kernel32; k.SetPriorityClass(k.GetCurrentProcess(),0x40); k.SetProcessAffinityMask(ctypes.c_void_p(k.GetCurrentProcess()),ctypes.c_size_t(0xF00000000))
sys.argv=sys.argv[1:]; sys.path.insert(0,'.'); runpy.run_path(sys.argv[0],run_name='__main__')
