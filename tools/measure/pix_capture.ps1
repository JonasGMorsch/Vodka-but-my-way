# One-frame PIX GPU capture of a running game, exported for reading without the PIX window (12/11).
# larp: start the game with LARP_PIX=1 (loads WinPixGpuCapturer.dll, needed for GPU captures) and
# LARP_PIX_MARKERS=1 (the title's own pass markers become PIX events).
#   powershell -File pix_capture.ps1 -Process larp-130 -Name world-1        GPU capture + event CSV
#   powershell -File pix_capture.ps1 -Process victory -Name drive -Timing   timing capture (any process, no DLL)
# Out: @WORK@\victory-cache\pix\<Name>.wpix, <Name>-events.csv (every event, all counters), <Name>.png
param([string]$Process = 'larp-130', [string]$Name = 'cap', [switch]$Timing, [int]$Ms = 3000)
$ErrorActionPreference = 'Stop'
$px = Get-ChildItem 'C:\Program Files\Microsoft PIX\*\pixtool.exe' | Sort-Object FullName | Select-Object -Last 1 -ExpandProperty FullName
$out = '@WORK@\victory-cache\pix'
$proc = Get-Process $Process | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1
if (-not $proc) { throw "no $Process window" }
$log = Join-Path $out "$Name-pixtool.log"
if ($Timing) {
    & $px "--log-file=$log" attach $proc.Id take-new-timing-capture (Join-Path $out "$Name-timing.wpix") "--duration=$Ms"
} else {
    & $px "--log-file=$log" attach $proc.Id take-capture --open save-capture (Join-Path $out "$Name.wpix") `
        save-screenshot (Join-Path $out "$Name.png") save-event-list (Join-Path $out "$Name-events.csv") '--counters=*'
}
"pixtool exit $LASTEXITCODE"
Get-ChildItem $out -Filter "$Name*" | Select-Object Name, @{n = 'MB'; e = { [math]::Round($_.Length / 1MB, 1) } }
