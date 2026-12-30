"""What sound costs (12/26): ms a second and a real frame, by thread and by function, of samples with a sound function anywhere on the stack or on a sound thread.
usage: sound_cost.py <pack> <real fps>"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); F,st,N=D['F'],D['st'],D['names']
snd=re.compile(r'silk|celt|opus|larp_fft|audio|xaudio|acp|xma|hrtf|mixer|::dsp|wasapi|sound',re.I)
S=[bool(snd.search(f)) for f in F]
def cl(f):
    q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f.replace('larp-134-v6.exe!','')
ts=[t for t,_ in D['sm']]; sec=(max(ts)-min(ts))/1e6
T=Co.Counter(); O=Co.Counter(); A=Co.Counter(); n=0
for k in D['sm']:
    s=st.get(k)
    if not s: continue
    h=[i for i in s if S[i]]; th=N.get(k[1],'?')
    if h or re.search('audio|dsp|sound|opus|xma',str(th),re.I):
        n+=1; T[th]+=1; O[cl(F[s[0]])]+=1; A[cl(F[h[-1]]) if h else '(by thread)']+=1
print('seconds in trace %.1f, samples a second %.0f'%(sec,len(ts)/sec))
print('sound: %.0f ms a second, %.1f ms a real frame'%(n/sec,n/sec/fps))
for t,C in(('threads',T),('functions (own time)',O),('outermost sound function',A)):
    print('--',t); [print('  %6.1f ms/s  %s'%(c/sec,str(a)[:120])) for a,c in C.most_common(16)]
