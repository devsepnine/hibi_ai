from git_fixtures import GitFixture, PausedCheckout
from smoke_support import terminal


def ignored_links_allow_workspace_during_checkout(binary, root):
    for kind in ["mirror", "directory", "hook-system", "hook-file"]:
        fixture = GitFixture(binary, root, f"ignored-{kind}")
        fixture.env.pop("CLAUDE_CONFIG_DIR", None)
        (fixture.remote / "agents/stable.md").write_text("stable\n")
        target = fixture.remote / "ignored"
        if kind == "directory":
            target.mkdir()
            (target / "hidden.md").write_text("ignored\n")
        elif kind == "hook-system":
            target.mkdir()
            (target / "hook.yaml").write_text("invalid hook must remain ignored\n")
        else:
            target.write_text("ignored\n")
        paths = {"mirror": "agents/ignored-ko.md", "directory": "agents/ignored-dir",
                 "hook-system": "hooks/__MACOSX", "hook-file": "hooks/ignored-file"}
        link = fixture.bundle / paths[kind]
        link.parent.mkdir(parents=True, exist_ok=True)
        link.symlink_to(fixture.cache / "ignored")
        fixture.commit("ignored linked target")
        open_workspace(fixture)
        paused = PausedCheckout(fixture)
        try:
            paused.start()
            open_workspace(fixture)
        finally:
            paused.reject()
        open_workspace(fixture)
        paused.publish()
        open_workspace(fixture)
        print(f"PASS ignored inventory: {kind}", flush=True)


def open_workspace(fixture):
    output = terminal(fixture.binary, fixture.bundle, fixture.env, quit_at_picker=True, steps=(
        (b"Select target", b"\r"), (b"Selected Claude Code", b"q"),
    ))
    assert b"Workspace loading" not in output
