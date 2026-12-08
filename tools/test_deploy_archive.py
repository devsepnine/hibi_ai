"""Inspect the archive passed to curl by both Vercel fallback scripts."""

import json
import os
import shutil
import subprocess
import tarfile
import tempfile
import unittest
from pathlib import Path


SCRIPTS = Path(__file__).resolve().parents[1] / "src/skills/deploy-to-vercel/scripts"


def uploaded_project(base, entrypoint, project):
    curl = base / "curl"
    curl.write_text("""#!/bin/sh
set -eu
for arg do
    case "$arg" in
        framework=*) echo "${arg#framework=}" > "$RECORDED_FRAMEWORK" ;;
        file=@*) cp "${arg#file=@}" "$CAPTURE" ;;
        -o) output=$2 ;;
    esac
    shift
done
if [ -n "${output:-}" ]; then
    echo '{"previewUrl":"https://example.invalid","claimUrl":"https://example.invalid/claim"}' > "$output"
else
    echo 200
fi
""")
    curl.chmod(0o755)
    archive = base / "captured.tgz"
    env = {**os.environ, "PATH": str(base) + os.pathsep + os.environ["PATH"],
                   "CAPTURE": str(archive), "RECORDED_FRAMEWORK": str(base / "framework")}
    env.pop("COPYFILE_DISABLE", None)
    subprocess.run(["bash", SCRIPTS / entrypoint, project], env=env, check=True, capture_output=True)
    with tarfile.open(archive) as bundle:
        files = {member.name.removeprefix("./"): bundle.extractfile(member).read()
                 for member in bundle if member.isfile()}
        directories = {member.name.removeprefix("./") for member in bundle if member.isdir()}
    return files, directories, (base / "framework").read_text().strip()


class DeployArchiveTest(unittest.TestCase):
    def test_checked_out_submodule_and_parent_ignore_rules(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            repo = base / "repo"
            vendor = base / "vendor"
            for directory in (repo, vendor):
                subprocess.run(["git", "init", "-q", directory], check=True)

            app = repo / "apps/site"
            app.mkdir(parents=True)
            (app / ".well-known").write_text("public")
            (repo / "outside.txt").write_text("sibling")
            (repo / ".vercelignore").write_text(
                "/apps/site/library/private/\n*.tmp\n!/apps/site/library/keep.tmp\n"
                "/apps/site/library/logs/**\n!/apps/site/library/logs/public\n"
            )
            for name in ("source.txt", "keep.tmp", "drop.tmp", ".env.local", "private/hidden",
                         "logs/public", "logs/hidden"):
                path = vendor / name
                path.parent.mkdir(exist_ok=True)
                path.write_text(name)
            subprocess.run(["git", "add", "--force", "."], cwd=vendor, check=True)
            subprocess.run(
                ["git", "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "-c", "commit.gpgsign=false", "commit", "-qm", "fixture"],
                cwd=vendor, check=True,
            )
            subprocess.run(
                ["git", "-c", "protocol.file.allow=always", "submodule", "add", "-q",
                 vendor, "apps/site/library"],
                cwd=repo, check=True,
            )

            (app / "empty").mkdir()
            for name in ("deploy.sh", "deploy-codex.sh"):
                with self.subTest(script=name):
                    files, directories, _ = uploaded_project(base, name, app)
                    self.assertEqual(files, {
                        ".well-known": b"public",
                        "library/source.txt": b"source.txt",
                        "library/keep.tmp": b"keep.tmp",
                        "library/logs/public": b"logs/public",
                    })
                    self.assertIn("empty", directories)
                    self.assertNotIn("library/private", directories)

    def test_vite_project_with_storybook(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            app = base / "app"
            app.mkdir()
            for entry in ("deploy.sh", "deploy-codex.sh"):
                for build, expected in (("vite build", "vite"),
                                        ("tsc -b && vite build --mode preview", "vite"),
                                        ("NODE_ENV=production vite build", "vite"),
                                        ("pnpm exec vite build", "vite"),
                                        ("npm run build:app", "vite"),
                                        ("npm run build:docs", "storybook"),
                                        ("pnpm storybook build", "storybook"),
                                        ("yarn storybook build", "storybook"),
                                        ("npm run docs -- build", "storybook"),
                                        ("pnpm run docs build", "storybook"),
                                        ("npm run docs -- dev", "null"),
                                        ('echo "notes && storybook build && done"', "null"),
                                        ("npm run build", "null"),
                                        ("env NODE_ENV=production storybook build", "storybook"),
                                        ('vite build && printf "%s " "&&" storybook build', "vite"),
                                        ("vite build || storybook build", "null"),
                                        ("./custom-build.sh", "null"),
                                        ("storybook build", "storybook")):
                    with self.subTest(entry=entry, build=build):
                        (app / "package.json").write_text(json.dumps({
                            "devDependencies": {"vite": "1", "@storybook/react-vite": "1"},
                            "scripts": {"build": build, "build:app": "vite build",
                                        "build:docs": "pnpm exec storybook build", "docs": "storybook"},
                        }))
                        _, _, framework = uploaded_project(base, entry, app)
                        self.assertEqual(framework, expected)

                for packages, build, expected in (
                    (["vite", "@storybook/react-vite"], "storybook build", "storybook"),
                    (["vite", "svelte", "@storybook/svelte-vite"], "storybook build", "storybook"),
                    (["vite", "next", "@storybook/nextjs-vite"], "storybook build", "storybook"),
                    (["next", "storybook"], "storybook build", "storybook"),
                    (["next", "storybook"], "next build", "nextjs"),
                    (["vite", "svelte", "@storybook/svelte-vite"], "vite build", "svelte"),
                ):
                    with self.subTest(entry=entry, packages=packages, build=build):
                        (app / "package.json").write_text(json.dumps({
                            "devDependencies": dict.fromkeys(packages, "1"),
                            "scripts": {"build": build},
                        }))
                        _, _, framework = uploaded_project(base, entry, app)
                        self.assertEqual(framework, expected)

                config = app / "vercel.json"
                for settings, expected in (({"framework": "vite"}, "vite"),
                                           ({"framework": None}, "null"),
                                           ({"buildCommand": "pnpm storybook build"}, "storybook")):
                    with self.subTest(entry=entry, settings=settings):
                        config.write_text(json.dumps(settings))
                        (app / "package.json").write_text(json.dumps({
                            "devDependencies": {"vite": "1", "@storybook/react-vite": "1"},
                            "scripts": {"build": "vite build || storybook build"},
                        }))
                        _, _, framework = uploaded_project(base, entry, app)
                        self.assertEqual(framework, expected)
                config.unlink()

                conditional = "next build || storybook build"
                next_project = ["next", "storybook", "@storybook/nextjs-vite"]
                cases = (
                    (next_project, {"build": conditional}, {}, "null"),
                    (next_project, {"build": "npm run site", "site": conditional}, {}, "null"),
                    *((next_project, {"build": f"npm run site {option}", "site": "next build"}, {}, "null")
                      for option in ("--workspace web", "--workspace=web", "-w web", "-wweb",
                                     "--workspaces", "--workspaces=1", "--prefix web", "-C web", "-C=web")),
                    (next_project, {"build": "npm_config_workspace=web npm run site", "site": "next build"}, {}, "null"),
                    (["vite"], {"build": 'npm_config_workspace="web" npm run site', "site": "vite build"}, {}, "null"),
                    (["vite"], {"build": 'npm run site -C="web"', "site": "vite build"}, {}, "null"),
                    (["vite"], {"build": "env NPM_CONFIG_WORKSPACES=true npm run site", "site": "vite build"}, {}, "null"),
                    (["vite"], {"build": "NODE_ENV=test env npm_config_workspaces=1 npm run site", "site": "vite build"}, {}, "null"),
                    (next_project, {"build": "npm_config_workspaces=false npm run site", "site": "next build"}, {}, "nextjs"),
                    (next_project, {"build": "npm -C web run site", "site": "next build"}, {}, "null"),
                    (next_project, {"build": "npm run site -- -C web", "site": "next build"}, {}, "nextjs"),
                    (["vite"], {"build": "npm run site -w web", "site": "vite build"}, {}, "null"),
                    (next_project, {"build": "npm run site -- --workspace web", "site": "next build"}, {}, "nextjs"),
                    (next_project, {"build": "next build"}, {"buildCommand": conditional}, "null"),
                    (["svelte", "@storybook/svelte-vite"], {"build": "./build.sh"}, {}, "null"),
                    (["@storybook/react-vite"], {"build": "./build.sh"}, {}, "null"),
                    (next_project + ["vite"], {"build": conditional}, {}, "null"),
                    (next_project + ["vite"], {"build": "next build"}, {}, "nextjs"),
                    (next_project, {"build": conditional}, {"framework": "storybook"}, "storybook"),
                    (next_project, {}, {}, "nextjs"),
                    (["storybook"], {}, {}, "storybook"),
                    (next_project, {"build": "next build"}, {"buildCommand": None}, "nextjs"),
                    (["next", "astro", "storybook"], {"build": "astro build"}, {}, "astro"),
                    (next_project, {"build": "./build.sh"}, {"buildCommand": "next build"}, "nextjs"),
                    (["vite", "next", "storybook"], {"build": "vite build"}, {}, "vite"),
                    (["@sveltejs/kit", "svelte", "storybook"], {"build": "vite build"}, {}, "sveltekit-1"),
                )
                for packages, scripts, settings, expected in cases:
                    with self.subTest(entry=entry, packages=packages, scripts=scripts, settings=settings):
                        (app / "package.json").write_text(json.dumps({
                            "devDependencies": dict.fromkeys(packages, "1"), "scripts": scripts,
                        }))
                        config.write_text(json.dumps(settings))
                        _, _, framework = uploaded_project(base, entry, app)
                        self.assertEqual(framework, expected)
                config.unlink()


    def test_wrapped_archive_with_appledouble_sidecars(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            site = base / "site"
            site.mkdir()
            manifest = b'{"dependencies":{"next":"1"}}'
            (site / "package.json").write_bytes(manifest)
            (site / "empty").mkdir()
            sidecar = bytes.fromhex("0005160700020000") + bytes(16) + bytes.fromhex(
                "0001 00000009 00000026 00000001 00"
            )
            (base / "._site").write_bytes(sidecar)
            (site / "._package.json").write_bytes(sidecar)
            (site / "._ordinary").write_bytes(b"content")
            archive = base / "input.tgz"
            with tarfile.open(archive, "w:gz") as bundle:
                bundle.add(site, arcname="site")
                bundle.add(base / "._site", arcname="._site")
            for entry in ("deploy.sh", "deploy-codex.sh"):
                with self.subTest(entry=entry):
                    files, directories, framework = uploaded_project(base, entry, archive)
                    self.assertEqual(framework, "nextjs")
                    self.assertEqual(files, {"package.json": manifest, "._ordinary": b"content"})
                    self.assertIn("empty", directories)

    def test_archive_explains_missing_python_filter_before_upload(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            for name in ("dirname", "mktemp", "rm"):
                (base / name).symlink_to(shutil.which(name))
            (base / "python3").write_text("#!/bin/sh\nexit 1\n")
            (base / "python3").chmod(0o755)
            archive = base / "input.tgz"
            with tarfile.open(archive, "w:gz"):
                pass
            for entry in ("deploy.sh", "deploy-codex.sh"):
                with self.subTest(entry=entry):
                    result = subprocess.run([shutil.which("bash"), SCRIPTS / entry, archive],
                                            env={**os.environ, "PATH": temp}, capture_output=True, text=True)
                    self.assertEqual(result.returncode, 1)
                    self.assertIn("tarfile.data_filter", result.stderr)
                    self.assertIn("pass the project directory", result.stderr)


if __name__ == "__main__":
    unittest.main()
