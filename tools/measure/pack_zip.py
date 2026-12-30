"""12/27: a pack folder as <folder>.zip with its sha256, then read back and compared with the folder. pack_zip.py <folder>"""
import sys,os,zipfile,hashlib,time
d=sys.argv[1].rstrip('/\\').replace('\\','/'); top=os.path.basename(d); z=d+'.zip'; t=time.time(); n=0
files=sorted(os.path.join(r,f).replace('\\','/') for r,_,fs in os.walk(d) for f in fs)
with zipfile.ZipFile(z+'.partial','w',zipfile.ZIP_DEFLATED,compresslevel=6) as o:
    for r,ds,fs in os.walk(d):
        if not ds and not fs: o.writestr(top+r.replace('\\','/')[len(d):]+'/','')
    for f in files: o.write(f,top+f[len(d):],zipfile.ZIP_STORED if f.endswith('.zip') else None)
with zipfile.ZipFile(z+'.partial') as i:
    for f in files: assert i.read(top+f[len(d):])==open(f,'rb').read(),f; n+=1
os.replace(z+'.partial',z); h=hashlib.sha256()
with open(z,'rb') as f:
    while b:=f.read(1<<22): h.update(b)
open(z+'.sha256','w',newline='\n').write(h.hexdigest()+'  '+top+'.zip\n'); print('%d files read back the same | %.0f MB | %s | %.0f s'%(n,os.path.getsize(z)/1e6,h.hexdigest(),time.time()-t))
