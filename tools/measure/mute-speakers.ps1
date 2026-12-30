# Sets every active playback device (Windows Core Audio, IAudioEndpointVolume) to volume 0 and muted,
# and prints the result. No download, no module: a small C# interop compiled in memory.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
[Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioEndpointVolume {
  int f(); int g(); int h(); int i();
  int SetMasterVolumeLevelScalar(float level, ref Guid ctx);
  int j(); int k(); int GetMasterVolumeLevelScalar(out float level);
  int l(); int m(); int n(); int o();
  int SetMute([MarshalAs(UnmanagedType.Bool)] bool mute, ref Guid ctx);
  int GetMute(out bool mute);
}
[Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice { int Activate(ref Guid id, int ctx, IntPtr p, [MarshalAs(UnmanagedType.IUnknown)] out object o); int f(); int GetId([MarshalAs(UnmanagedType.LPWStr)] out string id); }
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator { int EnumAudioEndpoints(int flow, int mask, out IMMDeviceCollection c); }
[Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceCollection { int GetCount(out int n); int Item(int i, out IMMDevice d); }
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumerator { }
public static class Speakers {
  public static string Mute() {
    var e = (IMMDeviceEnumerator)(new MMDeviceEnumerator());
    IMMDeviceCollection c; Marshal.ThrowExceptionForHR(e.EnumAudioEndpoints(0, 1, out c));
    int n; c.GetCount(out n); var sb = new System.Text.StringBuilder("active playback devices=" + n);
    for (int i = 0; i < n; i++) {
      IMMDevice d; c.Item(i, out d); string id; d.GetId(out id);
      var iid = typeof(IAudioEndpointVolume).GUID; object o;
      Marshal.ThrowExceptionForHR(d.Activate(ref iid, 23, IntPtr.Zero, out o));
      var v = (IAudioEndpointVolume)o; var ctx = Guid.Empty;
      Marshal.ThrowExceptionForHR(v.SetMasterVolumeLevelScalar(0f, ref ctx));
      Marshal.ThrowExceptionForHR(v.SetMute(true, ref ctx));
      float lvl; bool m; v.GetMasterVolumeLevelScalar(out lvl); v.GetMute(out m);
      sb.Append(Environment.NewLine + "  " + id.Substring(Math.Max(0, id.Length - 12)) + " volume=" + Math.Round(lvl * 100) + "% muted=" + m);
    }
    return sb.ToString();
  }
}
'@
[Speakers]::Mute()
