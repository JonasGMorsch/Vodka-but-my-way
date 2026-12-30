$ErrorActionPreference = 'Stop'; $w = '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $s = '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve'; $conf = "$s\config.local.json"
function Loop { powershell -NoProfile -ExecutionPolicy Bypass -File "$s\loop.ps1" @args }
try { Copy-Item "$w\config.local.json" $conf -Force; Loop trace 'one-gb:LARP_LARGE_HEAP_MB=1024'; Loop ab 'six-gb:' 'one-gb:LARP_LARGE_HEAP_MB=1024' -Starts 4 } finally { Remove-Item $conf -ErrorAction SilentlyContinue }
