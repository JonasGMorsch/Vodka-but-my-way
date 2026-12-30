# 12/29: does the late start of the game's tick (LARP_PC_LATE, build24) make the input younger, and what does it cost? Native renderer with the switches of switches.json, 4K, XeSS 2x (the
# flights' settings.ini has it), pacing off, on, and on with the late start. The log says every 300 frames how old the input is when the picture goes to the window. -Show starts nothing.
param([switch]$Show, [int]$Starts = 6)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; $b = "$w\build24\vodka.exe"
if (-not $Show -and -not (Test-Path $b)) { throw "missing: $b" }
$line = & "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }
$all = (($line -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$b") + ' LARP_LOG=info LARP_DELAY_STATS=1'
$sets = @("free:$all LARP_FRAME_PACING=0", "even:$all LARP_FRAME_PACING=1", "late:$all LARP_FRAME_PACING=1 LARP_PC_LATE=5")
if ($Show) { $sets; return }
$began = Get-Date
& "$l\loop.ps1" ab @sets -Starts $Starts -Track lap-day *> "$w\late.out"
# (A start's log is called after its set and ends with the folder of the run.)
Get-ChildItem "$w\work\logs\t*.log" | Where-Object { $_.LastWriteTime -gt $began -and $_.Name -match '-(free|even|late)\.log$' } | Sort-Object LastWriteTime | ForEach-Object {
    $of = ([regex]'complete: (\S+)\\run\.json').Match([IO.File]::ReadAllText($_.FullName)).Groups[1].Value; $_.BaseName
    if ($of) { [regex]::Matches([IO.File]::ReadAllText("$of\victory.log"), 'input is [^\r\n]*') | ForEach-Object { "   $($_.Value)" } } } | Out-File "$w\late-ages.txt" -Encoding utf8
