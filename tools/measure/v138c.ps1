$t = Get-Content '@WORK@\victory-cache\scripts\launch_r138.ps1' -Raw
$m = [regex]::Match($t, '\$E = @\{(.*?)\n\}', 'Singleline')
$m.Groups[1].Value -split ';' | ForEach-Object { $_.Trim() } | Where-Object { $_ -match 'RELAY|READY|INPLACE|PORT_DES|PORT_CBV|BURY|THIN' }
