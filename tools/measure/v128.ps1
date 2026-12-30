Select-String -Path '@WORK@\victory-cache\scripts\launch_r128.ps1' -Pattern 'TIMELINE|CARD_AWAKE|run12' | ForEach-Object { $_.Line.Trim() }
