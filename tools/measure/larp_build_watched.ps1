# Builds larp (release, profile as is) at idle priority with few jobs, and stops the build at the first new
# WHEA memory error (the PC hung on 12/07 12:30 during the R10 build after ~3900 corrected errors in 1 s,
# spread over all 64 GB). usage: powershell -File larp_build_watched.ps1 -Tag r10 [-Jobs 8]
param([string]$Tag = 'r10', [int]$Jobs = 8, [string]$Repo = '@WORK@\runners\larp-amd-rdna2', [string]$Pkg = 'larp', [int]$Burst = 20, [string]$Profile = 'release', [string]$Features = '')
$repo = $Repo
$log = "@WORK@\victory-cache\logs\larp-build-$Tag.log"
$start = Get-Date
"start $($start.ToString('HH:mm:ss')) jobs $Jobs" | Set-Content $log
(Get-Process -Id $PID).PriorityClass = 'Idle'
$env:PATH = 'C:\Program Files\LLVM\bin;' + $env:PATH   # clang-cl for the C parts (12/24): without it cl.exe builds them, slower
$env:CC_PREFER_CLANG_CL_OVER_MSVC = '1'
$env:CARGO_BUILD_JOBS = "$Jobs"
$cargoArgs = @('build', '--profile', $Profile, '-p', $Pkg) + $(if ($Features) { @('--features', $Features) } else { @() })
$p = Start-Process cargo -ArgumentList $cargoArgs -WorkingDirectory $repo -NoNewWindow -PassThru `
    -RedirectStandardError "$log.err" -RedirectStandardOutput "$log.out"
$null = $p.Handle  # keeps the handle so ExitCode is filled
$stopped = $false
while (-not $p.HasExited) {
    Start-Sleep -Seconds 2
    # 12/16: single corrected errors (id 47) come every few minutes, also at idle and in play; the 12/07 hang
    # was a burst (~3900 in 1 s). Stop at a burst: -Burst or more WHEA events in the last 10 s.
    $whea = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=(Get-Date).AddSeconds(-10)} -MaxEvents $Burst -ErrorAction SilentlyContinue)
    if ($whea.Count -ge $Burst) {
        "WHEA burst: $($whea.Count) events in 10 s at $($whea[0].TimeCreated.ToString('HH:mm:ss')) (id $($whea[0].Id)): build stopped" | Add-Content $log
        Get-Process cargo, rustc -ErrorAction SilentlyContinue | Stop-Process -Force
        $stopped = $true
        break
    }
}
$p.WaitForExit()
Get-Content "$log.err" | Select-String -Pattern '^error|^warning:|Finished' | ForEach-Object Line | Add-Content $log
if ($stopped) { exit 2 }
$n = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=$start} -ErrorAction SilentlyContinue).Count
"WHEA events during the build: $n" | Add-Content $log
"exit $($p.ExitCode) in $([int]((Get-Date) - $start).TotalSeconds) s" | Add-Content $log
exit $p.ExitCode
