# After chain_next: build (copy census), then R297 PC FSR (UPSCALER=7), R298 copy census.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
while (-not (Select-String -Path $Log -Pattern 'CHAIN next (done|STOPPED)' -Quiet)) { Start-Sleep -Seconds 20 }
WaitFree
Add-Content $Log ("[{0}] CHAIN more start: build" -f (Get-Date -Format 'HH:mm:ss'))
Push-Location $Repo
$o = & cargo build --release --bin victory 2>&1 | Out-String
$ok = $LASTEXITCODE -eq 0
Pop-Location
if (-not $ok) { Add-Content $Log ("[{0}] CHAIN more STOPPED: build failed" -f (Get-Date -Format 'HH:mm:ss')); exit 1 }
foreach ($r in @('297', '298')) {
  WaitFree
  Push-Location $Repo
  $b = & cargo test -p victory-gpu --release --lib -- --ignored bench_copies --nocapture --test-threads=1 2>$null | Out-String
  Pop-Location
  $gb = 0.0; if ($b -match 'plain copy \d+ us \(([\d.]+) GB/s\)') { $gb = [double]$Matches[1] }
  Add-Content $Log ("[{0}] CHAIN more pre-R{1} copies plain {2} GB/s" -f (Get-Date -Format 'HH:mm:ss'), $r, $gb)
  if ($gb -lt 10.5) { Add-Content $Log ("[{0}] CHAIN more STOPPED: copies {1} GB/s < 10.5" -f (Get-Date -Format 'HH:mm:ss'), $gb); break }
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S ('launch_r' + $r + '.ps1'))
}
Add-Content $Log ("[{0}] CHAIN more done" -f (Get-Date -Format 'HH:mm:ss'))
