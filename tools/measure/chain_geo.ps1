# R304 mesh fix, R305 + PICKED_WRITES, R306 Series X no FG; each behind the copies gate.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
foreach ($r in @('304', '305', '306')) {
  WaitFree
  $gb = 0.0
  for ($t = 0; $t -lt 2 -and $gb -lt 10.5; $t++) {
    Push-Location $Repo
    $b = & cargo test -p victory-gpu --release --lib -- --ignored bench_copies --nocapture --test-threads=1 2>$null | Out-String
    Pop-Location
    if ($b -match 'plain copy \d+ us \(([\d.]+) GB/s\)') { $gb = [double]$Matches[1] }
  }
  Add-Content $Log ("[{0}] CHAIN geo pre-R{1} copies plain {2} GB/s" -f (Get-Date -Format 'HH:mm:ss'), $r, $gb)
  if ($gb -lt 10.5) { Add-Content $Log ("[{0}] CHAIN geo STOPPED: copies {1} GB/s < 10.5" -f (Get-Date -Format 'HH:mm:ss'), $gb); break }
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S ('launch_r' + $r + '.ps1'))
}
Add-Content $Log ("[{0}] CHAIN geo done" -f (Get-Date -Format 'HH:mm:ss'))
