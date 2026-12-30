# ETW CPU sampling of the running game (no pause): waits $Delay s, records $Secs s of 1 kHz stack samples,
# then dumps the trace as text for scripts\xperf_hot.py. Needs elevation (kernel logger).
param([int]$Delay = 10, [int]$Secs = 20, [string]$Dir = '@WORK@\victory-cache\logs\xperf')
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
New-Item -ItemType Directory -Force $Dir | Out-Null
$stamp = Get-Date -Format 'HHmmss'
$etl = Join-Path $Dir "hot-$stamp.etl"
Start-Sleep $Delay
& $x -stop 2>$null | Out-Null
& $x -on PROC_THREAD+LOADER+PROFILE -stackwalk Profile -SetProfInt 10000 -BufferSize 1024 -MinBuffers 256 -MaxBuffers 1024 2>&1 | Out-File "$Dir\hot-$stamp.log"
Start-Sleep $Secs
& $x -d $etl 2>&1 | Out-File -Append "$Dir\hot-$stamp.log"
& $x -i $etl -o (Join-Path $Dir "hot-$stamp.dump.txt") -a dumper 2>&1 | Out-File -Append "$Dir\hot-$stamp.log"
"done $etl" | Out-File -Append "$Dir\hot-$stamp.log"
Set-Content (Join-Path $Dir 'latest.txt') "hot-$stamp"
