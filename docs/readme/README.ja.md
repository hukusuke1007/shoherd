<p align="center"><img src="../../apps/desktop/app-icon.svg" width="120" alt=""></p>

<h1 align="center">ShoHerd</h1>

<p align="center">そのエージェント、今なにをしてるの？</p>

<p align="center"><a href="https://shoherd.pages.dev/ja/"><b>shoherd.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoherd/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoherd?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoherd/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoherd/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#インストール"><img src="https://img.shields.io/badge/macOS-supported-blue" alt="macOS: supported"></a>
  <a href="#インストール"><img src="https://img.shields.io/badge/Linux-supported-blue" alt="Linux: supported"></a>
</p>

<p align="center">
  <a href="#対応しているツール"><img src="https://img.shields.io/badge/Claude_Code-supported-blueviolet" alt="Claude Code: supported"></a>
  <a href="#対応しているツール"><img src="https://img.shields.io/badge/Codex-supported-blueviolet" alt="Codex: supported"></a>
  <a href="#対応しているツール"><img src="https://img.shields.io/badge/Antigravity-supported-blueviolet" alt="Antigravity: supported"></a>
  <a href="#対応しているツール"><img src="https://img.shields.io/badge/Grok_Build-supported-blueviolet" alt="Grok Build: supported"></a>
  <a href="#対応しているツール"><img src="https://img.shields.io/badge/OpenCode-supported-blueviolet" alt="OpenCode: supported"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  日本語 |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## ShoHerd とは？

**エージェントを同時に何体も動かすと、誰が何をしているのか、すぐに追えなくなります。**

作業は進んでいるのか、止まっているのか。何を読み込み、どこと通信したのか。いつの間にか増えたこのフォルダは何なのか。

ShoHerd は、任せきりで見えなくなったエージェントの仕事を、見えるようにします。

- **作業:** どのセッションが、今なにをしているか。手を貸すべきものはどれか
- **コンテキスト:** 何を読み込み、何にトークンを使っているか
- **通信:** どこと、どれだけやりとりしたか
- **会話とメモリ:** 何を記録し、何を覚えているか
- **ファイル:** 何を作り、どれだけ容量を使っているか

Claude Code、Codex、Antigravity、Grok、OpenCode に対応しています。いつもの使い方を変える必要はなく、ShoHerd が会話の内容を外に送ることもありません。

<p align="center"><img src="../images/sessions.ja.webp" alt="ShoHerd のセッション一覧。状態、経過時間、衝突の警告が並ぶ"></p>

macOS と Linux のデスクトップアプリで、メニューバーに常駐します。`shoherd` コマンドと MCP サーバーを使えば、画面のない VPS でも、ターミナルやエージェントから同じことを調べられます。すべて手元の PC で動き、アカウントの登録も利用状況の送信もありません。

**[macOS 版をダウンロード](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)**（Apple シリコン）。Ubuntu 版は [x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb) と [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb) があります。VPS と、ほかの入れ方は[インストール](#インストール)をご覧ください。

## できること

### 手を貸すべきセッションがわかる

- セッションごとに、状態、作業の内容、経過時間、トークン数、CPU、GPU（macOS）、メモリの使用量を確かめられます。
- 許可や質問の答えを待っている、応答がない、中断した、プロセスが残っている、別のセッションと同じ作業ツリーを変更している、といったときに通知します。入力待ちの通知、完了の通知、効果音は、それぞれオンとオフを選べます。
- 作業名を押すと、動かしている元のツールが開きます。終わった CLI のセッションは、新しいターミナルで続きから開きます。
- 止まったセッションのプロセスを終了できます。

### エージェントに何が送られているかがわかる

![セッションのコンテキスト。ツールの定義、指示ファイル、メッセージなどの量が並ぶ](../images/context.ja.webp)

セッションの行を開くと、今のコンテキストを確かめられます。ツールの定義、システムプロンプト、指示ファイル、要約、メッセージに分け、それぞれのおおよそのトークン数を示します。全文をエディタで開くこともできます。

### どこと通信しているかがわかる

![セッションの通信。相手、内容、送受信の量、時間が並ぶ](../images/network.ja.webp)

「ネットワーク」には、モデル、MCP サーバー、Web サイト、コマンドの通信先が、送受信の量とかかった時間と一緒に並びます。一覧はログファイルに書き出せます。

### 容量を取り戻せる

![エージェントのストレージ使用量。作ったフォルダが大きい順に並ぶ](../images/storage.ja.webp)

エージェントが動いた後には、`node_modules`、ビルドの結果、作業ツリー、古い会話が残ります。ShoHerd はそれらを見つけて容量を示し、選んだものをゴミ箱に移します。ゴミ箱に移せない OpenCode の会話だけは、確認のうえで、1件ずつ完全に削除します。1つのセッションが作ったものだけを見るには、行を開いて「ストレージ」を選びます。

### ターミナル、VPS、エージェントからも調べられる

T3 Code、Claude Code、Codex を VPS で動かしているときも、`shoherd` コマンドで、同じセッション、コンテキスト、通信、会話履歴、メモリ、容量を確かめられます。画面は要らず、SSH 越しにも使えます。

エージェントは、MCP で調べられます。「設定」の「MCP」で登録すると、「私の答えを待っているセッションはどれ？」「昨日、このプロジェクトで Codex は何をした？」のように頼めます。

コマンドと MCP からは、何も削除できず、プロセスも終了できません。

### 画面を開かなくてもわかる

エージェントが作業している間、メニューバーの羊が歩きます。CPU、GPU、メモリを多く使うほど速く歩きます。アイコンと完了の効果音は、言葉で頼むと Claude Code、Codex、Antigravity が作ってくれます。

画面と `shoherd` コマンドは、日本語、英語、フランス語、イタリア語、韓国語、ポルトガル語、スペイン語、中国語（簡体字、繁体字）で使えます。

## 対応しているツール

| ツール | セッション、コンテキスト、ネットワーク | 会話履歴 | エージェントメモリ |
|---|---|---|---|
| Claude Code（CLI） | 対応 | 対応 | 対応 |
| Codex（CLI と ChatGPT アプリ） | 対応 | 対応 | 対応 |
| Antigravity（CLI の `agy` とアプリ） | 対応 | 対応 | 未対応 |
| Grok Build（CLI） | 対応（ツールの定義を除く） | 対応 | 対応 |
| OpenCode 2（CLI） | 対応（システムプロンプトとツールの定義を除く） | 対応 | 対応 |

T3 Code、cmux、Orca、Herdr から始めたセッションは、そのアプリのものとして並び、作業名を押すとそのアプリが開きます。Claude のデスクトップアプリから始めたセッションは出しません。クラウドで動いて、この PC に記録が残らないものがあるためです。

## インストール

### macOS

Apple シリコンの Mac で使えます。[ShoHerd.dmg](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg) をダウンロードして開き、ShoHerd を「アプリケーション」フォルダに移します。新しい版が出ると、アプリが知らせます。

### Linux

Ubuntu 24.04 以降で使えます。[x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb) か [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb) の `.deb` をダウンロードして入れます。`shoherd` コマンドも一緒に入ります。新しい版が出ると、アプリが知らせます。

```sh
sudo apt install ./ShoHerd-linux-x64.deb
```

画面のないサーバーでは、コマンドだけを使います。次の1行で、どのディストリビューション（x64、arm64）にも入ります。

### ターミナルから入れる

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoherd/main/install.sh | sh
```

macOS と、Ubuntu のデスクトップでは、アプリと `shoherd` コマンドを入れます。Ubuntu では `apt` を使うので、パスワードを求めます。サーバー、SSH でつないだ先、ほかの Linux では、コマンドだけを入れます。もう一度実行すると、最新の版になります。コマンドだけを入れるときは、行の終わりを `| sh -s -- --cli-only` にします。

### データの場所

各ツールのデータの場所は自動で見つけます。`CLAUDE_CONFIG_DIR` と `CODEX_HOME` で変えた場所と、動いている T3 Code と Orca のサーバーのデータも対象です。止まっているサーバーのデータを見るときは、`T3CODE_HOME` か `ORCA_USER_DATA_PATH` で場所を渡します。ほかの場所やアカウントは、設定で加えられます。

### ソースからビルドする

[Rust](https://rustup.rs) 1.92 以上、[Node.js](https://nodejs.org) 24 以上、[pnpm](https://pnpm.io) と、OS ごとの [Tauri の前提パッケージ](https://v2.tauri.app/start/prerequisites/)が必要です。

```sh
git clone https://github.com/hukusuke1007/shoherd.git
cd shoherd
pnpm install
pnpm build --bundles app                               # macOS
pnpm build --bundles deb                               # Ubuntu
cargo install --locked --path crates/shoherd-cli       # shoherd コマンドだけ
```

macOS では、できた `target/release/bundle/macos/ShoHerd.app` を「アプリケーション」フォルダに移します。Ubuntu では、`target/release/bundle/deb` の `.deb` を `apt` で入れます。

### コマンド

```sh
shoherd sessions      # セッションの一覧
shoherd watch         # 一覧を表示し続ける
shoherd context <ID>  # エージェントに送っている内容
shoherd network <ID>  # 通信している相手
shoherd files <ID>    # 作ったファイルとフォルダ
shoherd history       # 会話履歴（ID を付けると、その会話を読む）
shoherd memory        # エージェントが覚えていること
shoherd storage       # 使っている容量
shoherd open <ID>     # 元のツールでセッションを開く
shoherd exclude <ID>  # 監視から外す（戻すのは include）
shoherd status        # 各ツールのデータが見つかった場所
```

ID は、ほかと区別できるところまで短くできます。`--json` で JSON を出し、`--help` で各コマンドの使い方を出します。

スクリプトから使うときは、`shoherd context --session-id <ID> --json` で、1つのセッションのトークン量とツール名を、会話の中身なしで出せます。出力、エラー、制限は [CLI-CONTEXT.ja.md](../CLI-CONTEXT.ja.md) にまとめています。

### MCP

アプリの「設定」の「MCP」を開き、Claude Code、Codex、Antigravity、Grok Build、OpenCode の「登録」を押します。次に始めるセッションから使えます。T3 Code では、登録したエージェントから使えます。

1つのプロジェクトだけで使うときは、右上を「プロジェクト」に切り替えて登録します。Claude Code は初めて使うときに許可を求め、Codex は信頼したフォルダでだけ設定を読みます。行を開くと、ボタンで動くコマンドが見えます。コピーすることも、ターミナルで実行することもできます。

コマンドだけを入れたときは、自分で登録します。

```sh
claude mcp add --scope user shoherd -- ~/.local/bin/shoherd mcp
codex mcp add shoherd -- ~/.local/bin/shoherd mcp
```

手元のエージェントからサーバーの中を調べるときは、SSH で ShoHerd を起動させます。ポートは開きません。

```sh
claude mcp add --scope user shoherd-vps -- ssh my-vps .local/bin/shoherd mcp
```

エージェントは、ほかのプロジェクトや、ほかのツールの会話も読めます。読んだ内容は、そのエージェントの提供元に送られることがあります。題名や量だけを渡すには、「設定」の「MCP」で「会話の中身も渡す」をオフにします。

## プライバシー

ShoHerd は、各ツールのデータを読むだけです。変えるのは、利用者が頼んだときだけです。ゴミ箱への移動と、ツール自身の CLI を使った OpenCode の会話の削除、ログイン、ログアウト、MCP サーバーとしての登録がこれに当たります。API キーやトークンは、画面では伏せ字にします。

ShoHerd のサーバーはないので、会話の内容や設定が送られることはありません。外と通信するのは次のときだけです。

| いつ | どこへ | 送るもの |
|---|---|---|
| セッションの通信相手の名前を調べるとき | 使っている DNS サーバー | IP アドレスと、相手の候補の名前 |
| 新しい版を、起動したときと1時間ごとに調べるときと、更新を選んで受け取るとき | GitHub | ファイルの要求だけで、今の版も送らない。自動の確認は設定でオフにできる |
| アイコンや効果音を作るとき | 選んだツール（Claude Code、Codex、Antigravity） | 入力した説明文と、アイコンを直すときは今の案 |
| 設定でログイン、ログアウトするとき | ツール自身の CLI が、そのサービスに接続する | その CLI が送るもの |
| 設定の「MCP」で登録したエージェントが調べるとき | そのエージェント。提供元に送られることがある | 調べたセッション、会話、メモリ、通信の記録、容量。中身を渡さないことも設定で選べる |

ShoHerd の設定は、macOS では `~/Library/Application Support/app.product.shoherd`、Linux では `~/.config/shoherd` に置きます。

## 知っておいてほしいこと

- 各ツールは、データの保存のしかたを公開していません。ツールが更新されると、ShoHerd が対応するまで一部が動かなくなることがあります。
- OpenCode は、許可を求めたことを記録しません。コマンドやファイルの変更が数秒たっても始まらないときに、許可待ちと表示します。Web ページと MCP サーバーの許可待ちは分かりません。
- OpenCode はすべてのセッションを1つのプロセスで動かすため、セッションごとに終了させることはできません。
- 送受信の量は macOS だけで測り、測れるのは ShoHerd が動いている間だけです。
- Linux のアプリは、仮想マシンの Ubuntu 26.04（GNOME、arm64）で確かめました。Ubuntu 24.04（x64、arm64）では、入れて起動するところまで確かめています。GPU のある PC と、ほかのデスクトップでは試していません。GNOME 以外のデスクトップでは、メニューバーの羊が動かないことがあります。

## 開発に参加する

`pnpm install` と `pnpm dev` で、ソースからアプリを起動できます。変更の確かめ方、リポジトリの構成、設計の文書は [CONTRIBUTING.ja.md](../CONTRIBUTING.ja.md) にまとめています。

## ライセンス

[MIT](../../LICENSE) です。使用しているライブラリのライセンスは、アプリの「設定」の「アプリについて」で読めます。

ShoHerd は非公式のプロジェクトで、Anthropic、OpenAI、Google、xAI、OpenCode、T3 Tools、cmux、Herdr、Orca とは提携しておらず、承認も受けていません。製品名とロゴは各社のもので、MIT ライセンスの対象ではありません。macOS では、PC に入っているアプリのアイコンを表示します。

名前は「群れ」を意味する英語の herd から付けました。
