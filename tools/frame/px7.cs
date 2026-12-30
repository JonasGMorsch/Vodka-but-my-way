using System; using System.Collections.Generic; using System.Linq; using System.Text; using System.Text.RegularExpressions;
namespace ImproveLoop { public static class Px7 {
 static readonly Regex skip=new Regex("^ntdll|^KERNEL|begin_short|FnOnce|thread_start|spawn|the game's own|title_start|^D3D12Core|^amdxc64|^VCRUNTIME");
 static Dictionary<string,double[]> Of(TraceFile.Read t,double a,double b,byte kind){ double hz=t.Hz; long f=t.From+(long)(a*hz), g=t.From+(long)(b*hz); var d=new Dictionary<string,double[]>();
  foreach(var x in t.Rows){ if(x.T<f||x.T>=g||x.Kind!=kind||x.Path<0) continue; var seen=new HashSet<string>(); foreach(var i in t.Paths[x.Path]){ var s=t.What[i]; if(s==null||skip.IsMatch(s)||!seen.Add(s)) continue; double[] v; if(!d.TryGetValue(s,out v)) d[s]=v=new double[1]; v[0]++; } } return d; }
 public static string Compare(TraceFile.Read t,double a,double b,double c,double e){ var o=new StringBuilder(); foreach(byte kind in new byte[]{2,0}){ o.AppendLine(kind==2?"-- runs, ms a second (samples), stutter | steady":"-- comes back from a wait there, times a second, stutter | steady");
   var x=Of(t,a,b,kind); var y=Of(t,c,e,kind); foreach(var p in x.Select(q=>{ double[] v; y.TryGetValue(q.Key,out v); return new{q.Key,P=q.Value[0]/(b-a),Q=v==null?0:v[0]/(e-c)}; }).OrderByDescending(q=>q.P-q.Q).Take(26)) o.AppendLine(string.Format("{0,7:0} |{1,7:0}  {2}",p.P,p.Q,p.Key.Length>140?p.Key.Substring(0,140):p.Key)); }
  return o.ToString(); } } }
