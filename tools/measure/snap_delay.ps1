param([int]$Run)
$T = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\cpu_log.txt'
Start-Sleep -Seconds 240
Add-Content $Log ("===== R{0} mid-run CPU+GPU snapshot =====" -f $Run)
py (Join-Path $T 'threadsnap.py') >> $Log 2>&1
powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $T 'gpusnap.ps1') >> $Log 2>&1
