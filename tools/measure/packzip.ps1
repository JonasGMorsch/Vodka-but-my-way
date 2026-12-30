New-Item -ItemType Directory -Path '@WORK@\to-team\fixes-20261129\bin' -Force | Out-Null
Copy-Item '@WORK@\victory-fork-privado-AMD-BR-main\target\release\victory.exe' '@WORK@\to-team\fixes-20261129\bin\victory-patched.exe' -Force
"binary in: " + (Get-Item '@WORK@\to-team\fixes-20261129\bin\victory-patched.exe').Length
Compress-Archive -Path '@WORK@\to-team\fixes-20261129\*' -DestinationPath '@HOME@/Downloads\fixes-20261129-rev4.zip' -Force
"zip: " + (Get-Item '@HOME@/Downloads\fixes-20261129-rev4.zip').Length
