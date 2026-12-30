$t = Get-Content '@WORK@\victory-cache\setup-log.txt' -Tail 4
$t
"--- gpu ---"
$p = Get-Process victory -ErrorAction SilentlyContinue
if ($p) { "RUNNING pid=$($p.Id)" } else { "FREE" }
