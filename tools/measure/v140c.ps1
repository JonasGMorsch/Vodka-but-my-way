Select-String -Path '@WORK@\victory-cache\scripts\launch_r140.ps1' -Pattern 'PORT_CBV|READY_ONCE' | ForEach-Object { $_.Line.Trim() }
'--- (no output above = both absent = both OFF) ---'
