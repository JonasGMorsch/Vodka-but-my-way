# After chain_ab286b: build (census + AB_SHIFT in victory.exe), copies gate, then R294 stream census.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
while ((Select-String -Path $Log -Pattern 'CHAIN ab286b (done|STOPPED)').Count -lt 2) { Start-Sleep -Seconds 20 }
WaitFree
Add-Content $Log ("[{0}] CHAIN census start: build" -f (Get-Date -Format 'HH:mm:ss'))
Push-Location $Repo
$o = & cargo build --release --bin victory 2>&1 | Out-String
$ok = $LASTEXITCODE -eq 0
$b = & cargo test -p victory-gpu --release --lib -- --ignored bench_copies --nocapture --test-threads=1 2>$null | Out-String
Pop-Location
if (-not $ok) { Add-Content $Log ("[{0}] CHAIN census STOPPED: build failed" -f (Get-Date -Format 'HH:mm:ss')); exit 1 }
$gb = 0.0; if ($b -match 'plain copy \d+ us \(([\d.]+) GB/s\)') { $gb = [double]$Matches[1] }
Add-Content $Log ("[{0}] CHAIN census built; pre-R294 copies plain {1} GB/s" -f (Get-Date -Format 'HH:mm:ss'), $gb)
if ($gb -lt 10.5) { Add-Content $Log ("[{0}] CHAIN census STOPPED: copies {1} GB/s < 10.5" -f (Get-Date -Format 'HH:mm:ss'), $gb); exit 1 }
& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S 'launch_r294.ps1')
Add-Content $Log ("[{0}] CHAIN census done" -f (Get-Date -Format 'HH:mm:ss'))
