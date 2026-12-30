Select-String -Path '@WORK@\victory-cache\scripts\launch_r131.ps1' -Pattern 'CARD_AWAKE|DSTORAGE|TIMELINE' | ForEach-Object { $_.Line.Trim() }
