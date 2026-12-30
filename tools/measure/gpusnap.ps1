$samples = Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty CounterSamples
foreach ($s in $samples) {
  if ($s.CookedValue -gt 0.5) {
    "{0} = {1:N1}" -f $s.Path, $s.CookedValue
  }
}
'--- adapter ---'
$mem = Get-Counter '\GPU Adapter Memory(*)\*' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty CounterSamples
foreach ($s in $mem) {
  "{0} = {1:N0}" -f $s.Path, $s.CookedValue
}
