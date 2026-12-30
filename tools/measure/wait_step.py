"""Sleeps until a guarded step ends (no polling): wait_step.py <text of its guard command> [most seconds=570]"""
import subprocess,sys,ctypes as c
o=subprocess.run(['powershell','-NoProfile','-Command',"(Get-CimInstance Win32_Process -Filter \"Name='python.exe' or Name='py.exe'\" | Where-Object { $_.CommandLine -match 'guard.py' -and $_.CommandLine -match '%s' } | Select-Object -First 1).ProcessId"%sys.argv[1]],capture_output=True,text=True).stdout.strip()
if not o: print('no such step'); sys.exit(1)
k=c.windll.kernel32; k.OpenProcess.restype=c.c_void_p; k.WaitForSingleObject.argtypes=[c.c_void_p,c.c_uint]
print('ended' if k.WaitForSingleObject(k.OpenProcess(0x100000,False,int(o)),int(float(sys.argv[2])*1000) if len(sys.argv)>2 else 570000)==0 else 'still running')
