# Flips NOSPIN live for PLAY-LARP-CPUPORTS-R4-FRAMES-*.cmd runs (LARP_FSR_FG_NO_SPIN_FILE): makes and
# removes Larp\nospin.on every -Seconds, -Rounds times (each round: on, then off), and logs each flip's
# local time. larp reads the file every 250 ms; the frame log's fg_no_spin column says what it applied.
# Ends with the file removed. usage: powershell -File nospin_toggle.ps1 [-Seconds 30] [-Rounds 3]
param([int]$Seconds = 30, [int]$Rounds = 3)
$flag = '@WORK@\runners\Larp\nospin.on'
$log = '@WORK@\victory-cache\logs\nospin-toggle.log'
function Note($what) { "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss.fff') $what" | Tee-Object -FilePath $log -Append }
Note "start: $Rounds rounds of $Seconds s on / $Seconds s off"
for ($i = 1; $i -le $Rounds; $i++) {
    New-Item -ItemType File -Path $flag -Force | Out-Null; Note "round $i NOSPIN on"
    Start-Sleep -Seconds $Seconds
    Remove-Item $flag -Force -ErrorAction SilentlyContinue; Note "round $i NOSPIN off"
    Start-Sleep -Seconds $Seconds
}
Note 'done (file removed)'
