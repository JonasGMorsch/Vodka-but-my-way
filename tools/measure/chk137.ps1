Select-String -Path '@WORK@\victory-cache\setup-log.txt' -Pattern 'RUN#137' | ForEach-Object { $_.Line }
Get-Process victory -ErrorAction SilentlyContinue | ForEach-Object { 'STILL RUNNING' }
'check done'
