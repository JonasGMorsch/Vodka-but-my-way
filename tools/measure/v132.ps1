Select-String -Path '@WORK@\victory-cache\scripts\launch_r132.ps1' -Pattern 'usageloop' | ForEach-Object { $_.Line.Trim() }
