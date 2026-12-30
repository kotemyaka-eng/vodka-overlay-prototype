from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import hashlib, os, re
here=Path(__file__).parent.resolve()
inst=here/'installer'
l=Path(os.environ.get('VP_LMB_SOURCE',here/'lmb/source'))
c=Path(os.environ.get('VP_CONTINUED_SOURCE',here/'continued/build'))
ui=Path(os.environ.get('VP_PANEL',here/'continued/ui'))
schemas = {
'lmb':{
'larp-launcher.exe':l/'launcher/target/release/larp-launcher.exe',
'tools/larp_runtime.dll':l/'target/release/larp_runtime.dll',
'tools/larp_runtime_znver5.dll':l/'target/x86_64-pc-windows-msvc/release/larp_runtime.dll',
'vpimport.exe':l/'launcher/target/release/examples/vpimport.exe'
},
'continued':{
'vodka-continued-launcher.exe':c/'launcher/src-tauri/target/release/larp-launcher.exe',
'vodka-continued.exe':c/'target/release/vodka.exe',
'VodkaMenu.exe':ui/'payload/VodkaMenu.exe',
'native/hustler_game.dll':Path(os.environ.get('VP_NATIVE_GAME',c/'native/target/x86_64-pc-windows-msvc/release/hustler_game.dll')),
'profile.ini':c/'profile.ini'
}}
notices="""Vodka Patch 1.1.5 · unofficial community build, modified launcher and overlay
https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases
Continued integrates shared settings for its hosted Native mode. Native and Legacy use VodkaMenu for F9/F10. Native falls back to its built-in panels if the helper is unavailable. See native/NOTICE.md and native/THIRD-PARTY-LICENSES.txt. LMB remains at 0.9.1.
GPL-3.0 source and build instructions in the source archive on the release page.
Vodka Continued 1.1.5 · https://git.gtahub.st/ClemEsBot1/vodka-continued
Larp More Better 0.9.1 · https://github.com/larp-more-better/larp-more-better
Localization adapted from suckbus/LarpMoreBetter-zh-CN v0.8.1-zh.2 (GPL v3)
https://github.com/suckbus/LarpMoreBetter-zh-CN
No game files, personal presets, drivers or NVIDIA models are included.
"""
licenses=[c/'LICENSE',c/'native/LICENSE',ui/'fonts/manrope-LICENSE.txt',ui/'fonts/inter-LICENSE.txt',here/'LICENSE-Lucide',c/'launcher/src/fonts/archivo-LICENSE.txt',c/'launcher/src/fonts/OFL.txt']
for p in licenses:notices+='\n'+p.read_text(encoding='utf-8')
def validate(n,buf):
    name=os.environ.get('USERPROFILE','')
    for s in [name,name.replace('\\','/')]:
        if not s:continue
        for enc in ['utf-8','utf-16le']:
            assert s.encode(enc) not in buf, n+' contains local home directory'
    if n.endswith(('.dll','.exe')):
        assert buf[:2]==b'MZ' and len(buf)>350_000,n
        if n.startswith('vodka-continued-') or n=='vodka-continued.exe':
            assert os.environ.get('VODKA_BUILD_ID','c978c8851fe6-20261230161736').encode() in buf,n
for key,files in schemas.items():
    is_lmb=key=='lmb'
    if is_lmb and os.environ.get('VP_REUSE_LMB')=='1':
        old=inst/'lmb.zip'
        assert hashlib.sha256(old.read_bytes()).hexdigest().upper()=='BA4912E9F63B917CCD5E6ED3115943AB8A1D8217AB3021455AC63D67DF92A46A'
        with ZipFile(old) as z:
            assert z.testzip() is None and set(z.namelist())==set(files)|{'vp-licenses.txt'}
            hashes=[hashlib.sha256(z.read(name)).hexdigest().upper() for name in files]
            assert hashes==re.findall('[A-F0-9]{64}',(inst/'BuildHashes.cs').read_text('utf8'))
        print('Verified unchanged LMB 0.9.1 package')
        continue
    hashes=[]
    with ZipFile(inst/(key+'.zip'),'w',ZIP_DEFLATED,compresslevel=6) as z:
        for name,path in files.items():
            if name in ['tools/larp_runtime.dll','tools/larp_runtime_znver5.dll'] and os.environ.get('VP_LMB_RUNTIME'):
                path=Path(os.environ['VP_LMB_RUNTIME'])/name
            if is_lmb and name.endswith('.exe') and os.environ.get('VP_LMB_LAUNCHER'):
                path=Path(os.environ['VP_LMB_LAUNCHER'])/('examples' if name=='vpimport.exe' else '')/name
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
        assert set(z.namelist())==set(files)|{'vp-licenses.txt' if is_lmb else 'vp-continued-licenses.txt'}
        assert len(z.namelist())==(5 if is_lmb else 6) and z.testzip() is None
        assert not any(n.lower().endswith(('.ini.bak','.vpc','.old','launcher-config.json','settings.ini','lmb.toml')) for n in z.namelist())
