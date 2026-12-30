import shutil, os
repo = r'@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-gpu\src'
bak = r'@WORK@\victory-cache\scripts\bisect_bak'
os.makedirs(bak, exist_ok=True)
for f in ['residency.rs', 'pool.rs', 'port.rs']:
    shutil.copy(os.path.join(repo, f), os.path.join(bak, f))
    print('backed up', f)
