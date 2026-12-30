Select-String -Path '@WORK@\victory-cache\scripts\launch_r125.ps1' -Pattern 'BURY_LAG|TIMELINE|STORE_BESIDE|LIBRARY_LOCK|HOST_PRESSURE' | ForEach-Object { $_.Line.Trim() }
