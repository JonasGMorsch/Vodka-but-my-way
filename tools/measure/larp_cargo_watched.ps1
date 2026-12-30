# One cargo command at idle priority with few jobs; stops at the first new WHEA memory error
# (see larp_build_watched.ps1). usage: powershell -File larp_cargo_watched.ps1 -Tag t -Cargo 'test -p larp-gpu'
param([string]$Tag = 'cargo', [int]$Jobs = 8, [string]$Repo = '@WORK@\runners\larp-split',
      [Parameter(Mandatory = $true)][string]$Cargo)
$CargoArgs = $Cargo -split ' +'
$log = "@WORK@\victory-cache\logs\larp-cargo-$Tag.log"
$start = Get-Date
"start $($start.ToString('HH:mm:ss')) cargo $($CargoArgs -join ' ')" | Set-Content $log
(Get-Process -Id $PID).PriorityClass = 'Idle'
$env:CARGO_BUILD_JOBS = "$Jobs"
$p = Start-Process cargo -ArgumentList $CargoArgs -WorkingDirectory $Repo -NoNewWindow -PassThru `
    -RedirectStandardError "$log.err" -RedirectStandardOutput "$log.out"
$null = $p.Handle
while (-not $p.HasExited) {
    Start-Sleep -Seconds 2
    $whea = Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=$start} -MaxEvents 1 -ErrorAction SilentlyContinue
    if ($whea) { "WHEA error at $($whea.TimeCreated.ToString('HH:mm:ss')): stopped" | Add-Content $log; Get-Process cargo, rustc -ErrorAction SilentlyContinue | Stop-Process -Force; exit 2 }
}
$p.WaitForExit()
Select-String -Path "$log.out" -Pattern '^test result|FAILED|panicked' | ForEach-Object Line | Add-Content $log
Select-String -Path "$log.err" -Pattern '^(error|warning)' -Context 0,6 | ForEach-Object { $_.ToString() } | Add-Content $log
"exit $($p.ExitCode) in $([int]((Get-Date) - $start).TotalSeconds) s" | Add-Content $log
exit $p.ExitCode
