$t = Get-Content '@WORK@\victory-cache\scripts\launch_r141.ps1' -Raw
$m = [regex]::Match($t, '(?s)\$E = @\{(.*?)\n\}')
$m.Groups[1].Value -split ';' | ForEach-Object { $_.Trim() }
