$Dst = '@WORK@\to-team\fixes-20261128'
$Src = '@WORK@\victory-fork-privado-AMD-BR-main'
$files = @(
  'crates\victory-gpu\src\ambient.rs',
  'crates\victory-gpu\src\draw.rs',
  'crates\victory-gpu\src\pipeline.rs',
  'crates\victory-gpu\src\host.rs',
  'crates\victory-gpu\src\descriptor\host.rs',
  'crates\victory-gpu\src\descriptor.rs',
  'crates\victory-gpu\src\inplace.rs',
  'crates\victory-gpu\src\frame.rs',
  'crates\victory-loader\src\frame_rate.rs',
  'crates\victory-loader\src\resolution.rs',
  'crates\victory-loader\src\lib.rs',
  'apps\victory\src\run.rs'
)
foreach ($f in $files) {
  $d = Join-Path $Dst (Join-Path 'files' (Split-Path $f -Parent))
  New-Item -ItemType Directory -Path $d -Force | Out-Null
  Copy-Item (Join-Path $Src $f) (Join-Path $Dst (Join-Path 'files' $f)) -Force
}
New-Item -ItemType Directory -Path (Join-Path $Dst 'bin') -Force | Out-Null
Copy-Item (Join-Path $Src 'target\release\victory.exe') (Join-Path $Dst 'bin\victory-patched.exe') -Force
'pack refreshed'
Get-ChildItem (Join-Path $Dst 'files') -Recurse -File | Measure-Object | Select-Object -ExpandProperty Count
