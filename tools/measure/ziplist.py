import zipfile
z = zipfile.ZipFile(r'@HOME@/Downloads\victory-rdna2.zip')
names = z.namelist()
print('entries:', len(names))
for n in names[:40]:
    print(n)
print('...')
# sizes of biggest
big = sorted([(i.file_size, i.filename) for i in z.infolist()], reverse=True)[:10]
for s, n in big:
    print(s, n)
