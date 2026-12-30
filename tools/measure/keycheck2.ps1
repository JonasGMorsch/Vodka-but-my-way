$keys = @('VICTORY_RESIDENCY','VICTORY_SYNC_FINE','VICTORY_COPIES_IN_PLACE','VICTORY_RELAY_COPY','VICTORY_PORT_GUARD_PLAN','VICTORY_CARD_ROOM_FOR_BUFFERS','VICTORY_POOL_SMALL','VICTORY_CARD_BUFFERS_MB','VICTORY_LATE_WAIT')
$files = Get-ChildItem -Recurse -File '@WORK@\victory-fork-privado-AMD-BR-main\crates'
foreach ($k in $keys) {
  $hit = $false
  foreach ($f in $files) { if (Select-String -Path $f.FullName -Pattern $k -Quiet) { $hit = $true; break } }
  if ($hit) { "HAVE $k" } else { "MISS $k" }
}
