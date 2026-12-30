# 10-run data matrix R94..R103 with mid-run CPU snapshots.
$T = '@WORK@\victory-cache\scripts'
function Wait-GpuFree {
  for ($i = 0; $i -lt 20; $i++) {
    $v = Get-Process victory -ErrorAction SilentlyContinue
    if (-not $v) { return }
    Start-Sleep -Seconds 15
  }
}
foreach ($n in 94,95,96,97,98,99,100,101,102,103) {
  Wait-GpuFree
  $left = Get-Process victory -ErrorAction SilentlyContinue
  if ($left) { Add-Content '@WORK@\victory-cache\setup-log.txt' ("MATRIX halt: GPU busy before R{0}" -f $n); break }
  Start-Process powershell -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $T 'snap_delay.ps1'),$n -WindowStyle Hidden
  powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $T ("launch_r{0}.ps1" -f $n))
  Start-Sleep -Seconds 30
}
Add-Content '@WORK@\victory-cache\setup-log.txt' 'MATRIX R94..R103 done'
