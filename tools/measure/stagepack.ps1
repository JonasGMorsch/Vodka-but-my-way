$src = '@WORK@\victory-fork-privado-AMD-BR-main'
$dst = '@WORK@\to-team\fixes-20261129\files'
$files = @(
  'apps\victory\src\run.rs',
  'crates\victory-gpu\src\ambient.rs',
  'crates\victory-gpu\src\descriptor.rs',
  'crates\victory-gpu\src\draw.rs',
  'crates\victory-gpu\src\frame.rs',
  'crates\victory-gpu\src\host.rs',
  'crates\victory-gpu\src\inplace.rs',
  'crates\victory-gpu\src\pipeline.rs',
  'crates\victory-gpu\src\descriptor\host.rs',
  'crates\victory-loader\src\frame_rate.rs',
  'crates\victory-loader\src\lib.rs',
  'crates\victory-loader\src\resolution.rs'
)
foreach ($f in $files) {
  $d = Join-Path $dst $f
  New-Item -ItemType Directory -Path (Split-Path $d) -Force | Out-Null
  Copy-Item (Join-Path $src $f) $d -Force
}
"staged $(($files | Measure-Object).Count) files"
