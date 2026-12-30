# Elevated (12/25): for each run label in turn, a CPU + GPU queue trace round the START of its flight: from $Delay s into the
# 14 s warm-up on, $Seconds s long. trace_at_flight.ps1 begins 14 s into the flight and never sees it.
param([string]$Labels, [int]$Delay = 9, [int]$Seconds = 9)
$logs = '@WORK@\GTA6\PrivateBuildV6\logs'
foreach ($Label in $Labels.Split(',')) {
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalMinutes -lt 8) {
        $l = Get-ChildItem "$logs\bench-*-$Label.log" -ErrorAction SilentlyContinue | Select-Object -Last 1
        if ($l -and (Select-String -Path $l.FullName -Pattern 'phase warmup' -Quiet)) {
            Start-Sleep -Seconds $Delay
            & '@WORK@\victory-cache\scripts\xperf_capture.ps1' -Seconds $Seconds -Name $Label
            break
        }
        Start-Sleep 1
    }
}
