"""Port the BC1 bake-result dump (ours capture.rs/list.rs, 12/02) into guest's capture.rs/list.rs."""
import re
O = '@WORK@/victory-fork-privado-AMD-BR-main/crates/victory-gpu/src/'
M = '@WORK@/guest-src/d3d12/crates/leonida-gpu/src/'
ours = open(O + 'capture.rs', encoding='utf-8').read()
cap = open(M + 'capture.rs', encoding='utf-8').read()
anchor = '        let rows = std::slice::from_raw_parts(data.cast::<u8>(), pitch * f.Height as usize);\n'
i = ours.index('        // Block-compressed: the footprint')
block = ours[i:ours.index(anchor, i)]
assert cap.count(anchor) == 1 and 'bc_block_bytes' not in cap
cap = cap.replace(anchor, block + anchor)
j = ours.index('/// Bytes of a 4x4 block')
helpers = ours[j:ours.index('fn half(h: u16)', j)]
cap = cap.replace('fn half(h: u16) -> f32 {', helpers + 'fn half(h: u16) -> f32 {', 1)
open(M + 'capture.rs', 'w', encoding='utf-8', newline='').write(cap)
lst = open(M + 'list.rs', encoding='utf-8').read()
a = '        crate::texture::host_write_listed(list, dst.resource, to);\n'
assert lst.count(a) == 1
lst = lst.replace(a, a + '        // Texture-copy destinations of dumped frames are saved too (the bake\'s BC1 results,\n'
                  '        // LEONIDA_DUMP_TARGETS + LEONIDA_DUMP_SIZE=128x128).\n'
                  '        crate::capture::note_target(dst.resource as crate::object::This);\n')
open(M + 'list.rs', 'w', encoding='utf-8', newline='').write(lst)
print('ported')
