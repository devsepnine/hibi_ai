"""Build the official content snapshot from the same Git tree on every release runner."""

import argparse
import gzip
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import tarfile


ROOT = Path(__file__).resolve().parents[1]
DIRECTORIES = {"agents", "commands", "contexts", "rules", "skills",
               "mcps", "plugins", "output-styles", "statusline"}
ROOT_FILES = {"AGENTS.md", "CLAUDE.md", "settings.json"}


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def item_for(path):
    parts = PurePosixPath(path).parts
    if len(parts) == 1 and path in ROOT_FILES:
        return "config/" + path
    if len(parts) < 2 or parts[0] not in DIRECTORIES:
        raise ValueError(f"Define a distribution rule for src/{path}")
    if parts[0] in {"mcps", "plugins"} and path != f"{parts[0]}/{parts[0]}.yaml":
        raise ValueError(f"Define a distribution rule for src/{path}")
    if parts[0] == "statusline" and parts[-1] not in {"statusline_macos", "statusline_linux", "statusline.exe"}:
        raise ValueError(f"Define a platform for src/{path}")
    if parts[0] == "skills":
        return "/".join(parts[:2])
    return path


def definitions(path, data):
    if path not in {"mcps/mcps.yaml", "plugins/plugins.yaml"}:
        return {}
    import yaml
    document = yaml.safe_load(data)
    if path.startswith("mcps/"):
        entries = [("mcps/" + row["name"], row) for row in document["servers"]]
    else:
        entries = []
        for market, catalog in document["marketplaces"].items():
            for plugin in catalog["plugins"]:
                row = {"name": plugin} if isinstance(plugin, str) else plugin
                entries.append((f"plugins/{row['name']}@{market}", [catalog["source"], row]))
    hashes = {key: digest(json.dumps(value, sort_keys=True).encode()) for key, value in entries}
    if len(hashes) != len(entries):
        raise ValueError(f"Duplicate definition in {path}")
    return hashes


def build(output, base_only=False, bundle=None):
    if git("rev-parse", "--is-shallow-repository").strip() == b"true":
        raise ValueError("Fetch complete history before generating a catalog")
    output.mkdir(parents=True, exist_ok=True)
    commit = git("rev-parse", "HEAD").decode().strip()
    generation = int(git("rev-list", "--first-parent", "--count", commit))
    minimum = (ROOT / "tools/content-min-version").read_text().strip()
    if not re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", minimum):
        raise ValueError("Expected a stable minimum installer version")
    entries = {}
    for entry in git("ls-tree", "-rz", commit, "src").split(b"\0"):
        if not entry:
            continue
        header, name = entry.split(b"\t", 1)
        mode, kind, oid = header.split()
        path = name.decode().removeprefix("src/")
        if path.endswith("-ko.md") or path.startswith("hooks/"):
            continue
        item = item_for(path)
        if kind != b"blob" or mode not in (b"100644", b"100755"):
            raise ValueError(f"Unsupported entry src/{path}")
        entries[path] = item, oid, int(mode[-3:], 8)
    items = {}
    registrations = {}
    groups = {}
    for path, (item, oid, mode) in sorted(entries.items()):
        groups.setdefault(item, []).append((path, oid, mode))
    if not base_only:
        (output / "items").mkdir(exist_ok=True)
    with subprocess.Popen(["git", "cat-file", "--batch"], cwd=ROOT,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as blobs:
        for item, members in groups.items():
            files = {}
            archive = io.BytesIO()
            with gzip.GzipFile(fileobj=archive, mode="wb", mtime=0) as compressed, \
                    tarfile.open(fileobj=compressed, mode="w|", format=tarfile.GNU_FORMAT) as tar:
                for path, oid, mode in members:
                    blobs.stdin.write(oid + b"\n")
                    blobs.stdin.flush()
                    actual, kind, size = blobs.stdout.readline().split()
                    data = blobs.stdout.read(int(size))
                    if actual != oid or kind != b"blob" or blobs.stdout.read(1) != b"\n":
                        raise ValueError(f"Cannot read blob for src/{path}")
                    if bundle is not None:
                        destination = bundle / path
                        destination.parent.mkdir(parents=True, exist_ok=True)
                        destination.write_bytes(data)
                        destination.chmod(mode)
                    registrations.update(definitions(path, data))
                    if path == "settings.json" and not isinstance(json.loads(data), dict):
                        raise ValueError("settings.json must contain an object")
                    member = tarfile.TarInfo("src/" + path)
                    member.mode, member.size = mode, len(data)
                    tar.addfile(member, io.BytesIO(data))
                    files[path] = {"sha256": digest(data), "mode": mode}
            targets = ["codex"] if item == "config/AGENTS.md" else ["claude"]
            if item.startswith(("skills/", "mcps/")):
                targets.append("codex")
            archive_hash = digest(archive.getvalue())
            items[item] = {"targets": targets, "sha256": digest(json.dumps(files, sort_keys=True).encode()),
                           "archive_sha256": archive_hash, "files": files}
            if not base_only:
                (output / "items" / (archive_hash + ".tar.gz")).write_bytes(archive.getvalue())
        blobs.stdin.close()
        if blobs.wait():
            raise ValueError("Git failed to read source files")
    tree = {item: [row["sha256"], row["targets"]] for item, row in items.items()}
    catalog = {"schema": 1, "generation": generation, "commit": commit, "minimum_installer": minimum,
               "content_sha256": digest(json.dumps([tree, registrations], sort_keys=True).encode()),
               "registrations": registrations, "items": items}
    name = "catalog-base.json" if base_only else "catalog.json"
    (output / name).write_text(json.dumps(catalog, sort_keys=True, indent=1) + "\n", encoding="utf-8")
    return catalog


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    parser.add_argument("--base-only", action="store_true")
    parser.add_argument("--bundle", type=Path, help="Also materialize the indexed Git files")
    args = parser.parse_args()
    build(args.output, args.base_only, args.bundle)
