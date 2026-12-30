$p = Get-Process victory -ErrorAction SilentlyContinue
if ($p) { "BUSY: $($p.Id)" } else { "FREE" }
