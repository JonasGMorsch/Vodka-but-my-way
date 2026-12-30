import subprocess
r = subprocess.run(['cargo', 'test', '-p', 'victory-gpu', '--locked', '--lib', '--',
                    'a_texture_asked_for_without_memory_is_not_cut_from_a_block'],
                   capture_output=True, text=True,
                   cwd=r'@WORK@\victory-fork-privado-AMD-BR-main')
out = r.stdout + r.stderr
for l in out.splitlines():
    if l.startswith('test ') or l.startswith('test result'):
        print(l[:160])
