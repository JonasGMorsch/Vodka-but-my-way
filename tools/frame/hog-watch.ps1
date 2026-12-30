# 12/30: beside a flight: in every lap, 20 s after it began, another program takes 3 GB of the card for 35 s. Writes holds.txt into the run's folder (seconds of the day, UTC). Ends when -Until is gone.
param([Parameter(Mandatory)][int]$Until, [int]$MiB = 3000, [int]$After = 20, [int]$Keep = 35)
$runs = '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\runs'; $h = '@WORK@\victory-cache\tools\hold-card\target\release\hold-card.exe'; $old = @(Get-ChildItem $runs -Directory | ForEach-Object Name); $done = @{}
while (Get-Process -Id $Until -ErrorAction SilentlyContinue) {
    Start-Sleep -Milliseconds 500; $r = Get-ChildItem $runs -Directory | Where-Object Name -notin $old | Select-Object -Last 1; if (-not $r -or -not (Test-Path "$($r.FullName)\scenario.jsonl")) { continue }
    try { $f = New-Object IO.FileStream "$($r.FullName)\scenario.jsonl", 'Open', 'Read', 'ReadWrite, Delete'; $t = (New-Object IO.StreamReader $f).ReadToEnd(); $f.Close() } catch { continue }
    $n = [regex]::Matches($t, '"event":"phase","name":"flight"').Count
    if ($n -gt [int]$done[$r.Name]) {
        $done[$r.Name] = $n; Start-Sleep $After; $a = [DateTime]::UtcNow.TimeOfDay.TotalSeconds; $p = Start-Process $h -ArgumentList $MiB, 0, $Keep -WindowStyle Hidden -PassThru
        while (-not $p.HasExited) { Start-Sleep -Milliseconds 200 }; [IO.File]::AppendAllText("$($r.FullName)\holds.txt", ('{0:0}-{1:0}' -f $a, [DateTime]::UtcNow.TimeOfDay.TotalSeconds) + "`n")
    }
}
