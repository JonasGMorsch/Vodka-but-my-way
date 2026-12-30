$p = Get-Process victory -ErrorAction SilentlyContinue
if ($p) { "ALIVE pid=$($p.Id) started=$($p.StartTime)" } else { "DEAD" }
"--- setup-log tail ---"
Get-Content '@WORK@\victory-cache\setup-log.txt' -Tail 6
"--- run104.err exists? ---"
Test-Path '@WORK@\victory-cache\logs\run104.err'
