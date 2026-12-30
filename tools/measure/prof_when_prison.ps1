# Waits for "RUN#<N> SCENE prison" in setup-log, lets it settle, then runs profile_capture.ps1 elevated (UAC prompt).
param([string]$Run = '231', [int]$Settle = 45, [int]$Seconds = 20)
$Log = '@WORK@\victory-cache\setup-log.txt'
$deadline = (Get-Date).AddMinutes(12)
while ((Get-Date) -lt $deadline) {
  if (Select-String -Path $Log -Pattern ("RUN#{0} SCENE prison" -f $Run) -Quiet) { break }
  if (Select-String -Path $Log -Pattern ("RUN#{0} end why=" -f $Run) -Quiet) { Add-Content $Log ("[{0}] prof{1}: run ended before prison" -f (Get-Date -Format 'HH:mm:ss'), $Run); exit 1 }
  Start-Sleep -Seconds 5
}
Start-Sleep -Seconds $Settle
Add-Content $Log ("[{0}] prof{1}: xperf capture {2}s (elevated)" -f (Get-Date -Format 'HH:mm:ss'), $Run, $Seconds)
$p = Start-Process powershell -Verb RunAs -Wait -PassThru -ArgumentList ('-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\profile_capture.ps1" -Name prof' + $Run + ' -Seconds ' + $Seconds)
Add-Content $Log ("[{0}] prof{1}: capture done exit={2}" -f (Get-Date -Format 'HH:mm:ss'), $Run, $p.ExitCode)
