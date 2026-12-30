# After chain_more: R296 Series X, R299 Series X + PC FSR + FG x2 (each behind the copies gate).
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
while (-not (Select-String -Path $Log -Pattern 'CHAIN more (done|STOPPED)' -Quiet)) { Start-Sleep -Seconds 20 }
Add-Content $Log ("[{0}] CHAIN final start (R296 Series X, R299 Series X+FSR+FG x2)" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in @('296', '299')) {
  WaitFree
  Push-Location $Repo
  $b = & cargo test -p victory-gpu --release --lib -- --ignored bench_copies --nocapture --test-threads=1 2>$null | Out-String
  Pop-Location
  $gb = 0.0; if ($b -match 'plain copy \d+ us \(([\d.]+) GB/s\)') { $gb = [double]$Matches[1] }
  Add-Content $Log ("[{0}] CHAIN final pre-R{1} copies plain {2} GB/s" -f (Get-Date -Format 'HH:mm:ss'), $r, $gb)
  if ($gb -lt 10.5) { Add-Content $Log ("[{0}] CHAIN final STOPPED: copies {1} GB/s < 10.5" -f (Get-Date -Format 'HH:mm:ss'), $gb); break }
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S ('launch_r' + $r + '.ps1'))
}
Add-Content $Log ("[{0}] CHAIN final done" -f (Get-Date -Format 'HH:mm:ss'))
