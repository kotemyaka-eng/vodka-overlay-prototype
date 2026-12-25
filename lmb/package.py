from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,sys
D=Path('installer')
S=Path('source')
bins={
'larp-launcher.exe':S/'launcher/target/release/larp-launcher.exe',
'bin/larp.exe':S/'target/release/larp.exe',
'bin/larp-znver5.exe':S/'target/x86_64-pc-windows-msvc/release/larp.exe',
'vpimport.exe':S/'launcher/target/release/examples/vpimport.exe'
}
licenses='''Vodka Patch 0.9.2.3 / LMB 0.8.1 · unofficial community build
LMB, source tag v0.8.1, GPL v3: https://github.com/larp-more-better/larp-more-better
Localization adapted from suckbus/LarpMoreBetter-zh-CN v0.8.1-zh.2 (GPL v3)
https://github.com/suckbus/LarpMoreBetter-zh-CN
Vodka Patch: https://github.com/kotemyaka-eng/vodka-overlay-prototype
This package contains no game data. Local personal presets are read at installation.
Third party runtime notices are located under bin/legal.
'''
for f in [S/'LICENSE',Path('../ui/fonts/manrope-LICENSE.txt'),Path('../ui/fonts/inter-LICENSE.txt'),Path('../LICENSE-Lucide')]:
 licenses+='\n'+f.read_text(encoding="utf-8")
hashes=[]
for k,f in bins.items():
 b=f.read_bytes()
 assert b.startswith(b'MZ') and len(b)>350000,k
 assert b'larp-more-better-zh-0.8.1.patch' not in b
 hashes.append(hashlib.sha256(b).hexdigest().upper())
 print(k,len(b),hashes[-1][:12])
assert len(set(hashes))==4
(D/'BuildHashes.cs').write_text('internal static class BuildHashes {internal static readonly string[] Lmb={'+','.join('"'+x+'"' for x in hashes)+'};}\n',encoding='utf-8')
with ZipFile(D/'lmb.zip','w',ZIP_DEFLATED,compresslevel=5) as z:
 for k,f in bins.items():z.write(f,k)
 z.writestr('vp-licenses.txt',licenses)
with ZipFile(D/'vodka.zip') as z:
 assert z.testzip()==None
 print('VODKA files',len(z.namelist()))
for file in [D/'lmb.zip',D/'vodka.zip']:
 with ZipFile(file) as z:
  assert z.testzip() is None
  assert not any(n.lower().endswith(('.vpc','.old','.bak')) for n in z.namelist())
