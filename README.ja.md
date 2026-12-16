<p><img src="tools/installer/assets/hibi.png" alt="Hibi のアイコン" width="88"></p>

# hibi-ai

Hibi は、Claude Code と Codex CLI の設定を管理するターミナルアプリです。同梱の設定集、Git リポジトリ、ローカルフォルダーから、必要なスキルやコンポーネントを選んでインストールできます。

[English](README.md) · [한국어](README.ko.md) · **日本語**

[ダウンロード](https://github.com/devsepnine/hibi_ai/releases/latest) · [リリースノート](https://github.com/devsepnine/hibi_ai/releases) · [Issue を作成](https://github.com/devsepnine/hibi_ai/issues)

## 主な機能

- コンポーネント一覧で `t` を押すと、ライトテーマとダークテーマが切り替わります。
- SSH ではキーボードでターミナル画面を操作できます。
- コンポーネントを検索し、状態で絞り込めます。インストール済みのファイルをソースと比較し、削除前に対象を確認できます。
- 両方のツールのスキル、設定、MCP サーバーを管理できます。Claude Code では、エージェント、スラッシュコマンド、プラグイン、フック、出力スタイルも管理できます。
- Git リポジトリやローカルフォルダーをソースとして追加できます。

## インストール

[GitHub Releases](https://github.com/devsepnine/hibi_ai/releases/latest) から、お使いの OS に合ったパッケージをダウンロードしてください。

| プラットフォーム | パッケージのインストール | その他の方法 |
|---|---|---|
| macOS、Apple Silicon または Intel | DMG を開いて `Hibi.app` を `Applications` にドラッグし、Spotlight で `Hibi` を検索して Return を押すと、ターミナルで起動します。 | Homebrew または `.tar.gz` |
| Linux、x86_64 | Debian や Ubuntu では `.deb`、Fedora や RHEL では `.rpm`、Alpine では `.apk` をインストールし、アプリメニューから Hibi を起動します。 | インストールスクリプト、glibc ベースの環境向けの Homebrew、`.tar.gz` |
| Windows、x64 | MSI を実行し、スタートメニューで `Hibi` を検索して Enter を押すと、ターミナルで起動します。 | Scoop またはポータブル版の ZIP |

Linux の GNU ビルドには glibc 2.34 以降が必要です。Alpine では `.apk` または `linux-musl` アーカイブを使ってください。ダウンロードしたファイルは、同じリリースの `checksums.txt` と照合してください。Alpine パッケージは署名なしで配布しています。チェックサムを確認したら、root 権限で `apk add --allow-untrusted ./hibi-ai_*.apk` を実行してください。

**Homebrew**

```bash
brew install devsepnine/brew/hibi
```

**Linux インストールスクリプト**

```bash
curl -fsSL https://raw.githubusercontent.com/devsepnine/hibi_ai/main/install.sh | sh
```

スクリプトはリリースのチェックサムを検証し、既定では `~/.local` にインストールします。必要に応じて `~/.local/bin` を `PATH` に追加してください。`HIBI_PREFIX` でインストール先を変更し、`HIBI_VERSION` でリリースのバージョンを固定できます。

旧 GUI から更新すると、初回起動時に Hibi が登録したアプリメニュー項目がターミナル用に切り替わります。ウィンドウが開かない場合は、アプリメニューからもう一度 Hibi を開いてください。それでも開かない場合は、元のインストール先を指定して上のスクリプトを再実行してください。

**Scoop**

```powershell
scoop bucket add hibi-ai https://github.com/devsepnine/scoop-bucket
scoop install hibi-ai
```

ポータブル版を使うには、アーカイブ全体を展開し、そのフォルダーから `./hibi` または `hibi.exe` を実行してください。

## 使い方

1. Hibi を開くか、ターミナルで `hibi` を実行します。SSH でも同じコマンドを使えます。
2. **Claude Code** または **Codex CLI** を選び、Space で項目を選択します。
3. `i` でインストールします。削除する場合は `r` を押して対象を確認します。

ターミナルのコンポーネント一覧で `?` を押すと、キーボードショートカットが表示されます。`hibi --help` と `hibi --version` はTUIを開かずにヘルプとバージョンを表示します。

## 公式コンテンツの更新

Hibi 2.5.0 以降は起動時に署名済みカタログを確認し、選択した CLI にインストール済みの項目に更新があれば表示します。`hibi --sync` で同梱ソースのみを更新し、適用する項目を選択してください。ひとつのスキルで複数のファイルが変わっても更新は一件です。

ローカルで編集したファイルは差分を確認してから選択してください。配布を終了したスキルファイルは外部項目フィルターで確認して削除できます。MCP の定義が変わった場合は既存登録を確認し、削除してから新しい定義で登録してください。手動で確認するにはソース設定の `auto_update` を `false` にします。オフライン時は検証済みのキャッシュまたは同梱コンテンツを使用します。

`main` にマージされた `src/` の変更は検証後に `catalog` ブランチで公開します。新機能が必要な場合は `tools/content-min-version` に対応するアプリのバージョンを指定します。その安定版が公開されるまでコンテンツの配布は保留されます。アプリ本体は `vX.Y.Z` タグでリリースします。

## 設定ソース

ソースの更新通知が表示されたら、`U` で詳細を確認します。`Esc` で戻り、`R` を押してソースを選び、`Enter` を押します。

**Manage Sources** から HTTPS の Git リポジトリやローカルフォルダーを追加できます。ソースには `skills/` のようなフォルダーや、`mcps/mcps.yaml` のような一覧ファイルを置けます。`~/.hibi/sources.yaml` を直接編集することもできます。

```yaml
sources:
  - type: git
    url: https://github.com/your-org/shared-configs.git
    branch: main
  - type: local
    path: ~/dotfiles/claude-configs
auto_update: true
```

同梱ソースの優先度が最も低くなります。同じコンポーネントが複数のソースにある場合は、一覧の最後にあるソースを使います。**Manage Sources** でソースを選び、`f` を押します。ローカルフォルダーはそのまま読み直します。Git ソースは毎回新しくクローンします。成功するとキャッシュ内の編集内容とリポジトリ固有の設定は失われます。失敗した場合は以前のコピーを保持します。

Claude Code 向けのソースには、独自のフック、ルール、コンテキストも追加できます。同梱の設定集では、作業手順をスキルで案内します。廃止された同梱フックの扱いは、[設定ガイド](docs/features/config-behaviors.md)を参照してください。

Hibi は、インストールしたコンポーネントとその出所を `~/.hibi/install.json` に記録します。新しいバンドルから外れたファイルは、記録したハッシュと内容が一致する場合に整理できます。編集済みのファイルは保持します。

## Hibi の更新

インストールに使ったパッケージマネージャーで更新するか、[GitHub Releases](https://github.com/devsepnine/hibi_ai/releases) から新しいバージョンを入手してインストールしてください。

## ビルドとコントリビュート

安定版の Rust ツールチェーンと Python 3 が必要です。リポジトリのルートで、次のコマンドを実行してください。

```bash
cargo run --locked --manifest-path tools/installer/Cargo.toml
python3 tools/lint-prose.py
python3 tools/lint-arch.py
cargo fmt --manifest-path tools/installer/Cargo.toml --check
cargo test --locked --manifest-path tools/installer/Cargo.toml
```

インストーラーの動作は [機能マップ](docs/FEATURES.md)、コードの構成は [アーキテクチャガイド](docs/ARCHITECTURE.md)、パッケージ作成は [リリース手順](docs/RUNBOOK.md) に記載しています。

不具合や機能要望は [GitHub Issues](https://github.com/devsepnine/hibi_ai/issues) に登録してください。不具合を報告する場合は、OS、Hibi のバージョン、再現手順を添えてください。コードやドキュメントの変更は、[プルリクエスト](https://github.com/devsepnine/hibi_ai/pulls) で受け付けています。

## ライセンス

Hibi は [MIT ライセンス](LICENSE) で配布しています。
