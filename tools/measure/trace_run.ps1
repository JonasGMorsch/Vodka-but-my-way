# Elevated helper: waits for victory.exe, then records two WPR traces (CPU + GPU profiles, file mode).
# Usage (elevated): trace_run.ps1 -Run run206 [-LoadFrom 60 -LoadTo 120 -SteadyFrom 200 -SteadyTo 225]
param([string]$Run, [int]$LoadFrom = 60, [int]$LoadTo = 120, [int]$SteadyFrom = 200, [int]$SteadyTo = 225)
$Dir = '@WORK@\victory-cache\traces'
New-Item -ItemType Directory -Force $Dir | Out-Null
New-Item -ItemType Directory -Force "$Dir\tmp" | Out-Null
$Log = Join-Path $Dir "$Run.trace.log"
function Note($m) { Add-Content $Log ("[{0}] {1}" -f (Get-Date -Format 'HH:mm:ss'), $m) }
Note "waiting for victory.exe"
$deadline = (Get-Date).AddMinutes(5)
while (-not (Get-Process victory -ErrorAction SilentlyContinue)) { if ((Get-Date) -gt $deadline) { Note 'no victory process'; exit 1 }; Start-Sleep -Milliseconds 500 }
$t0 = Get-Date
Note "victory started"
function At($s) { while (((Get-Date) - $t0).TotalSeconds -lt $s) { if (-not (Get-Process victory -ErrorAction SilentlyContinue)) { return $false }; Start-Sleep -Milliseconds 250 }; return [bool](Get-Process victory -ErrorAction SilentlyContinue) }
wpr -cancel 2>$null | Out-Null
foreach ($w in @(@('loading', $LoadFrom, $LoadTo), @('steady', $SteadyFrom, $SteadyTo))) {
  if (-not (At $w[1])) { Note "victory gone before $($w[0])"; break }
  Note "start $($w[0])"
  wpr -start CPU -start GPU -filemode -recordtempto "$Dir\tmp" 2>&1 | ForEach-Object { Note $_ }
  $alive = At $w[2]
  Note "stop $($w[0]) (victory alive: $alive)"
  wpr -stop (Join-Path $Dir "$Run.$($w[0]).etl") -skipPdbGen 2>&1 | ForEach-Object { Note $_ }
  Note "saved $($w[0])"
}
Note 'done'
