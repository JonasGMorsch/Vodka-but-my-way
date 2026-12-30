Select-String -Path '@WORK@\victory-cache\setup-log.txt' -Pattern 'RUN#13[12]' | Select-Object -Last 4 | ForEach-Object { $_.Line }
Get-Process victory -ErrorAction SilentlyContinue | ForEach-Object { 'GAME RUNNING' }
'check done'
