Select-String -Path '@WORK@\victory-cache\scripts\launch_r137.ps1' -Pattern 'RELAY=|PORT_CBV|INPLACE=|BURY_LAG' | ForEach-Object { $_.Line.Trim() }
