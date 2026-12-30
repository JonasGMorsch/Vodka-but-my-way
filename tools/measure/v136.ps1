Select-String -Path '@WORK@\victory-cache\scripts\launch_r136.ps1' -Pattern 'DSTORAGE|TIMELINE|target\\\\release|target.release' | ForEach-Object { $_.Line.Trim() }
