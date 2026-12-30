# threads with known waits: planner works 4 ms, wakes worker (6 ms), which wakes planner; a bystander works beside; every round ends with a 5 ms timer
Add-Type -TypeDefinition @'
using System; using System.Diagnostics; using System.Runtime.InteropServices; using System.Threading;
public static class Known { [DllImport("kernel32.dll")] static extern IntPtr GetCurrentThread(); [DllImport("kernel32.dll",CharSet=CharSet.Unicode)] static extern int SetThreadDescription(IntPtr h,string s); [DllImport("winmm.dll")] static extern int timeBeginPeriod(int n);
 static void Busy(double ms){ var w=Stopwatch.StartNew(); while(w.Elapsed.TotalMilliseconds<ms){} }
 public static void Run(int seconds){ timeBeginPeriod(1); var a=new AutoResetEvent(false); var b=new AutoResetEvent(false); var end=DateTime.Now.AddSeconds(seconds); int rounds=0;
  var w=new Thread(()=>{ SetThreadDescription(GetCurrentThread(),"worker"); while(true){ a.WaitOne(); Busy(6); b.Set(); } }); w.IsBackground=true; w.Start();
  var y=new Thread(()=>{ SetThreadDescription(GetCurrentThread(),"bystander"); while(true){ Busy(9); Thread.Sleep(3);} }); y.IsBackground=true; y.Start();
  var p=new Thread(()=>{ SetThreadDescription(GetCurrentThread(),"planner"); while(DateTime.Now<end){ Busy(4); a.Set(); b.WaitOne(); Thread.Sleep(5); rounds++; } }); p.Start(); p.Join(); Console.WriteLine(rounds); } }
'@
[Known]::Run(16)
