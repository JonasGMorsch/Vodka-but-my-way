Select-String -Path '@WORK@\victory-cache\scripts\launch_r136.ps1' -Pattern 'CARD_AWAKE|READY_ONCE|PORT_CBV|RELAY=' | ForEach-Object { $_.Line.Trim() }
