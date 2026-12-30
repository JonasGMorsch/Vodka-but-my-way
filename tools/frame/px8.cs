using System; using System.Collections.Generic; using System.Linq; using System.Text; using System.Text.RegularExpressions;
namespace ImproveLoop { public static class Px8 {
 static readonly Regex skip=new Regex("^ntdll|^KERNEL|begin_short|FnOnce|thread_start|spawn|^VCRUNTIME");
 // for each long frame of the giver: where each of the named threads was, by the time it slept or ran
 public static string Frames(TraceFile.Read t, HashSet<int> give, double over) { var o=new StringBuilder(); double hz=t.Hz; var m=Px6.Ticks(t.Rows,give,(long)(.004*hz)); var rows=t.Rows.OrderBy(r=>r.T).ToList(); var times=rows.Select(r=>r.T).ToArray();
  for(int i=1;i<m.Length;i++){ double ms=(m[i]-m[i-1])*1000/hz; if(ms<over) continue; int a=Array.BinarySearch(times,m[i-1]), b=Array.BinarySearch(times,m[i]); if(a<0)a=~a; if(b<0)b=~b; var d=new Dictionary<string,double>(); 
   for(int k=a;k<b&&k<rows.Count;k++){ var x=rows[k]; if(x.Kind!=2||x.Path<0) continue; string top=null; int n=0; foreach(var j in t.Paths[x.Path]){ var s=t.What[j]; if(s==null||skip.IsMatch(s)||s.IndexOf("hustler_pc")<0&&s.IndexOf("vodka::")<0) continue; top=top==null?s:top+" < "+s; if(++n==2) break; } if(top==null) top="(title and others)"; double v; d.TryGetValue(top,out v); d[top]=v+1; }
   o.AppendLine(string.Format("{0:0} ms at {1:0.00} s; processor ms: {2:0}",ms,(m[i-1]-t.From)/hz,d.Values.Sum())); foreach(var p in d.OrderByDescending(q=>q.Value).Take(7)) o.AppendLine(string.Format("   {0,5:0}  {1}",p.Value,p.Key.Length>170?p.Key.Substring(0,170):p.Key)); }
  return o.ToString(); } } }
