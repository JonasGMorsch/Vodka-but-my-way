param([string]$Exe = '')
$ErrorActionPreference = 'Stop'; $w = '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $s = '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve'; $conf = "$s\config.local.json"
try { $c = [IO.File]::ReadAllText("$w\config.local.json") | ConvertFrom-Json; $c.base = @($c.base -split '\s+' | Where-Object { $_ -like 'LARP_DISPLAY=*' }) -join ' '; $c.resolution = '2560x1440'; if ($Exe) { $c.exe = $Exe }; [IO.File]::WriteAllText($conf, ($c | ConvertTo-Json -Depth 5))
powershell -NoProfile -ExecutionPolicy Bypass -File "$s\loop.ps1" ab 'usual:LARP_INFLATE_CACHE_MB=2048' 'cores:LARP_INFLATE_CACHE_MB=2048 LARP_DRIVER_CORES=2' -Starts 4 } finally { Remove-Item $conf -ErrorAction SilentlyContinue }
