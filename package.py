from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import hashlib, os, re
here=Path(__file__).parent.resolve()
inst=here/'installer'
l=Path(os.environ.get('VP_LMB_SOURCE',here/'lmb/source'))
c=Path(os.environ.get('VP_CONTINUED_SOURCE',here/'continued/build'))
ui=Path(os.environ.get('VP_PANEL',here/'continued/ui'))
pinned={'vodka-continued.exe': 'FB68CBCA8ABBB07DAAE93C3D0EE620DB1991DC9E51179065BFEA031D0550B49F', 'VodkaMenu.exe': 'BEE421640FB107E246A238E5F4DE7CC0921F621DFE116C6D474DA322B89CDB5D', 'profile.ini': '3880450CE4A055838AD551A15EE4B6953C41BA32C26D1F750B2C5652D872F9CA', 'larp.exe': 'AFD2AA5676D70F705505124E5DBD7B6B13547B973A25F0B21ED75C5039000920', 'larp-znver5.exe': '821EBB3B2DDD1572653D9B3D56B931BF6CA4C7860CEC3AC13AD44AFFE3159134', 'vpimport.exe': '7401797056CE7A184C4080BDE0E7CFAF89EFA93A2AB1257C88CE6ABDD9B760CB'}
use_verified=(here/"verified").is_dir()
for name,digest in (pinned.items() if use_verified else []):
    path=here/'verified'/name
    if hashlib.sha256(path.read_bytes()).hexdigest().upper()!=digest:raise ValueError(name)
schemas = {
'lmb':{
'larp-launcher.exe':l/'launcher/target/release/larp-launcher.exe',
'bin/larp.exe':l/'target/release/larp.exe',
'bin/larp-znver5.exe':l/'target/x86_64-pc-windows-msvc/release/larp.exe',
'vpimport.exe':l/'launcher/target/release/examples/vpimport.exe'
},
'continued':{
'vodka-continued-launcher.exe':c/'launcher/src-tauri/target/release/larp-launcher.exe',
'vodka-continued.exe':c/'target/release/vodka.exe',
'VodkaMenu.exe':ui/'payload/VodkaMenu.exe',
'profile.ini':c/'profile.ini'
}}
notices="""Vodka Patch 1.1.2.1 · unofficial community build, modified launcher and overlay
https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/tag/v1.1.2.1
Launcher history update 1.1.2.1 uses the same game runtimes as 1.1.2.
GPL-3.0 source and build instructions in the source archive on the release page.
Vodka Continued 1.1.2 · https://git.gtahub.st/ClemEsBot1/vodka-continued
Larp More Better 0.8.1 · https://github.com/larp-more-better/larp-more-better
Localization adapted from suckbus/LarpMoreBetter-zh-CN v0.8.1-zh.2 (GPL v3)
https://github.com/suckbus/LarpMoreBetter-zh-CN
No game files, personal presets, drivers or NVIDIA models are included.
"""
licenses=[c/'LICENSE',ui/'fonts/manrope-LICENSE.txt',ui/'fonts/inter-LICENSE.txt',here/'LICENSE-Lucide',c/'launcher/src/fonts/archivo-LICENSE.txt',c/'launcher/src/fonts/OFL.txt']
for p in licenses:notices+='\n'+p.read_text(encoding='utf-8')
def validate(n,buf):
    name=os.environ.get('USERPROFILE','')
    for s in [name,name.replace('\\','/')]:
        if not s:continue
        for enc in ['utf-8','utf-16le']:
            assert s.encode(enc) not in buf, n+' contains local home directory'
    if n.endswith('.exe'):
        assert buf[:2]==b'MZ' and len(buf)>350_000,n
        if n.startswith('vodka-continued-') or n=='vodka-continued.exe':
            assert os.environ.get('VODKA_BUILD_ID','8d539d402e1c-20261227102500').encode() in buf,n
for key,files in schemas.items():
    is_lmb=key=='lmb'
    hashes=[]
    with ZipFile(inst/(key+'.zip'),'w',ZIP_DEFLATED,compresslevel=6) as z:
        for name,path in files.items():
            if use_verified and Path(name).name in pinned:
                path=here/'verified'/Path(name).name
            raw=path.read_bytes()
            validate(name,raw)
            hashes.append(hashlib.sha256(raw).hexdigest().upper())
            z.writestr(name,raw)
            print(name,len(raw),hashes[-1])
        z.writestr('vp-licenses.txt' if is_lmb else 'vp-continued-licenses.txt',notices)
        if not is_lmb:hashes.append(hashlib.sha256(notices.encode()).hexdigest().upper())
    assert len(set(hashes))==len(hashes)
    klass,prop=('BuildHashes','Lmb') if is_lmb else ('CHashes','Files')
    (inst/(klass+'.cs')).write_text('internal static class '+klass+' {internal static readonly string[] '+prop+'={"'+'","'.join(hashes)+'"};}\n',encoding='utf-8')
    with ZipFile(inst/(key+'.zip')) as z:
        assert len(z.namelist())==5 and z.testzip() is None
        assert not any(n.lower().endswith(('.dll','.ini.bak','.vpc','.old','launcher-config.json','settings.ini','lmb.toml')) for n in z.namelist())
