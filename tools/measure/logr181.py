pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 247 | R180 slice-1 (banked r170 env + range-precise once, textures still full-clear): PRISON 18.6 med (19.2 last, 29n), prep 36.5 (copies 11.9/18.2MB vs banked 17.4/21.5), transit 5.3, 2 hitches MISSING 261/168ms, shared max 4.2GB, dedicated max 13.0/14.26, commit max 47.7GB. Code clean, improved, not a regression | 18.6 | 4.2 max | 13.0 max | run180.err |\n'
dd += '| 248 | R181 QUEUED (banked r170 env + slices 1+2 incl texture spans; single delta vs R180 is texture precision; kill VICTORY_REFRESH_ONCE=0) | — | — | — | — | run181.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
