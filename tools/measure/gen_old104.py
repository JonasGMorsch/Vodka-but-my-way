pack = r'@WORK@\to-team\fixes-20261129'
env = {}
for l in open(pack + r'\run-R104-banked.bat'):
    l = l.strip()
    if l.lower().startswith('set victory_'):
        k, v = l[4:].split('=', 1); env[k.strip()] = v.strip()
env['VICTORY_GAME_DIR'] = r'@GAME@'
env['VICTORY_DATA_DIR'] = r'@WORK@\victory-data'
env['VICTORY_CACHE_DIR'] = pack + r'\cache'
env['VICTORY_KEYS'] = ','.join(f'{t}:Enter' for t in [10,20,30,45,60,90,120,150,180,210,240,270,300,360,420,480,540,600,660,720,780,840,900,960,1020,1080,1140,1200,1260])
NL = '\r\n'
s = '# old104: user visual check (vest INMATE + phone + faces) on the 11/29 00:06 R104 rev4 binary (6-9 fps era), its banked .bat env + own cache.' + NL
s += f"$Pack='{pack}'" + NL + "New-Item -ItemType Directory -Force (Join-Path $Pack 'cache') | Out-Null" + NL
s += "Get-ChildItem Env: | Where-Object Name -like 'VICTORY_*' | ForEach-Object { Remove-Item ('Env:' + $_.Name) }" + NL
for k, v in env.items():
    s += f"[Environment]::SetEnvironmentVariable('{k}','{v}','Process')" + NL
logs = r'@WORK@\victory-cache\logs'
game = r'@GAME@\game_scarlett_master.exe'
s += 'Set-Location $Pack' + NL + f"& (Join-Path $Pack 'bin\victory-patched.exe') run '{game}' --console series-s --execute 2> '{logs}\old104.err' > '{logs}\old104.out'" + NL
open('launch_old104.ps1', 'w', encoding='utf-8-sig').write(s)
print(len(env), 'vars')
