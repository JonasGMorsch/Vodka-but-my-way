$b = Get-Item '@WORK@\victory-fork-privado-AMD-BR-main\target\release\victory.exe'
Write-Output ("BIN: " + $b.LastWriteTime)
$files = @('crates\victory-gpu\src\ambient.rs','crates\victory-gpu\src\draw.rs','crates\victory-gpu\src\pipeline.rs','crates\victory-gpu\src\host.rs','crates\victory-gpu\src\descriptor\host.rs','crates\victory-gpu\src\inplace.rs','crates\victory-gpu\src\frame.rs','crates\victory-loader\src\resolution.rs','apps\victory\src\run.rs')
foreach ($f in $files) {
  $g = Get-Item ('@WORK@\victory-fork-privado-AMD-BR-main\' + $f)
  Write-Output ($g.LastWriteTime.ToString('HH:mm:ss') + '  ' + $f)
}
