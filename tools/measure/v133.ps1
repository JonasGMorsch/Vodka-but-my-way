Select-String -Path '@WORK@\victory-cache\scripts\launch_r133.ps1' -Pattern 'RUN #12' | ForEach-Object { $_.Line.Trim() }
