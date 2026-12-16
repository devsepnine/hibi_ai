<p><img src="tools/installer/assets/hibi.png" alt="Hibi icon" width="88"></p>

# hibi-ai

Hibi is a terminal app for managing Claude Code and Codex CLI configurations. Choose the skills and other components you need from the included collection, a Git repository, or a local folder.

**English** · [한국어](README.ko.md) · [日本語](README.ja.md)

[Download](https://github.com/devsepnine/hibi_ai/releases/latest) · [Release notes](https://github.com/devsepnine/hibi_ai/releases) · [Report an issue](https://github.com/devsepnine/hibi_ai/issues)

## Features

- Press `t` in the component list to switch between light and dark themes.
- Use the keyboard to work in a terminal over SSH.
- Search and filter components, compare installed files with their source, and review selected items before removing them.
- Manage skills, configuration, and MCP servers for both tools. Claude Code also supports agents, slash commands, plugins, hooks, and output styles.
- Add Git repositories and local folders as sources.

## Install

Download the package for your system from [GitHub Releases](https://github.com/devsepnine/hibi_ai/releases/latest).

| Platform | Package install | Other options |
|---|---|---|
| macOS, Apple Silicon or Intel | Open the DMG and drag `Hibi.app` to `Applications`. Search Spotlight for `Hibi` and press Return to open it in Terminal. | Homebrew or `.tar.gz` |
| Linux, x86_64 | Install the `.deb` on Debian or Ubuntu, `.rpm` on Fedora or RHEL, or `.apk` on Alpine. Launch Hibi from your app menu. | Install script, Homebrew on glibc based distros, or `.tar.gz` |
| Windows, x64 | Run the MSI and search for `Hibi` in Start. Press Enter to open the terminal installer. | Scoop or portable ZIP |

Linux GNU builds require glibc 2.34 or later. On Alpine, use the `.apk` or the `linux-musl` archive. Check downloaded files against `checksums.txt` from the same release. The Alpine package is unsigned. After verifying it, install it with `apk add --allow-untrusted ./hibi-ai_*.apk` as root.

**Homebrew**

```bash
brew install devsepnine/brew/hibi
```

**Linux install script**

```bash
curl -fsSL https://raw.githubusercontent.com/devsepnine/hibi_ai/main/install.sh | sh
```

The script verifies the release checksum and installs to `~/.local` by default. If needed, add `~/.local/bin` to your `PATH`. Set `HIBI_PREFIX` to change the install location or `HIBI_VERSION` to pin a release.

After an update from the old GUI, Hibi switches its app menu entry to terminal mode on first launch. If no window appears, open Hibi again from the app menu. If it still fails, rerun the script above with the original installation prefix.

**Scoop**

```powershell
scoop bucket add hibi-ai https://github.com/devsepnine/scoop-bucket
scoop install hibi-ai
```

For a portable install, extract the full archive and run `./hibi` or `hibi.exe` from the extracted folder.

## Quick start

1. Open Hibi or run `hibi` in a terminal, including over SSH.
2. Choose **Claude Code** or **Codex CLI**. Press Space to select components.
3. Press `i` to install or `r` to review the items to remove.

Press `?` in the terminal component list to see the keyboard shortcuts. Use `hibi --help` or `hibi --version` to inspect the command without opening the TUI.

## Official content updates

Starting with Hibi 2.5.0, the installer checks a signed catalog at startup. It lists updates for content installed for the selected CLI. Run `hibi --sync` to refresh only the bundled library. Then select the items to install. Changes to several files in one skill count as one update.

Review local edits in the diff before selecting those files. Use the External filter to review and remove skill files retired from the catalog. For an updated MCP definition, review the existing registration, remove it, then register the new definition. Set `auto_update` to `false` in source settings to check manually. Offline, Hibi uses the last verified snapshot or the embedded content.

Changes to `src/` merged into `main` are validated and published to the `catalog` branch. For content that needs a new installer feature, set `tools/content-min-version` to the required version. Publication waits for that stable release. The installer itself ships from a `vX.Y.Z` tag.

## Configuration sources

When Hibi reports source updates, press `U` for details. Press `Esc` to return, press `R`, then select a source and press `Enter`.

Open **Manage Sources** to add HTTPS Git repositories or local folders. A source can provide a directory such as `skills/` or a catalog such as `mcps/mcps.yaml`. You can also edit `~/.hibi/sources.yaml`:

```yaml
sources:
  - type: git
    url: https://github.com/your-org/shared-configs.git
    branch: main
  - type: local
    path: ~/dotfiles/claude-configs
auto_update: true
```

The bundled source has the lowest priority. If two sources contain the same component, the later entry wins. In **Manage Sources**, select a source and press `f`. Hibi reads local folders in place. For Git sources, it replaces the cache with a fresh shallow clone. A successful refresh discards edits and Git settings inside the cache. If cloning fails, Hibi keeps the previous copy.

Claude Code sources can also provide custom hooks, rules, and contexts. The included collection uses skills for its workflow guidance. See the [configuration guide](docs/features/config-behaviors.md) for how Hibi handles deprecated bundled hooks.

Hibi tracks installed components and their origins in `~/.hibi/install.json`. When a newer bundle drops a previously installed file, Hibi can clean up the old copy if its recorded content hash still matches. Files you edited are kept.

## Update Hibi

Use your package manager or install a newer package from [GitHub Releases](https://github.com/devsepnine/hibi_ai/releases).

## Build and contribute

Use the stable Rust toolchain and Python 3. Run the following commands from the repository root:

```bash
cargo run --locked --manifest-path tools/installer/Cargo.toml
python3 tools/lint-prose.py
python3 tools/lint-arch.py
cargo fmt --manifest-path tools/installer/Cargo.toml --check
cargo test --locked --manifest-path tools/installer/Cargo.toml
```

See the [feature map](docs/FEATURES.md) for the installer, the [architecture guide](docs/ARCHITECTURE.md) for code boundaries, and the [release runbook](docs/RUNBOOK.md) for packaging.

Open an [issue](https://github.com/devsepnine/hibi_ai/issues) for a bug or feature request. Include your OS, Hibi version, and steps to reproduce a bug. For code or documentation changes, submit a [pull request](https://github.com/devsepnine/hibi_ai/pulls).

## License

Hibi is available under the [MIT License](LICENSE).
