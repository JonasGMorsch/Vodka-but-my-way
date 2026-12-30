New-Item -ItemType Directory -Path '@WORK@\to-team\fixes-20261128\files\crates\victory-loader\src' -Force | Out-Null
New-Item -ItemType Directory -Path '@WORK@\to-team\fixes-20261128\files\apps\victory\src' -Force | Out-Null
Copy-Item '@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-loader\src\frame_rate.rs' '@WORK@\to-team\fixes-20261128\files\crates\victory-loader\src\frame_rate.rs'
Copy-Item '@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-loader\src\resolution.rs' '@WORK@\to-team\fixes-20261128\files\crates\victory-loader\src\resolution.rs'
Copy-Item '@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-loader\src\lib.rs' '@WORK@\to-team\fixes-20261128\files\crates\victory-loader\src\lib.rs'
Copy-Item '@WORK@\victory-fork-privado-AMD-BR-main\apps\victory\src\run.rs' '@WORK@\to-team\fixes-20261128\files\apps\victory\src\run.rs'
'pkg done'
Get-ChildItem '@WORK@\to-team\fixes-20261128\files' -Recurse -File | Select-Object FullName
