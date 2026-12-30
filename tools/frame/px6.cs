using System; using System.Collections.Generic; using System.Linq;
namespace ImproveLoop { public static class Px6 {
 public static int Giver(IEnumerable<Recorder.Row> rows, HashSet<int> give) { return rows.Where(x=>x.Kind==0 && give.Contains(x.Path)).GroupBy(x=>x.A).OrderByDescending(g=>g.Count()).First().Key; }
 public static long[] Ticks(IEnumerable<Recorder.Row> rows, HashSet<int> give, long apart) { int who=Giver(rows,give); var r=new List<long>(); foreach(var x in rows.Where(y=>(y.Kind==0||y.Kind==2) && y.A==who && give.Contains(y.Path)).OrderBy(y=>y.T)) if(r.Count==0 || x.T-r[r.Count-1]>apart) r.Add(x.T); return r.ToArray(); } } }
