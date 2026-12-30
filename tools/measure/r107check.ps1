$t = Get-Content '@WORK@\victory-cache\setup-log.txt' -Tail 8
$t
"--- gpu ---"
$p = Get-Process victory -ErrorAction SilentlyContinue
if ($p) { "STILL RUNNING pid=$($p.Id)" } else { "FREE" }
"--- run107 log ---"
Test-Path '@WORK@\victory-cache\logs\run107.err'
