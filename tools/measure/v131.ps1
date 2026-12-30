Select-String -Path '@WORK@\victory-cache\scripts\launch_r131.ps1' -Pattern 'DSTORAGE|TIMELINE|CARD_AWAKE' | ForEach-Object { $_.Line.Trim() }
