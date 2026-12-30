Select-String -Path '@WORK@\victory-cache\scripts\launch_r125.ps1','@WORK@\victory-cache\scripts\launch_r126.ps1' -Pattern 'BURY_LAG' | ForEach-Object { $_.Filename + ' :: ' + $_.Line.Trim() }
