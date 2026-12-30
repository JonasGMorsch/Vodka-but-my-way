using System; using System.Collections.Generic; using System.Linq;
namespace ImproveLoop { public static class Px { public static List<KeyValuePair<long,int>> On(IEnumerable<Recorder.Row> rows, int thread) { return rows.Where(x=>x.Kind==0 && x.A==thread).OrderBy(x=>x.T).Select(x=>new KeyValuePair<long,int>(x.T,x.Path)).ToList(); } } }
