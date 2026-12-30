$c = Get-Content '@WORK@\victory-cache\scripts\launch_r136.ps1' -Raw
$start = $c.IndexOf('$E = @{')
$seg = $c.Substring($start, 2500)
foreach ($ln in $seg -split "`n") {
  $t = $ln.Trim()
  if ($t -match 'AWAKE|DSTORAGE|TIMELINE|COPY_BESIDE|BURY_LAG|RELAY=|THIN=|INPLACE=|JOIN_PARTS') { $t }
}
