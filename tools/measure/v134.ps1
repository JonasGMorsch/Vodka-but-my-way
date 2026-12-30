Select-String -Path '@WORK@\victory-cache\scripts\launch_r134.ps1' -Pattern 'RUN #13' | ForEach-Object { $_.Line.Trim() }
Select-String -Path '@WORK@\victory-cache\scripts\launch_r134.ps1' -Pattern 'ASK_NORESET|RELAY=' | ForEach-Object { $_.Line.Trim() }
