from pathlib import Path
import hashlib, re, subprocess, sys, zipfile
work, formula = map(Path, sys.argv[1:])
tag = "2.4.2"
def run(*args):
    subprocess.run(args, cwd=work, check=True)
tarname = f"hibi-ai-{tag}-macos"
for asset in [tarname+".tar.gz", f"Hibi-{tag}-macos.zip"]:
    run("curl", "-fsSL", "--retry", "3", "-o", asset, f"https://github.com/devsepnine/hibi_ai/releases/download/v{tag}/{asset}")
run("tar", "-xzf", tarname+".tar.gz")
base = work/tarname
launcher = base/"launcher"
launcher.mkdir()
with zipfile.ZipFile(work/f"Hibi-{tag}-macos.zip") as app:
    for name in ["Info.plist", "Resources/Hibi.icns"]:
        (launcher/Path(name).name).write_bytes(app.read("Hibi.app/Contents/"+name))
(base/"catalog-base.json").write_text("{}")
archive = work/"test-launcher.tar.gz"
run("tar", "-czf", archive, tarname)
text = Path("verification/preview-formula.rb").read_text().replace("2.5.1", tag)
text = re.sub(r'url "[^"]*-macos.tar.gz"\n    sha256 "[a-f0-9]+"', f'url "{archive.as_uri()}"\n    sha256 "{hashlib.sha256(archive.read_bytes()).hexdigest()}"', text)
formula.write_text(text)
