# For each split branch of PR #2837: cargo test --workspace, then cargo check --workspace --features diagnostics,
# at idle priority with few jobs; stops at the first new WHEA memory error (see larp_build_watched.ps1).
# usage: powershell -File larp_split_check_watched.ps1 [-Branches split/loader,...] [-Jobs 8] [-Build]
param([string[]]$Branches = @('split/loader', 'split/audio', 'split/heapfeed', 'split/defer'), [int]$Jobs = 8,
      [string]$Repo = '@WORK@\runners\larp-split', [switch]$Build)
$Branches = $Branches | ForEach-Object { $_ -split "," } | Where-Object { $_ }
$log = '@WORK@\victory-cache\logs\larp-split-check.log'
$start = Get-Date
"start $($start.ToString('HH:mm:ss')) jobs $Jobs" | Set-Content $log
(Get-Process -Id $PID).PriorityClass = 'Idle'
$env:CARGO_BUILD_JOBS = "$Jobs"
function Invoke-Watched([string]$Name, [string[]]$CargoArgs) {
    $out = "@WORK@\victory-cache\logs\larp-split-$Name"
    $t = Get-Date
    $p = Start-Process cargo -ArgumentList $CargoArgs -WorkingDirectory $Repo -NoNewWindow -PassThru `
        -RedirectStandardError "$out.err" -RedirectStandardOutput "$out.out"
    $null = $p.Handle
    while (-not $p.HasExited) {
        Start-Sleep -Seconds 2
        $whea = Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=$start} -MaxEvents 1 -ErrorAction SilentlyContinue
        if ($whea) {
            "WHEA error at $($whea.TimeCreated.ToString('HH:mm:ss')) (id $($whea.Id)): stopped" | Add-Content $log
            Get-Process cargo, rustc -ErrorAction SilentlyContinue | Stop-Process -Force
            exit 2
        }
    }
    $p.WaitForExit()
    $fails = Select-String -Path "$out.out" -Pattern '^test result: FAILED|^failures:|panicked' | Select-Object -First 10 | ForEach-Object Line
    "$Name exit $($p.ExitCode) in $([int]((Get-Date) - $t).TotalSeconds) s" | Add-Content $log
    if ($fails) { $fails | Add-Content $log }
    Select-String -Path "$out.err" -Pattern '^error' | Select-Object -First 10 | ForEach-Object Line | Add-Content $log
    return $p.ExitCode
}
foreach ($b in $Branches) {
    git -C $Repo checkout -q $b 2>&1 | Add-Content $log
    $n = $b -replace '/', '-'
    "== $b $(git -C $Repo log --oneline -1)" | Add-Content $log
    $null = Invoke-Watched "$n-test" @('test', '--workspace')
    $null = Invoke-Watched "$n-diag" @('check', '--workspace', '--features', 'diagnostics')
    if ($Build) { $null = Invoke-Watched "$n-build" @('build', '--release', '-p', 'larp') }
}
"done in $([int]((Get-Date) - $start).TotalSeconds) s" | Add-Content $log
