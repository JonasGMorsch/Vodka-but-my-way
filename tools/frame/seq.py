"""The lists of a written-down frame in the order they RAN, with their first and last commands (c: on the compute queue). usage: seq.py <f-n-list.txt> <from> <to>"""
import sys,swap,collections as C
f=sys.argv[1]; ran=open(f,encoding='utf8',errors='replace').readline().split()[1:]; L=swap.load(f); a,b=int(sys.argv[2]),int(sys.argv[3])
for i in range(a,min(b,len(L))):
    l=L[i]; print(i,ran[i],len(l),[c[0][:44] for c in l[:3]],'...',[c[0][:36] for c in l[-2:]])
