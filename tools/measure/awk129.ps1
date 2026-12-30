Select-String -Path '@WORK@\victory-cache\scripts\launch_r129.ps1' -Pattern 'CARD_AWAKE' | ForEach-Object { $_.Line.Trim() }
