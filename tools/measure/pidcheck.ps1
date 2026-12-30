$p = Get-Process -Id 27732 -ErrorAction SilentlyContinue
if ($p) { "pid 27732 = $($p.ProcessName)" } else { "pid 27732 gone" }
Get-Content '@WORK@\victory-cache\setup-log.txt' -Tail 3
