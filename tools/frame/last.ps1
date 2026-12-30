$ErrorActionPreference = 'Stop'; $w = '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $s = '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve'; $conf = "$s\config.local.json"
function Loop { powershell -NoProfile -ExecutionPolicy Bypass -File "$s\loop.ps1" @args }
try {
$c = [IO.File]::ReadAllText("$w\config.local.json") | ConvertFrom-Json; $c.base = @($c.base -split '\s+' | Where-Object { $_ -like 'LARP_DISPLAY=*' }) -join ' '; $c.resolution = '2560x1440'; $c.exe = "$w\build2\vodka.exe"; [IO.File]::WriteAllText($conf, ($c | ConvertTo-Json -Depth 5)); Loop trace } finally { Remove-Item $conf -ErrorAction SilentlyContinue }
