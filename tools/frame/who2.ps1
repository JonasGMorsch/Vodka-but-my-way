(Get-Process -Id $PID).PriorityClass='Idle'; Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\edit\native.cs' -ReferencedAssemblies System.Core
Add-Type -ReferencedAssemblies System.Core,([ImproveLoop.Recorder].Assembly.Location) -TypeDefinition @'
using System; using System.Linq; using System.Collections.Generic; using ImproveLoop;
public static class Lift { public static string Of(TraceFile.Read r, long[] m, double offMs) {
 long off=(long)(offMs/1000*r.Hz); var iv=new Dictionary<int,List<long[]>>(); var on=new Dictionary<int,long>();
 foreach(var x in r.Rows){ if(x.Kind!=0) continue; long s; if(on.TryGetValue(x.B,out s)){ List<long[]> l; if(!iv.TryGetValue(x.B,out l)) iv[x.B]=l=new List<long[]>(); l.Add(new[]{s,x.T}); on.Remove(x.B);} if(r.Names.ContainsKey(x.A)) on[x.A]=x.T; }
 var o=new List<Tuple<double,string>>(); foreach(var k in iv){ double share=k.Value.Sum(v=>v[1]-v[0])/(double)(r.To-r.From); int h=0,i=0; foreach(long t0 in m){ long t=t0+off; while(i<k.Value.Count&&k.Value[i][1]<t) i++; if(i<k.Value.Count&&k.Value[i][0]<=t) h++; } o.Add(Tuple.Create(h/(double)m.Length-share, string.Format("{0} {1}: on at {2:0}% of the presents, works {3:0}%",k.Key,r.Names[k.Key],100.0*h/m.Length,100*share))); }
 return string.Join("\n",o.OrderByDescending(x=>x.Item1).Take(4).Select(x=>"  "+x.Item2)); } }
'@ 2>&1 | Out-String | Write-Host
$f='work\logs\trace9-0-A.trace'; $f=(Resolve-Path $f).Path; $t=[ImproveLoop.TraceFile]::Load($f); $p=New-Object ImproveLoop.Presents "$f.presents.csv"; $m=$p.Moments($t.From,$t.To); foreach($o in 0,0.05,-0.05){ "offset $o ms"; [Lift]::Of($t,$m,$o) }
