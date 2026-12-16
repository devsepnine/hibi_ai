"""Run the production catalog generator and client verifier using an isolated signing key."""

import importlib.util
import os
from pathlib import Path
import subprocess
import tempfile


REPO = Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location("content_catalog", REPO / "tools/content_catalog.py")
generator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(generator)


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def main():
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        repo = work / "repo"
        run("git", "init", "-q", repo)
        generator.ROOT = repo
        (repo / "tools").mkdir()
        (repo / "tools/content-min-version").write_text("2.4.2")
        skill = repo / "src/skills/demo"
        skill.mkdir(parents=True)
        (skill / "SKILL.md").write_text("entry")
        (skill / "old.md").write_text("retired")
        (repo / "src/AGENTS.md").write_text("unchanged")
        hook = repo / "src/hooks/legacy"
        hook.mkdir(parents=True)
        (hook / "hook.yaml").write_text("deprecated: true\n")
        def commit():
            run("git", "add", ".", cwd=repo)
            run("git", "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "fixture", cwd=repo)
        commit()
        bundled = work / "bundle"
        base = generator.build(bundled, base_only=True, bundle=bundled)
        assert not (bundled / "hooks").exists()
        assert not any(key.startswith("hooks/") for key in base["items"])
        (skill / "old.md").unlink()
        (skill / "guide.md").write_text("new guide")
        (skill / "guide-ko.md").write_text("번역")
        commit()
        run("minisign", "-G", "-W", "-s", work / "private.key", "-p", work / "public.key",
            stdout=subprocess.DEVNULL)
        for name in ("snapshot", "incompatible", "restored"):
            folder = work / name
            if name == "incompatible":
                (repo / "tools/content-min-version").write_text("999.0.0")
                commit()
            elif name == "restored":
                run("git", "restore", "--source", "HEAD~2", "--", "src", "tools", cwd=repo)
                commit()
            catalog = generator.build(folder)
            assert not any(key.startswith("hooks/") for key in catalog["items"])
            run("minisign", "-S", "-m", folder / "catalog.json", "-s", work / "private.key")
        run("cargo", "test", "--locked", "--manifest-path", REPO / "tools/installer/Cargo.toml",
            "source::catalog::tests::signed_content_lifecycle", "--", "--ignored", "--exact",
            env=os.environ | {"HIBI_CONTENT_FIXTURE": str(work)})


if __name__ == "__main__":
    main()
