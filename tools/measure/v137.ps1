Select-String -Path '@WORK@\victory-cache\scripts\launch_r137.ps1' -Pattern 'PORT_CBV|run13' | ForEach-Object { $_.Line.Trim() }
