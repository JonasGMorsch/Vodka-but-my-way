Get-ChildItem @WORK@\to-team\fixes-20261128 -Recurse -File |
  Select-Object Name, @{n='MB';e={[math]::Round($_.Length/1MB,1)}}
Get-Content @WORK@\victory-cache\setup-log.txt -Tail 2
