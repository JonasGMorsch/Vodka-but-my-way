param([string]$Run = 'run112b', [int]$Every = 10)
$Cache = '@WORK@\victory-cache'
$Log = Join-Path $Cache 'logs'
$Out = Join-Path $Log ($Run + '.usage')
$Err = Join-Path $Log ($Run + '.err')
Add-Content $Out ("# t engine-pid-pct... | sharedGB dedicatedGB commitGB availMB privGB | fps draws prep")
while (Get-Process victory -ErrorAction SilentlyContinue) {
  $t = Get-Date -Format 'HH:mm:ss'
  try {
    $eng = Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction Stop | Select-Object -ExpandProperty CounterSamples | Where-Object { $_.CookedValue -gt 0.5 } | ForEach-Object { ($_.Path -replace '^.*\(|\)\\.*$|_engtype_',' ') + ('{0:N0}' -f $_.CookedValue) }
    # Per-process GPU memory of victory.exe (the adapter LUID changes every boot: never hardcode it).
    $vp = (Get-Process victory -ErrorAction Stop | Select-Object -First 1).Id
    $mem = Get-Counter "\GPU Process Memory(pid_$($vp)_*)\Shared Usage", "\GPU Process Memory(pid_$($vp)_*)\Dedicated Usage" -ErrorAction Stop | Select-Object -ExpandProperty CounterSamples
    $sh = ($mem | Where-Object { $_.Path -match 'shared usage' } | Measure-Object CookedValue -Sum).Sum / 1GB
    $dd = ($mem | Where-Object { $_.Path -match 'dedicated usage' } | Measure-Object CookedValue -Sum).Sum / 1GB
    $os = Get-Counter '\Memory\Committed Bytes','\Memory\Available MBytes' -ErrorAction Stop | Select-Object -ExpandProperty CounterSamples
    $commit = ($os | Where-Object { $_.Path -match 'Committed Bytes' } | Select-Object -First 1).CookedValue / 1GB
    $avail = ($os | Where-Object { $_.Path -match 'Available MBytes' } | Select-Object -First 1).CookedValue / 1GB
    $pv = Get-Process victory -ErrorAction SilentlyContinue | ForEach-Object { $_.PrivateMemorySize64 / 1GB } | Measure-Object -Sum | Select-Object -ExpandProperty Sum
  } catch { $eng = @('counter-fail'); $sh = 0; $dd = 0; $commit = 0; $avail = 0; $pv = 0 }
  try {
    $tail = Get-Content $Err -Tail 30 -ErrorAction Stop | Out-String
    $txt = $tail -replace "`e\[[0-9;]*m", ''
    $m = [regex]::Matches($txt, '(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws')
    if ($m.Count -gt 0) { $last = $m[$m.Count-1]; $fps = $last.Groups[1].Value + '/' + $last.Groups[5].Value + '/' + $last.Groups[3].Value } else { $fps = 'nodata' }
  } catch { $fps = 'nolog' }
  Add-Content $Out ("{0} | {1} | S={2:N1} D={3:N1} C={4:N1}/{5:N0}M P={6:N1} | {7}" -f $t, ($eng -join ' '), $sh, $dd, $commit, $avail, $pv, $fps)
  Start-Sleep -Seconds $Every
}
Add-Content $Out '# sampler end (no victory process)'
