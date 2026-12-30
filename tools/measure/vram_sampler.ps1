param([string]$Run, [string]$Proc = "leonida", [int]$Every = 15)
# Samples GPU dedicated + shared memory (whole adapter and the process) every $Every s while $Proc runs.
$out = Join-Path '@WORK@\victory-cache\logs' ($Run + '_vram.csv')
"t,adapter_ded_gb,adapter_shared_gb,proc_ded_gb,proc_shared_gb" | Set-Content $out
$t0 = Get-Date
while (-not (Get-Process $Proc -ErrorAction SilentlyContinue)) { Start-Sleep 5; if (((Get-Date)-$t0).TotalMinutes -gt 30) { exit } }
while ($p = Get-Process $Proc -ErrorAction SilentlyContinue) {
  try {
    $id = $p[0].Id
    $c = Get-Counter '\GPU Adapter Memory(*)\Dedicated Usage','\GPU Adapter Memory(*)\Shared Usage',"\GPU Process Memory(pid_$($id)_*)\Dedicated Usage","\GPU Process Memory(pid_$($id)_*)\Shared Usage" -ErrorAction SilentlyContinue
    $s = $c.CounterSamples
    $ad = ($s | ? { $_.Path -like '*adapter memory*dedicated*' } | Measure-Object CookedValue -Maximum).Maximum / 1GB
    $as = ($s | ? { $_.Path -like '*adapter memory*shared*' } | Measure-Object CookedValue -Maximum).Maximum / 1GB
    $pd = ($s | ? { $_.Path -like '*process memory*dedicated*' } | Measure-Object CookedValue -Sum).Sum / 1GB
    $ps = ($s | ? { $_.Path -like '*process memory*shared*' } | Measure-Object CookedValue -Sum).Sum / 1GB
    "{0},{1:N2},{2:N2},{3:N2},{4:N2}" -f [int]((Get-Date)-$t0).TotalSeconds, $ad, $as, $pd, $ps | Add-Content $out
  } catch {}
  Start-Sleep $Every
}
