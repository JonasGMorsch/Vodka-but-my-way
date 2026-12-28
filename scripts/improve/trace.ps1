# Records for some seconds which threads of the game run, sleep and wake each other, 1,000 samples a second of what they run, straight into memory; then one file of about 2 MB a second.
# Started by `loop.ps1 trace` with administrator rights, which Windows asks for. It waits until the file -Go appears (the drive has begun) and ends with the game.
# SPDX-License-Identifier: GPL-3.0-or-later
param([Parameter(Mandatory)][string]$Process, [Parameter(Mandatory)][string]$Go, [Parameter(Mandatory)][string]$Out, [string]$Pdb = '', [int]$Seconds = 15, [int]$Minutes = 90)
$ErrorActionPreference = 'Stop'; $end = (Get-Date).AddMinutes($Minutes); $seen = $false
try {
    Add-Type -Path (Join-Path $PSScriptRoot 'native.cs') -ReferencedAssemblies System.Core
    while (-not (Test-Path -LiteralPath $Go)) { $g = Get-Process -Name $Process -ErrorAction SilentlyContinue; if ($g) { $seen = $true } elseif ($seen) { throw 'the game ended before the drive began' }; if ((Get-Date) -gt $end) { throw 'the drive never began' }; Start-Sleep -Milliseconds 500 }
    $g = Get-Process -Name $Process | Sort-Object WorkingSet64 | Select-Object -Last 1; $names = New-Object 'Collections.Generic.Dictionary[int,string]'; $add = { $g.Refresh(); foreach ($t in [ImproveLoop.Threads]::Of($g)) { $names[$t.Id] = $t.Name } }; & $add
    $symbols = New-Object ImproveLoop.Symbols ($(if ($Pdb) { $Pdb } else { Split-Path $g.Path })); foreach ($m in $g.Modules) { $symbols.Add($m.FileName, [uint64]$m.BaseAddress.ToInt64(), [uint32]$m.ModuleMemorySize) }
    $r = New-Object ImproveLoop.Recorder $g.Id, ([int[]]@($names.Keys)); $from = [Diagnostics.Stopwatch]::GetTimestamp(); if (-not $r.Start()) { throw $r.Failure }
    Start-Sleep $Seconds; $to = [Diagnostics.Stopwatch]::GetTimestamp(); & $add; $r.Stop(); if ($r.Failure) { throw $r.Failure }; if ($r.EventsLost) { throw "$($r.EventsLost) events were lost: the processor had no time for the trace" }
    [ImproveLoop.TraceFile]::Save("$Out.new", $r, $names, $symbols, $from, $to, [Diagnostics.Stopwatch]::Frequency); [IO.File]::Move("$Out.new", $Out)
} catch { [IO.File]::WriteAllText("$Out.txt", "$_"); exit 1 }
