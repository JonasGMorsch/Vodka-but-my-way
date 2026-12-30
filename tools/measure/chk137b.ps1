Get-ChildItem '@WORK@\victory-cache\logs\run137.*' | ForEach-Object { '{0} {1} bytes' -f $_.Name, $_.Length }
'--- err head ---'
Get-Content '@WORK@\victory-cache\logs\run137.err' -TotalCount 5 -ErrorAction SilentlyContinue
'--- done ---'
