Select-String -Path '@WORK@\victory-cache\scripts\launch_r138.ps1' -Pattern 'RUN #13|usageloop|READY_ONCE|PORT_CBV' | ForEach-Object { $_.Line.Trim() }
