# 12/25: pictures of a drive from the moment its shaders are ready ("startup queue drained" in its log). usage: shots_when_ready.ps1 -Out <folder>
param([Parameter(Mandatory)][string]$Out)
$runs='@WORK@\GTA6\PrivateBuildV6\benchmarks'; $from=Get-Date
while ($true) {
  $r=Get-ChildItem $runs -Directory | Where-Object { $_.CreationTime -gt $from } | Sort-Object CreationTime | Select-Object -Last 1
  if ($r -and (Test-Path "$($r.FullName)\victory.log")) {
    $f=[IO.File]::Open("$($r.FullName)\victory.log",'Open','Read','ReadWrite'); $t=(New-Object IO.StreamReader $f).ReadToEnd(); $f.Close()
    if ($t.Contains('startup queue drained')) { break }
  }
  Start-Sleep 5
}
$p=Get-Process larp-134-v6 | Select-Object -First 1; $skip=[int]((Get-Date)-$p.StartTime).TotalSeconds
& "$PSScriptRoot\drive_shots.ps1" -Out $Out -Skip $skip -Every 2 -Max 60
