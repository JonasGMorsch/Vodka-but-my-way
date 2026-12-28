# Power, load, clocks, temperatures and memory of processor and graphics card, one line every few seconds while the game runs. Started by loop.ps1.
# Needs LibreHardwareMonitorLib.dll (https://github.com/LibreHardwareMonitor/LibreHardwareMonitor, MPL-2.0; not part of this repository) and an administrator window: without one the power figures are missing.
# Columns: qpc_100ns, then "<hardware>|<sensor>|<kind>" each. SPDX-License-Identifier: GPL-3.0-or-later
param([Parameter(Mandatory)][string]$Dll, [Parameter(Mandatory)][string]$Out, [Parameter(Mandatory)][string]$Process, [int]$Every = 5, [int]$Minutes = 40)
try { (Get-Process -Id $PID).PriorityClass = 'Idle' } catch { }
Add-Type -Path $Dll
$pc = New-Object LibreHardwareMonitor.Hardware.Computer
$pc.IsCpuEnabled = $true; $pc.IsGpuEnabled = $true; $pc.IsMemoryEnabled = $true; $pc.Open()
$skip = '^CPU Core #\d+( Distance to TjMax)?\|(Temperature|Voltage)$'
function Read-Sensors {
    $v = [ordered]@{}
    foreach ($hw in $pc.Hardware) {
        $hw.Update()
        foreach ($s in @($hw.Sensors) + @($hw.SubHardware | ForEach-Object { $_.Update(); $_.Sensors })) {
            if ($null -eq $s.Value -or "$($s.Name)|$($s.SensorType)" -match $skip) { continue }
            $k = ('{0}|{1}|{2}' -f $s.Hardware.Name, $s.Name, $s.SensorType).Replace(',', ';'); $n = 2; $b = $k
            while ($v.Contains($k)) { $k = "$b #$n"; $n++ }
            $v[$k] = ([math]::Round([double]$s.Value, 2)).ToString([Globalization.CultureInfo]::InvariantCulture)
        }
    }
    $v
}
$end = (Get-Date).AddMinutes($Minutes); $game = $null; $cols = $null
while ((Get-Date) -lt $end) {
    if (-not $game) { $game = Get-Process -Name $Process -ErrorAction SilentlyContinue | Select-Object -First 1; if (-not $game) { Start-Sleep 2; continue } }
    if ($game.HasExited) { break }
    $t = [long]([Diagnostics.Stopwatch]::GetTimestamp() * (10000000.0 / [Diagnostics.Stopwatch]::Frequency)); $v = Read-Sensors
    if (-not $cols) { $cols = @($v.Keys); ('qpc_100ns,' + ($cols -join ',')) | Set-Content $Out -Encoding UTF8 }
    ("$t," + (($cols | ForEach-Object { if ($v.Contains($_)) { $v[$_] } }) -join ',')) | Add-Content $Out -Encoding UTF8
    Start-Sleep $Every
}
$pc.Close()
