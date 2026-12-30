Select-String -Path '@WORK@\victory-cache\scripts\launch_r138.ps1' -Pattern 'RUN#13' | ForEach-Object { $_.Line.Trim() }
