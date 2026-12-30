Select-String -Path '@WORK@\victory-cache\scripts\launch_r140.ps1' -Pattern 'run13[78]|RUN ?#13[78]' | ForEach-Object { $_.LineNumber.ToString() + ': ' + $_.Line.Trim() }
