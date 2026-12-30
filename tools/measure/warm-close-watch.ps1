# Waits for larp to finish making its pipelines (the log's "every queued one is made"), then closes it
# cleanly (WM_SYSCOMMAND/SC_CLOSE, as Alt+F4) once its CPU use stays under $Below percent of the whole
# machine for $Seconds seconds in a row. Writes what it saw to $Out.
param([string]$Log = '@WORK@\runners\Larp-amd124\logs\play-ports-4k-defer1.log.err',
      [string]$Name = 'larp-ports', [int]$Below = 50, [int]$Seconds = 30, [int]$MaxMinutes = 120,
      [string]$Out = '@WORK@\victory-cache\xperf\warm-close-watch.txt')
$cpus = [Environment]::ProcessorCount
$t0 = Get-Date
function Say($m) { $line = "{0:HH:mm:ss} {1}" -f (Get-Date), $m; Add-Content -Path $Out -Value $line; Write-Host $line }
Set-Content -Path $Out -Value "watch start, $cpus logical CPUs, close below $Below% for $Seconds s after pipelines are made"
$p = $null
while (-not $p -and ((Get-Date) - $t0).TotalMinutes -lt 5) { $p = Get-Process -Name $Name -ErrorAction SilentlyContinue | Select-Object -First 1; Start-Sleep 2 }
if (-not $p) { Say 'larp never started'; exit 2 }
Say "larp pid $($p.Id)"
$made = $false; $calm = 0; $prev = $p.TotalProcessorTime; $pt = Get-Date
while (-not $p.HasExited -and ((Get-Date) - $t0).TotalMinutes -lt $MaxMinutes) {
    Start-Sleep -Seconds 1
    $p.Refresh(); if ($p.HasExited) { break }
    $now = Get-Date; $cpu = $p.TotalProcessorTime
    $pct = 100 * ($cpu - $prev).TotalSeconds / (($now - $pt).TotalSeconds * $cpus)
    $prev = $cpu; $pt = $now
    if (-not $made) {
        $made = [bool](Select-String -Path $Log -Pattern 'every queued one is made' -SimpleMatch -Quiet -ErrorAction SilentlyContinue)
        if ($made) { Say ('pipelines made; cpu now {0:N0}%' -f $pct) }
        continue
    }
    if ($pct -lt $Below) { $calm++ } else { $calm = 0 }
    if ($calm % 10 -eq 1 -or $calm -eq $Seconds) { Say ('cpu {0:N0}%, calm {1} s' -f $pct, $calm) }
    if ($calm -ge $Seconds) {
        Say 'closing: SC_CLOSE'
        & '@WORK@\victory-cache\scripts\close-larp.ps1' -Names $Name | ForEach-Object { Say $_ }
        if ($p.WaitForExit(60000)) { Say "ended, exit code $($p.ExitCode)" } else { Say 'still running 60 s after the close' }
        exit 0
    }
}
if ($p.HasExited) { Say "larp ended on its own, exit code $($p.ExitCode)" } else { Say 'gave up: time limit' }
