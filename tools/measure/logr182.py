pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 249 | R181 slices 1+2 (banked r170 env + range-precise once + texture spans): PRISON 19.2 med (20.0 last, 34n), prep 36.5/34.7 (copies 11.5-12.2ms, textures 0.0ms vs 1.7-2.2), transit 14.7 med (vs 5.3 R180), 1 hitch MISSING 96.6ms (vs 2x 261/168), shared max 4.2GB, dedicated max 14.3/14.26 OVER by 0.04, commit max 49.0GB. No removal. Slice delta (R181-R180): prison +0.6, transit +9.4, textures 1.7-2.2ms to 0.0 | 19.2 | 4.2 max | 14.3 max OVER | run181.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
