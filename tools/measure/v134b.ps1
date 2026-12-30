Select-String -Path '@WORK@\victory-cache\scripts\launch_r134.ps1' -Pattern 'usageloop' | ForEach-Object { $_.Line.Trim() }
Select-String -Path '@WORK@\victory-cache\logs' -Pattern 'run134.usage' | Select-Object -First 1
Get-ChildItem '@WORK@\victory-cache\logs\run13*.usage' | ForEach-Object { $_.Name }
