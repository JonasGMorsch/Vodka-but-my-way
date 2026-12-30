param([string]$Proc, [string]$Cap, [string]$Log = '', [int]$Frames = 600, [int]$MaxOps = 1300, [switch]$Enter, [int]$MinFreeGB = 12)
# Bake-atlas dump driver (guest10 / R330). Waits for the first "title's decoration bake" line in the log, then keeps a
# `dump <Frames>` file in the capture folder (targets of 2048x2048 drawn in those frames saved as PNG via *_DUMP_TARGETS +
# *_DUMP_SIZE), refilled when the previous batch is written, until $MaxOps ops files. Then stops the process.
# Aborts (stops the process) if D: free space drops under $MinFreeGB. -Enter: press Enter every 15 s until the bake (guest, no pad).
# $Log empty = newest Leonida play-*.log created after start.
$setup = '@WORK@\victory-cache\setup-log.txt'
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class KA { [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h); [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint c, uint t); }
'@
function Send-Enter {
  $p = Get-Process $Proc -ErrorAction SilentlyContinue | Select-Object -First 1
  if (-not $p) { return }
  $ws = New-Object -ComObject WScript.Shell; [void]$ws.AppActivate($p.Id); [void][KA]::SetForegroundWindow($p.MainWindowHandle); Start-Sleep -Milliseconds 300
  $sc = [byte][KA]::MapVirtualKey(0x0D, 0)
  [KA]::keybd_event(0x0D, $sc, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 150; [KA]::keybd_event(0x0D, $sc, 2, [UIntPtr]::Zero)
}
function Note($m) { Add-Content $setup ("[{0}] atlas_drive {1} {2}" -f (Get-Date -Format 'HH:mm:ss'), $Proc, $m) }
function FreeGB { [math]::Floor((Get-PSDrive D).Free / 1GB) }
$t0 = Get-Date
while (-not (Get-Process $Proc -ErrorAction SilentlyContinue)) { Start-Sleep 2; if (((Get-Date) - $t0).TotalMinutes -gt 20) { Note 'no process'; exit } }
if (-not $Log) {
  $logDir = Join-Path $env:LOCALAPPDATA 'Leonida\logs'
  while (-not $Log -and (Get-Process $Proc -ErrorAction SilentlyContinue)) {
    $f = Get-ChildItem $logDir -Filter 'play-*.log' | Where-Object { $_.CreationTime -gt $t0 } | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($f) { $Log = $f.FullName } else { Start-Sleep 2 }
  }
}
Note ("log " + $Log + " free " + (FreeGB) + " GB")
$dumpFile = Join-Path $Cap 'dump'
$baking = $false; $lastEnter = Get-Date; $base = 0
while (Get-Process $Proc -ErrorAction SilentlyContinue) {
  if ((FreeGB) -lt $MinFreeGB) { Note ("disk low " + (FreeGB) + " GB -> stop"); break }
  $ops = (Get-ChildItem $Cap -Filter 'frame-*-ops.txt' -ErrorAction SilentlyContinue).Count
  if (-not $baking) {
    $hit = $null
    if (Test-Path $Log) { $hit = Select-String -Path $Log -Pattern "title's decoration bake" -SimpleMatch -List -ErrorAction SilentlyContinue }
    if ($hit) {
      Set-Content -Path $dumpFile -Value "$Frames" -Encoding ascii
      $baking = $true; $base = $ops
      Note ("first bake seen -> dump $Frames asked at $ops ops")
    } elseif ($Enter -and ((Get-Date) - $lastEnter).TotalSeconds -ge 15) { Send-Enter; $lastEnter = Get-Date }
    Start-Sleep -Milliseconds 500
    continue
  }
  if ($ops -ge $MaxOps -and -not (Test-Path $dumpFile)) { Note "MaxOps reached ($ops ops, free $(FreeGB) GB) -> stop"; break }
  if (-not (Test-Path $dumpFile) -and ($ops - $base) -ge ($Frames - 5)) {
    Set-Content -Path $dumpFile -Value "$Frames" -Encoding ascii
    $base = $ops
    Note ("dump $Frames refilled at $ops ops, free $(FreeGB) GB")
  }
  Start-Sleep -Milliseconds 500
}
Start-Sleep 5
Get-Process $Proc -ErrorAction SilentlyContinue | ForEach-Object { taskkill /F /PID $_.Id | Out-Null }
Note "driver end"
