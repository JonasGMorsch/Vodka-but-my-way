# 12/30: standing pictures without losses of three places by day (stand3d) and by night (stand3n), v9h with our programs and with PengVIn's forms, the owner's settings as cars-fly.ps1 has them. Into -To (not on D:).
param([Parameter(Mandatory)][string]$To, [string]$Tracks = 'stand3d,stand3n', [string]$Folder = 'wide-nospill-peng')
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
$all = ((& "$w\long-fly.ps1" -Name v9h -Show) -join ' ').Trim()
foreach ($t in $Tracks -split ',') { foreach ($n in 'ours', 'peng') {
    $more = $(if ($n -eq 'peng') { " LARP_PC_RENDER_SWAP=$v\bin\direct\$Folder" } else { '' }); $o = "$To\$t-$n"; New-Item -ItemType Directory -Force $o | Out-Null
    $s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\shots-window.ps1", '-Out', $o, '-Every', '3', '-Skip', '45', '-Max', '30', '-Burst', '2', '-Process', 'larp-134-v6', '-Png'
    $null = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\pengpics-$t-$n.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"other:$all`" `"${n}:$all$more`" -Starts 0 -Track $t"
    if (-not $s.HasExited) { Stop-Process -Id $s.Id }
    $r = Get-ChildItem "$w\work\runs" -Directory | Sort-Object Name | Select-Object -Last 1
    "$(Get-Date -Format HH:mm:ss) $t $n $($r.Name) pictures $(@(Get-ChildItem $o -Filter *.png).Count) peng files $(@(Select-String -LiteralPath "$($r.FullName)\victory.log" -SimpleMatch $Folder).Count) errors $(@(Select-String -LiteralPath "$($r.FullName)\victory.log" -Pattern ' ERROR ').Count)"
} }
