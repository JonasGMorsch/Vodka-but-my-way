# Reruns after the scene-detector fix (Tail 60 -> 800; R292 false stuck-loading kill in prison): R292 JOIN_PARTS, R293 UPLOAD_AHEAD, R290 ASK_SPREAD.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
Add-Content $Log ("[{0}] CHAIN ab286b start" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in @('292', '293', '290')) {
  WaitFree
  Push-Location $Repo
  $b = & cargo test -p victory-gpu --release --lib -- --ignored bench_copies --nocapture --test-threads=1 2>$null | Out-String
  Pop-Location
  $gb = 0.0; if ($b -match 'plain copy \d+ us \(([\d.]+) GB/s\)') { $gb = [double]$Matches[1] }
  Add-Content $Log ("[{0}] CHAIN ab286b pre-R{1} copies plain {2} GB/s" -f (Get-Date -Format 'HH:mm:ss'), $r, $gb)
  if ($gb -lt 10.5) { Add-Content $Log ("[{0}] CHAIN ab286b STOPPED: copies {1} GB/s < 10.5" -f (Get-Date -Format 'HH:mm:ss'), $gb); break }
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S ('launch_r' + $r + '.ps1'))
}
Add-Content $Log ("[{0}] CHAIN ab286b done" -f (Get-Date -Format 'HH:mm:ss'))
