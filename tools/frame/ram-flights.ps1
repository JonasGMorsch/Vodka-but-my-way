# 12/28, about 30 minutes with nobody at the PC. 1: the trace in the game, and how much of the 6 GB block direct drawing writes. 2: direct drawing with and without the block.
# 3: the older renderer as a tester gets it (no switches), 2 GB of unpacked files against 12.
$ErrorActionPreference = 'Stop'; $w = '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $s = '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve'; $conf = "$s\config.local.json"
function Loop { powershell -NoProfile -ExecutionPolicy Bypass -File "$s\loop.ps1" @args }
try {
    Copy-Item "$w\config.local.json" $conf -Force
    $look = Start-Process powershell -PassThru -WindowStyle Hidden -RedirectStandardOutput "$w\block.txt" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -Command `"while (-not (Get-ChildItem '$w\work\logs\*trace*.go' | Where-Object LastWriteTime -gt (Get-Date).AddMinutes(-2))) { Start-Sleep 2 }; Start-Sleep 24; & '@WORK@\victory-cache\scripts\block_used.ps1'`""
    Loop trace; if (-not $look.WaitForExit(30000)) { Stop-Process -Id $look.Id }; '--- the block:'; Get-Content "$w\block.txt"
    Loop ab 'with:' 'without:LARP_LARGE_HEAP_MB=' -Starts 6
    $c = [IO.File]::ReadAllText("$w\config.local.json") | ConvertFrom-Json; $c.base = @($c.base -split '\s+' | Where-Object { $_ -like 'LARP_DISPLAY=*' }) -join ' '; $c.resolution = '2560x1440'; [IO.File]::WriteAllText($conf, ($c | ConvertTo-Json -Depth 5))
    Loop ab 'store2:LARP_INFLATE_CACHE_MB=2048' 'store12:LARP_INFLATE_CACHE_MB=12288' -Starts 4
} finally { Remove-Item $conf -ErrorAction SilentlyContinue }
