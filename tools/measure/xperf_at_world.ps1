# Elevated: waits for $Log to show the world (a 5 s line over 500 draws), then $Delay s more, then a
# $Seconds s CPU trace with xperf_capture.ps1 named $Name. For A/B runs: the same moment in each run.
param([string]$Log, [int]$Delay = 120, [int]$Seconds = 15, [string]$Name)
$out = "@WORK@\victory-cache\xperf\$Name-at-world.txt"
"wait $(Get-Date -Format s)" | Set-Content $out
$t0 = Get-Date
$hit = $null
while (-not $hit -and ((Get-Date) - $t0).TotalMinutes -lt 20) {
    $hit = Select-String -Path $Log -Pattern '(\d+) draws/frame' -ErrorAction SilentlyContinue |
        Where-Object { [int]$_.Matches[0].Groups[1].Value -gt 500 } | Select-Object -First 1
    if (-not $hit) { Start-Sleep 2 }
}
if (-not $hit) { 'no world' | Add-Content $out; exit 2 }
"world $(Get-Date -Format s): $($hit.Line.Substring(0, 27))" | Add-Content $out
Start-Sleep -Seconds $Delay
"capture start $(Get-Date -Format s)" | Add-Content $out
& '@WORK@\victory-cache\scripts\xperf_capture.ps1' -Seconds $Seconds -Name $Name
"capture done $(Get-Date -Format s)" | Add-Content $out
