(Get-Process -Id $PID).PriorityClass='BelowNormal'
Add-Type -TypeDefinition @'
using System; using System.Diagnostics; using System.Runtime.InteropServices;
public static class W { [StructLayout(LayoutKind.Sequential)] public struct E { public uint S,U,T,P; public int B,D; public uint F; }
[DllImport("kernel32.dll")] static extern IntPtr CreateToolhelp32Snapshot(uint f,uint p); [DllImport("kernel32.dll")] static extern bool Thread32First(IntPtr h,ref E e); [DllImport("kernel32.dll")] static extern bool Thread32Next(IntPtr h,ref E e); [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
[DllImport("ntdll.dll")] static extern int NtGetNextThread(IntPtr p,IntPtr t,uint a,uint o,uint f,out IntPtr n);
public static string Go(){ var w=Stopwatch.StartNew(); var h=CreateToolhelp32Snapshot(4,0); double a=w.Elapsed.TotalMilliseconds; int n=0; var e=new E{S=28}; for(bool m=Thread32First(h,ref e);m;m=Thread32Next(h,ref e)) n++; CloseHandle(h); double b=w.Elapsed.TotalMilliseconds; w.Restart(); int k=0; IntPtr t=IntPtr.Zero,x; while(NtGetNextThread(new IntPtr(-1),t,0x40,0,0,out x)>=0){ if(t!=IntPtr.Zero) CloseHandle(t); t=x; k++; } return string.Format("all {0} threads of the PC: list {1:0.0} ms, walk {2:0.0} ms; own {3} threads asked directly: {4:0.00} ms",n,a,b-a,k,w.Elapsed.TotalMilliseconds); } }
'@
1..3 | % { [W]::Go() }
