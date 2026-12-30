Select-String -Path '@WORK@\victory-cache\scripts\launch_r141.ps1' -Pattern 'RUN #14' | ForEach-Object { $_.Line.Trim() }
