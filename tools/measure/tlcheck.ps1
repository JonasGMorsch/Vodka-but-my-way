Select-String -Path '@WORK@\victory-cache\scripts\launch_r127.ps1' -Pattern 'TIMELINE' | ForEach-Object { $_.Line.Trim() }
