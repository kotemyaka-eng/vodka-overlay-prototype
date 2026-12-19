from pathlib import Path
import shutil, hashlib, zipfile, subprocess, tempfile

root=Path(__file__).parent.resolve()
scratch_dir=tempfile.TemporaryDirectory(dir=root)
payload=Path(scratch_dir.name)
src=root.parent/'build'
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest().upper()
def write_list(name, entries):
    (payload/name).write_text(''.join(f'{h} {p}\n' for p,h in sorted(entries.items())),encoding='utf-8')
launcher=src/'launcher/src-tauri/target/release/larp-launcher.exe'
assert launcher.is_file() and launcher.stat().st_size>1000000, 'Missing custom launcher build'
shutil.copyfile(launcher,payload/'VodkaLauncher.exe')
with tempfile.TemporaryDirectory(dir=root) as scratch:
    schema=Path(scratch)/'schema.exe'
    subprocess.run(['rustc','--edition=2024',str(root/'ProfileSchema.rs'),'-o',str(schema)],check=True)
    definitions=subprocess.check_output([str(schema)])
    assert b'left_stick_curve\t' in definitions and len(definitions.splitlines())>100
    (payload/'profile-options.tsv').write_bytes(definitions)
shutil.copyfile(root.parent/'ui/payload/VodkaMenu.exe',payload/'VodkaMenu.exe')
patched=[
    Path('apps/larp/src/main.rs'),
    Path('crates/larp-game/src/prompts.rs'),
    Path('crates/larp-game/src/prompts/hook.rs'),
    Path('crates/larp-gpu/src/host.rs'),
    Path('crates/larp-gpu/src/lib.rs'),
    Path('crates/larp-gpu/src/overlay.rs'),
    Path('crates/larp-gpu/src/overlay/advisor.rs'),
    Path('crates/larp-gpu/src/overlay/copy.rs'),
    Path('crates/larp-gpu/src/overlay/perf.rs'),
    Path('crates/larp-gpu/src/overlay/places.rs'),
    Path('crates/larp-gpu/src/pipeline/make.rs'),
    Path('crates/larp-hle/src/modules/gameinput.rs'),
    Path('crates/larp-hle/src/modules/gameinput/mnk.rs'),
    Path('crates/larp-hle/src/native_actions.rs'),
    Path('crates/larp-hle/src/settings.rs'),
    Path('crates/larp-hle/src/settings/menu.rs'),
    Path('crates/larp-hle/src/settings/menu/change.rs'),
    Path('crates/larp-hle/src/settings/menu/controls.rs'),
    Path('crates/larp-hle/src/settings/menu/framegen.rs'),
    Path('crates/larp-hle/src/settings/menu/input.rs'),
]
for rel in patched:
    for folder,source in (('base',root.parent/'baseline'),('modern',src)):
        dst=payload/folder/rel
        dst.parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(source/rel,dst)
extra=[
    Path('crates/larp-gpu/src/desktop.rs'),
    Path('crates/larp-gpu/src/host/exclusive.rs'),
    Path('crates/larp-gpu/src/overlay/pc.rs'),
    Path('crates/larp-hle/src/settings/experiments.rs'),
    Path('crates/larp-hle/src/settings/menu/modern.rs'),
    Path('crates/larp-hle/src/settings/menu/presets.rs'),
    Path('crates/larp-hle/src/settings/menu/ru.rs'),
]
for sub in extra:
    (payload/'modern'/sub).parent.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(src/sub,payload/'modern'/sub)
shutil.copyfile(src/'target/release/vodka.exe',payload/'vodka.exe')
shutil.copyfile(src/'profile.ini',payload/'profile.ini')
shutil.copyfile(src/'LICENSE',payload/'LICENSE')
shutil.copyfile(root.parent/'LICENSE-Lucide',payload/'LICENSE-Lucide')
for notice in (root.parent/'licenses').glob('*.txt'):
    shutil.copyfile(notice,payload/notice.name)
entries={}
for folder in ('apps','crates','shaders','third-party','.cargo'):
    for file in (src/folder).rglob('*'):
        if not file.is_file():continue
        rel=file.relative_to(src)
        if rel in extra:continue
        baseline=root.parent/'baseline'/rel
        entries[rel.as_posix()]=digest(baseline if baseline.is_file() else file)
for name in ['Cargo.lock','Cargo.toml','rust-toolchain.toml']:
    entries[name]=digest(src/name)
def source_digest(file):
    data=file.read_bytes()
    if b'\0' not in data:
        data=data.replace(b'\r\n',b'\n')
    return hashlib.sha256(data).hexdigest().upper()
write_list('sources.sha256',{rel:source_digest(root.parent/'baseline'/rel) for rel in entries})
write_list('manifest.sha256',{f.relative_to(payload).as_posix():digest(f) for f in payload.rglob('*') if f.is_file() and f.name!='manifest.sha256'})
with zipfile.ZipFile(root/'payload.zip','w',zipfile.ZIP_DEFLATED,compresslevel=5) as z:
    for f in sorted(payload.rglob('*')):
        if f.is_file():z.write(f,f.relative_to(payload).as_posix())
print('Payload',len(entries),'source files checked,',len(zipfile.ZipFile(root/'payload.zip').namelist()),'archive entries')
scratch_dir.cleanup()
