# Waits for $Name's log to show the world (a 5 s line over 500 draws), keeps it $Seconds more, closes the game,
# waits for the launcher to save its log, then starts $Next (a .cmd) if given. Writes what it did to $Out.
param([string]$Name = 'larp-2289a', [string]$Log, [int]$Seconds = 297, [string]$Next = '',
      [string]$Out = '@WORK@\victory-cache\logs\ab-timed-close.txt')
function Say($m) { "{0:HH:mm:ss} {1}" -f (Get-Date), $m | Add-Content $Out }
Say "watch $Name, $Seconds s in world, then $Next"
$t0 = Get-Date
while (((Get-Date) - $t0).TotalMinutes -lt 20) {
    $hit = Select-String -Path $Log -Pattern '(\d+) draws/frame' -ErrorAction SilentlyContinue |
        Where-Object { [int]$_.Matches[0].Groups[1].Value -gt 500 } | Select-Object -First 1
    if ($hit) { break }
    if (-not (Get-Process -Name $Name -ErrorAction SilentlyContinue)) { Say 'game ended before the world'; exit 2 }
    Start-Sleep 2
}
if (-not $hit) { Say 'no world in 20 min'; exit 3 }
Say "in world: $($hit.Line.Substring(0, 27))"
Start-Sleep -Seconds $Seconds
$p = Get-Process -Name $Name -ErrorAction SilentlyContinue | Select-Object -First 1
if ($p) {
    $null = $p.CloseMainWindow(); $null = $p.WaitForExit(15000)
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force; Say 'closed (forced)' } else { Say 'closed' }
}
Start-Sleep 10
if ($Next) { Start-Process cmd -ArgumentList '/c', $Next -WorkingDirectory (Split-Path $Next); Say "started $Next" }
