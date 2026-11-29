"""Regressions for the input and publication boundary of content-only releases."""

import io
import subprocess
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import content_catalog as catalog


class ContentCatalogTest(unittest.TestCase):
    def test_repository_snapshot_covers_the_shipped_git_tree(self):
        listing = catalog.git("ls-tree", "-rz", "HEAD", "src")
        expected = {}
        for entry in listing.split(b"\0"):
            if not entry:
                continue
            header, name = entry.split(b"\t", 1)
            if not name.endswith(b"-ko.md"):
                mode, _, _ = header.split()
                expected[name.decode().removeprefix("src/")] = int(mode[-3:], 8)
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            manifest = catalog.build(directory)
            actual = {}
            for item in manifest["items"].values():
                archive = directory / "items" / (item["archive_sha256"] + ".tar.gz")
                self.assertEqual(catalog.digest(archive.read_bytes()), item["archive_sha256"])
                with tarfile.open(archive) as tar:
                    for member in tar:
                        path = member.name.removeprefix("src/")
                        self.assertNotIn(path, actual)
                        actual[path] = member.mode
                        content = tar.extractfile(member).read()
                        self.assertEqual(catalog.digest(content), item["files"][path]["sha256"])
            self.assertEqual(actual, expected)

    def test_only_shipped_changes_update_item_hashes(self):
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            subprocess.run(["git", "init", "-q", repo], check=True)
            (repo / "tools").mkdir()
            (repo / "tools/content-min-version").write_text("2.4.2")
            folder = repo / "src/skills/demo"
            folder.mkdir(parents=True)
            guide = folder / "SKILL.md"
            guide.write_text("original")
            def save():
                subprocess.run(["git", "add", "."], cwd=repo, check=True)
                subprocess.run(["git", "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                                "-c", "commit.gpgsign=false", "commit", "-qm", "fixture"], cwd=repo, check=True)
            output = Path(tmp) / "snapshot"
            with patch.object(catalog, "ROOT", repo):
                save()
                first = catalog.build(output)
                (folder / "SKILL-ko.md").write_text("번역")
                save()
                mirror = catalog.build(output)
                self.assertEqual(first["items"], mirror["items"])
                bundle = Path(tmp) / "package"
                packaged = catalog.build(bundle, base_only=True, bundle=bundle)
                self.assertEqual(packaged, mirror)
                self.assertEqual((bundle / "skills/demo/SKILL.md").read_text(), "original")
                self.assertFalse((bundle / "skills/demo/SKILL-ko.md").exists())
                guide.rename(folder / "guide.md")
                save()
                renamed = catalog.build(output)
                self.assertNotEqual(first["content_sha256"], renamed["content_sha256"])
                item = renamed["items"]["skills/demo"]
                archive = (output / "items" / (item["archive_sha256"] + ".tar.gz")).read_bytes()
                self.assertEqual(catalog.digest(archive), item["archive_sha256"])
                with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
                    self.assertEqual(tar.getnames(), ["src/skills/demo/guide.md"])
                    self.assertEqual(tar.extractfile(tar.getmembers()[0]).read(), b"original")
                (repo / "src/unknown").write_text("new distribution rule required")
                save()
                with self.assertRaisesRegex(ValueError, "distribution rule"):
                    catalog.build(output)

    def test_registration_changes_are_scoped_to_one_entry(self):
        before = b"servers: [{name: a, command: old}, {name: b, command: same}]"
        after = before.replace(b"old", b"new")
        with self.subTest("mcp"):
            old, new = [catalog.definitions("mcps/mcps.yaml", data) for data in (before, after)]
            self.assertNotEqual(old["mcps/a"], new["mcps/a"])
            self.assertEqual(old["mcps/b"], new["mcps/b"])
