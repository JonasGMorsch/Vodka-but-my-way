Get-Process victory -ErrorAction SilentlyContinue | ForEach-Object { 'BUSY pid=' + $_.Id }
'--- tail ---'
Get-Content '@WORK@\victory-cache\setup-log.txt' -Tail 4
