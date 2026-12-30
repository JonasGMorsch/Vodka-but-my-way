$p = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File @WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\loop.ps1 ab "A:" "B:LARP_THIN_THREADS=8" -Starts 2'
Start-Sleep 38; 'running: ' + ((Get-Process virage, larp-134-v6 -EA 0 | % ProcessName) -join ', ')
powershell -NoProfile -ExecutionPolicy Bypass -File @WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\loop.ps1 ab "A:" "B:LARP_THIN_THREADS=8"; "a second loop: exit $LASTEXITCODE"
Stop-Process -Id $p.Id -Force; Start-Sleep 7
'left after the kill: [' + ((Get-Process virage, larp-134-v6 -EA 0 | % ProcessName) -join ', ') + ']'; 'turbo: ' + ((powercfg /qh SCHEME_CURRENT SUB_PROCESSOR PERFBOOSTMODE | Select-Object -Last 3)[0]).Trim(); 'note left: ' + (Test-Path @WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\turbo-was.txt)
powershell -NoProfile -ExecutionPolicy Bypass -File @WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\loop.ps1 status | Select-Object -First 1
