# Steps a PLAY-LARP-CPUPORTS-R7-LIVE-*.cmd run through setting combinations (LARP_LIVE_FILE =
# Larp\live.txt), -Seconds each, and logs each step's local time. larp reads the file every 250 ms;
# each step changes something, so each is one "live" generation in the frame log (step k = generation k).
# Ends with the file removed (defaults). usage: powershell -File live_round.ps1 [-Seconds 40] [-Preset r7|r8|r9|r10|r11] [-Place <decimal offset>]
# r10: the title's Sleep(0) poll at -Place (the report's +0x... place, in decimal) waits for a fence instead of spinning.
param([int]$Seconds = 40, [string]$Preset = 'r7', [long]$Place = 0)
$file = '@WORK@\runners\Larp\live.txt'
$log = '@WORK@\victory-cache\logs\live-round.log'
function Note($what) { "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss.fff') $what" | Tee-Object -FilePath $log -Append }
$r8 = @(
    'defer_drain=0 defer_threads=8 defer_chunk=384',   # 1 no lock (differs from the defaults)
    'defer_drain=1 defer_threads=8 defer_chunk=384',   # 2 round 8 defaults: per-draw lock
    'defer_drain=1 defer_threads=12 defer_chunk=384',  # 3
    'defer_drain=1 defer_threads=6 defer_chunk=384',   # 4
    'defer_drain=1 defer_threads=8 defer_chunk=256',   # 5
    'defer_drain=1 defer_threads=8 defer_chunk=768',   # 6
    'defer_drain=2 defer_threads=8 defer_chunk=384',   # 7 full drain (round 6)
    'defer_drain=1 defer_threads=8 defer_chunk=384'    # 8 repeat of 2 (drift)
)
$r9 = @(
    'feed_helpers=4 feed_min=4096',   # 1 helpers on (differs from the defaults: 0)
    'feed_helpers=0 feed_min=4096',   # 2 off (round 8)
    'feed_helpers=2 feed_min=4096',   # 3
    'feed_helpers=8 feed_min=4096',   # 4
    'feed_helpers=4 feed_min=1024',   # 5
    'feed_helpers=4 feed_min=16384',  # 6
    'feed_helpers=4 feed_min=4096 defer_threads=6',  # 7
    'feed_helpers=0 feed_min=4096 defer_threads=8',  # 8 repeat of 2 (drift)
    'feed_helpers=4 feed_min=4096 defer_threads=8'   # 9 repeat of 1 (drift)
)
$steps = @(
    'defer_drain=2 defer_threads=32 defer_chunk=384',  # 1 round 6 as it was
    'defer_drain=1 defer_threads=32 defer_chunk=384',  # 2 lock only
    'defer_drain=0 defer_threads=32 defer_chunk=384',  # 3 nothing
    'defer_drain=1 defer_threads=16 defer_chunk=384',  # 4
    'defer_drain=1 defer_threads=8 defer_chunk=384',   # 5
    'defer_drain=1 defer_threads=4 defer_chunk=384',   # 6
    'defer_drain=1 defer_threads=32 defer_chunk=128',  # 7
    'defer_drain=1 defer_threads=32 defer_chunk=1024', # 8
    'defer_drain=1 defer_threads=32 defer_chunk=4096', # 9
    'defer_drain=2 defer_threads=32 defer_chunk=384',  # 10 repeat of 1 (drift)
    'defer_drain=1 defer_threads=32 defer_chunk=384'   # 11 repeat of 2 (drift)
)
$r10 = @(
    "sleep0_place=$Place sleep0_wait=1",  # 1 the fence poll waits (differs from the defaults)
    'sleep0_place=0',                     # 2 off (as round 9)
    'sleep0_any=1 sleep0_wait=1',         # 3 every Sleep(0) poll waits
    "sleep0_place=$Place sleep0_wait=2",  # 4
    'sleep0_place=0 sleep0_any=0',        # 5 off again (drift)
    "sleep0_place=$Place sleep0_wait=1"   # 6 repeat of 1 (drift)
)
$r11 = @(
    'single_sided=1',  # 1 one-sided barriers wait on the other side's stages (differs from the defaults)
    'single_sided=0',  # 2 as now: ALL
    'single_sided=2',  # 3 dropped (larp before ed1da89)
    'single_sided=1',  # 4 repeat of 1
    'single_sided=0',  # 5 repeat of 2 (drift)
    'single_sided=2'   # 6 repeat of 3
)
if ($Preset -eq 'r11') { $steps = $r11 }
if ($Preset -eq 'r8') { $steps = $r8 }
if ($Preset -eq 'r10') { if ($Place -le 0) { Note 'r10 needs -Place'; exit 1 }; $steps = $r10 }
if ($Preset -eq 'r9') { $steps = $r9 }
Note "start ($Preset): $($steps.Count) steps of $Seconds s"
$k = 0
foreach ($s in $steps) {
    $k++
    ($s -split ' ') -join "`r`n" | Set-Content -Path $file -Encoding ascii
    Note "step $k : $s"
    Start-Sleep -Seconds $Seconds
}
Remove-Item $file -Force -ErrorAction SilentlyContinue
Note 'done (file removed: defaults)'
