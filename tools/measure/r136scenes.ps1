Select-String -Path '@WORK@\victory-cache\setup-log.txt' -Pattern 'RUN#136' | ForEach-Object { $_.Line }
