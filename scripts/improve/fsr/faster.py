"""FSR 4.1's programs in a faster form, made on this PC out of AMD's own library: the same picture, to the last bit, in less of the card's time.
usage: faster.py <folder with amd_fidelityfx_upscaler_dx12.dll> [folder to write to: <the first>\\faster]
What the runner does with them: `crates/hustler-pc/src/render/fidelityfx_faster.rs`. Timed on an RX 6800, 1920x1080 to 3840x2160, each against AMD's own in turns
(`the_passes_of_an_upscaling` in `fidelityfx_passes.rs`). A library of another version has other programs: those are left as they are.
SPDX-License-Identifier: GPL-3.0-or-later"""
import os,re,sys
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import straight,tools,wave,whole
# Which, how, and how many threads a wave has then (0: as the driver likes). `straight`: its loops undone and its weights written in; `whole`: only the rounding.
STRAIGHT={'633eaaa94904030f':64,'052cfdfb8394c70f':64,'8079837b68dc9970':64,'27ba2e4ec5139229':64,'b27f55749f0f72b9':64,'aa919611ef7267fa':64,'9d8df396c104bfb4':64,'f05ffa43edf3c11e':64,'9844b6e40f53b3ed':0}
WHOLE={'3b05b54aa21bfbdb':64,'08552c30dc556d99':64,'6353783b925048fb':0}
WIDER={'c2739fc275bdb495':64}
# The weights these were made for: where the table begins and its number.
TABLE=(bytes.fromhex('13b4ca3482310bad072c072095a800003534581ff7ac76a640279b2585a40000'),130976,'dbb35517894fd3ab')
def number(b):
    h=0xcbf29ce484222325
    for x in b: h=((h^x)*0x100000001b3)&0xffffffffffffffff
    return '%016x'%h
def programs(dll):
    """Every program of the library's by its number, of those asked for."""
    want={*STRAIGHT,*WHOLE,*WIDER}; at=dll.find(b'DXBC')
    while at>=0:
        size=int.from_bytes(dll[at+24:at+28],'little')
        if 1000<size<1<<20 and dll[at+20:at+24]==b'\1\0\0\0' and b'fsr4_model_v07_fp8' in dll[at:at+size]:
            b=dll[at:at+size]; h=number(b)
            if h in want: yield h,b; want.discard(h)
            if not want: return
        at=dll.find(b'DXBC',at+4)
def form(h,b,table):
    t=tools.text(b); size=0
    if h in STRAIGHT:
        size=STRAIGHT[h]; t,_=straight.run(t,table+bytes(131072-len(table))); t=tools.clean(t); t,said=whole.rewrite(t); t=tools.clean(t)
    elif h in WHOLE: size=WHOLE[h]; t,said=whole.rewrite(tools.named(t),True); t=tools.clean(t)
    else: size=WIDER[h]; said=None
    if size: t=wave.wave(t,size)
    return tools.program(t),said
if __name__=='__main__':
    src=sys.argv[1]; out=sys.argv[2] if len(sys.argv)>2 else os.path.join(src,'faster')
    if not whole.prove(): raise SystemExit('the rounding is not the same')
    dll=open(os.path.join(src,'amd_fidelityfx_upscaler_dx12.dll'),'rb').read(); at=dll.find(TABLE[0])
    if at<0 or number(dll[at:at+TABLE[1]])!=TABLE[2]: raise SystemExit("this library's weights are others than these forms were made for: nothing is written")
    os.makedirs(out,exist_ok=True); n=0
    for h,b in programs(dll):
        p,said=form(h,b,dll[at:at+TABLE[1]]); open(os.path.join(out,h+'.dxil'),'wb').write(p); n+=1; print(h,len(b),'->',len(p),said or '')
    print(n,'programs in',out)
    if n!=len(STRAIGHT)+len(WHOLE)+len(WIDER): raise SystemExit('some of the programs are not in this library')
