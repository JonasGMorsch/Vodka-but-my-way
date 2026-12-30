$t = Get-Content '@WORK@\victory-cache\setup-log.txt' -Tail 8
$t
"--- gpu ---"
$p = Get-Process victory -ErrorAction SilentlyContinue
if ($p) { "STILL RUNNING pid=$($p.Id)" } else { "FREE" }
