# Waits until run <N>'s log shows the world (a host line with >= 1000 draws), then captures
# $Seconds of xperf (CPU + waits + file/disk I/O) elevated. For transit (streaming) analysis.
param([string]$Run = '254', [int]$Seconds = 25)
$Log = '@WORK@\victory-cache\setup-log.txt'
$Err = "@WORK@\victory-cache\logs\run$Run.err"
$deadline = (Get-Date).AddMinutes(8)
$found = $false
while ((Get-Date) -lt $deadline) {
  if (Test-Path $Err) {
    $tail = Get-Content $Err -Tail 80 -ErrorAction SilentlyContinue
    foreach ($l in $tail) { if ($l -match 'host: [\d.]+ fps.*?(\d+) draws/frame' -and [int]$Matches[1] -ge 1000) { $found = $true; break } }
  }
  if ($found) { break }
  if (Select-String -Path $Log -Pattern ("RUN#{0} end why=" -f $Run) -Quiet) { Add-Content $Log ("[{0}] tprof{1}: run ended before the world" -f (Get-Date -Format 'HH:mm:ss'), $Run); exit 1 }
  Start-Sleep -Milliseconds 1500
}
if (-not $found) { exit 2 }
Add-Content $Log ("[{0}] tprof{1}: world seen, xperf transit capture {2}s (elevated, +io)" -f (Get-Date -Format 'HH:mm:ss'), $Run, $Seconds)
$p = Start-Process powershell -Verb RunAs -Wait -PassThru -ArgumentList ('-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\profile_capture.ps1" -Name tprof' + $Run + ' -Seconds ' + $Seconds + ' -Io')
Add-Content $Log ("[{0}] tprof{1}: capture done exit={2}" -f (Get-Date -Format 'HH:mm:ss'), $Run, $p.ExitCode)
