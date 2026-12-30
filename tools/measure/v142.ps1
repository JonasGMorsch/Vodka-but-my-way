Select-String -Path '@WORK@\victory-cache\scripts\launch_r142.ps1' -Pattern 'target\\(release|diag)|TIMELINE|COPY_BESIDE' | ForEach-Object { $_.Line.Trim() }
