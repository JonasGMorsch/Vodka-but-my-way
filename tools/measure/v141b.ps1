Select-String -Path '@WORK@\victory-cache\scripts\launch_r141.ps1' -Pattern 'VICTORY_PORT_GUARD' | ForEach-Object { $_.Line.Trim() }
Select-String -Path '@WORK@\victory-cache\scripts\launch_r141.ps1' -Pattern 'usageloop' | ForEach-Object { $_.Line.Trim() }
