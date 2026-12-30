Select-String -Path '@WORK@\victory-cache\scripts\launch_r140.ps1' -Pattern 'RUN#137|RUN #137|run137[^.]' | ForEach-Object { $_.Line.Trim() }
