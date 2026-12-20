"""UI-only revision. patch-build.ps1 authenticates the complete base EXE first."""
from pathlib import Path
import hashlib
from zipfile import ZipFile, ZIP_DEFLATED

def sha(buf):
    return hashlib.sha256(buf).hexdigest().upper()

with ZipFile("payload.zip") as old:
    data = {n: old.read(n) for n in old.namelist()}
    assert len(data) == len(old.namelist())
manifest = data.pop("manifest.sha256").decode().splitlines()
original = {line[65:]: line[:64] for line in manifest}
assert original == {n: sha(v) for n, v in data.items()}
data["VodkaMenu.exe"] = Path("../ui/payload/VodkaMenu.exe").read_bytes()
data["manifest.sha256"] = "".join(f"{sha(v)} {n}\n" for n, v in sorted(data.items())).encode()
with ZipFile("payload.zip", "w", ZIP_DEFLATED, compresslevel=5) as new:
    for name, buf in data.items():
        new.writestr(name, buf)
with ZipFile("payload.zip") as new:
    assert new.testzip() is None
    changed = [n for n in original if sha(new.read(n)) != original[n]]
    assert changed == ["VodkaMenu.exe"], changed
    print(len(original), "entries verified, changed", changed)
