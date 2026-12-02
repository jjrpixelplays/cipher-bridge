# dotnet_eol_scan.py - find projects and images on .NET 9 or older
import pathlib, re, sys
OLD = re.compile(r"net(coreapp\d\.\d|5\.0|6\.0|7\.0|8\.0|9\.0)\b")
IMG = re.compile(r"mcr\.microsoft\.com/dotnet/[\w/-]+:(\d+)\.\d")
root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
for f in root.rglob("*.csproj"):
    for tfm in re.findall(r"<TargetFrameworks?>(.*?)</", f.read_text()):
        if OLD.search(tfm):
            print(f"[csproj] {f}: {tfm}")
for f in root.rglob("Dockerfile*"):
    for major in IMG.findall(f.read_text()):
        if int(major) < 10:
            print(f"[docker] {f}: dotnet image {major}.x")
gj = root / "global.json"
if gj.exists() and re.search(r'"version":\s*"[89]\.', gj.read_text()):
    print(f"[sdk] {gj} pins an out-of-support SDK")
# .NET 10 (LTS) and 11 (STS) are both supported until November 2028.
