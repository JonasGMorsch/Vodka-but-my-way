Select-String -Path '@WORK@\victory-cache\scripts\launch_r141.ps1' -Pattern 'PORT_BUFFERS|usageloop' | ForEach-Object { $_.Line.Trim() }
