# R287-R293: in-run A/B retests on the R286 clean base (fixed box, uncore 3.0 GHz). One victory.exe at a time.
# Before each run: bench_copies must show plain >= 10.5 GB/s (uncore not capped) or the chain stops.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
Add-Content $Log ("[{0}] CHAIN ab286 (r287-293) start" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in @('287', '288', '289', '290', '291', '292', '293')) {
  WaitFree
  Push-Location $Repo
  $b = & cargo test -p victory-gpu --release --lib -- --ignored bench_copies --nocapture --test-threads=1 2>$null | Out-String
  Pop-Location
  $gb = 0.0; if ($b -match 'plain copy \d+ us \(([\d.]+) GB/s\)') { $gb = [double]$Matches[1] }
  Add-Content $Log ("[{0}] CHAIN ab286 pre-R{1} copies plain {2} GB/s" -f (Get-Date -Format 'HH:mm:ss'), $r, $gb)
  if ($gb -lt 10.5) { Add-Content $Log ("[{0}] CHAIN ab286 STOPPED: copies {1} GB/s < 10.5 (uncore capped? check ThrottleStop)" -f (Get-Date -Format 'HH:mm:ss'), $gb); break }
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S ('launch_r' + $r + '.ps1'))
}
Add-Content $Log ("[{0}] CHAIN ab286 done" -f (Get-Date -Format 'HH:mm:ss'))
