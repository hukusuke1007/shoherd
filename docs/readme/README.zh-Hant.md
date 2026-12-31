<p align="center"><img src="../../apps/desktop/app-icon.svg" width="120" alt=""></p>

<h1 align="center">ShoHerd</h1>

<p align="center">你的代理，現在在做什麼？</p>

<p align="center"><a href="https://shoherd.pages.dev/zh-hant/"><b>shoherd.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoherd/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoherd?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoherd/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoherd/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#安裝"><img src="https://img.shields.io/badge/macOS-supported-blue" alt="macOS: supported"></a>
  <a href="#安裝"><img src="https://img.shields.io/badge/Linux-supported-blue" alt="Linux: supported"></a>
</p>

<p align="center">
  <a href="#支援的工具"><img src="https://img.shields.io/badge/Claude_Code-supported-blueviolet" alt="Claude Code: supported"></a>
  <a href="#支援的工具"><img src="https://img.shields.io/badge/Codex-supported-blueviolet" alt="Codex: supported"></a>
  <a href="#支援的工具"><img src="https://img.shields.io/badge/Antigravity-supported-blueviolet" alt="Antigravity: supported"></a>
  <a href="#支援的工具"><img src="https://img.shields.io/badge/Grok_Build-supported-blueviolet" alt="Grok Build: supported"></a>
  <a href="#支援的工具"><img src="https://img.shields.io/badge/OpenCode-supported-blueviolet" alt="OpenCode: supported"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  繁體中文 |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## ShoHerd 是什麼？

**同時執行幾個代理，很快就分不清誰在做什麼了。**

它是在推進，還是卡住了？讀取了什麼，又連線到哪裡？這個不知何時多出來的資料夾是什麼？

ShoHerd 讓你交給代理、卻看不見的工作重新清晰可見。

- **工作：** 每個工作階段此刻在做什麼，哪一個需要你出手
- **上下文：** 載入了什麼，token 用在了哪裡
- **網路：** 與哪裡通訊，收發了多少資料
- **對話與記憶：** 記錄了什麼，記住了什麼
- **檔案：** 建立了什麼，佔用了多少空間

支援 Claude Code、Codex、Antigravity、Grok 和 OpenCode。你不需要改變平時的用法，ShoHerd 也絕不會把對話內容傳送到外部。

<p align="center"><img src="../images/sessions.zh-Hant.webp" alt="ShoHerd 的工作階段清單，顯示狀態、經過時間和衝突警告"></p>

它是一款常駐選單列的 macOS 和 Linux 桌面應用程式。透過 `shoherd` 指令和 MCP 伺服器，即使在沒有螢幕的 VPS 上，你和代理也能查到同樣的資訊。一切都在你的電腦上執行，不需要帳號，也不收集使用資料。

**[下載 macOS 版](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)**（Apple 晶片），或下載 Ubuntu 版（[x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb)、[arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb)）。伺服器及其他安裝方式請參閱[安裝](#安裝)。

## 功能

### 找到需要你處理的工作階段

- 查看每個工作階段的狀態、正在做的工作、經過時間、token 數，以及 CPU、GPU（macOS）和記憶體用量。
- 當工作階段正在等待你的許可或回答、沒有回應、已中斷、有程序殘留，或與另一個工作階段變更同一個工作樹時，你會收到通知。等待輸入通知、完成通知和完成音效可以分別開啟或關閉。
- 點一下工作階段的標題，即可跳到執行它的工具。已經結束的 CLI 工作階段會在新的終端機中繼續。
- 結束卡住的工作階段的程序。

### 查看傳送給代理的內容

![工作階段的上下文，依工具定義、指示檔案、訊息等分類，並顯示各部分的大小](../images/context.zh-Hant.webp)

展開工作階段即可查看目前的上下文：工具定義、系統提示詞、指示檔案、摘要和訊息，以及各部分大約佔用的 token 數。你也可以在編輯器中打開全文。

### 查看它在與誰通訊

![工作階段的網路通訊，包括主機、用途、收發位元組數和耗時](../images/network.zh-Hant.webp)

「網路」分頁列出傳送到模型、MCP 伺服器、網站以及指令所連線主機的請求，並顯示收發位元組數和耗時。你可以把清單匯出為記錄檔。

### 找回磁碟空間

![代理使用的儲存空間，由大到小列出它們建立的資料夾](../images/storage.zh-Hant.webp)

代理會留下 `node_modules`、建置產物、工作樹和舊對話。ShoHerd 會找出它們、顯示大小，並把你選取的移到垃圾桶。只有無法移到垃圾桶的 OpenCode 對話會在你確認後逐一永久刪除。要只看某個工作階段建立的內容，展開它並開啟「儲存空間」分頁。

### 在終端機、伺服器和代理中查詢

在 VPS 上執行 T3 Code、Claude Code 或 Codex 時，也可以用 `shoherd` 指令查看那裡的工作階段、上下文、網路通訊、對話記錄、記憶和占用空間。它不需要螢幕，也可以透過 SSH 使用。

代理可以透過 MCP 查詢這些資訊。在「設定」的「MCP」中把 ShoHerd 加入代理後，就可以這樣問它：「哪些工作階段在等我回答？」「Codex 昨天在這個專案裡做了什麼？」

指令和 MCP 都不能刪除任何內容，也不能結束處理程序。

### 不看螢幕也能知道

代理工作時，選單列裡的小羊會走動。工作階段使用的 CPU、GPU 和記憶體越多，牠走得越快。你可以用文字描述想要的圖像或完成音效，讓 Claude Code、Codex 或 Antigravity 為你製作。

應用程式和 `shoherd` 指令支援繁體中文、簡體中文、英文、法文、義大利文、日文、韓文、葡萄牙文和西班牙文。

## 支援的工具

| 工具 | 工作階段、上下文和網路 | 對話紀錄 | 代理記憶 |
|---|---|---|---|
| Claude Code（CLI） | 支援 | 支援 | 支援 |
| Codex（CLI 和 ChatGPT 應用程式） | 支援 | 支援 | 支援 |
| Antigravity（`agy` CLI 和應用程式） | 支援 | 支援 | 尚未支援 |
| Grok Build（CLI） | 支援（不含工具定義） | 支援 | 支援 |
| OpenCode 2（CLI） | 支援（不含系統提示詞和工具定義） | 支援 | 支援 |

從 T3 Code、cmux、Orca 或 Herdr 啟動的工作階段會顯示為該應用程式的工作階段，點一下標題即可跳過去。從 Claude 桌面應用程式啟動的工作階段不會顯示，因為其中一些在雲端執行，不會在你的電腦上留下紀錄。

## 安裝

### macOS

需要搭載 Apple 晶片的 Mac。下載並打開 [ShoHerd.dmg](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)，然後把 ShoHerd 拖到「應用程式」資料夾。有新版本時，ShoHerd 會通知你。

### Linux

適用於 Ubuntu 24.04 以上版本。下載 [x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb) 或 [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb) 的 `.deb` 並安裝，其中已包含 `shoherd` 指令。有新版本時，應用程式會通知你。

```sh
sudo apt install ./ShoHerd-linux-x64.deb
```

沒有螢幕的伺服器只需要指令。用下面這一行，可以在任何發行版（x64 和 arm64）上安裝。

### 用指令安裝

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoherd/main/install.sh | sh
```

在 macOS 和 Ubuntu 桌面上，會同時安裝應用程式和 `shoherd` 指令。在 Ubuntu 上使用 `apt`，因此會要求輸入密碼。在伺服器、透過 SSH 連線的電腦和其他 Linux 發行版上，只安裝指令。再次執行即可更新。如果只需要指令，請把行尾改為 `| sh -s -- --cli-only`。

### 資料的位置

ShoHerd 會自動找到各工具的資料，包括以 `CLAUDE_CONFIG_DIR` 和 `CODEX_HOME` 指定的位置，以及正在執行的 T3 Code 和 Orca 伺服器的資料。要查看已停止的伺服器的資料，請用 `T3CODE_HOME` 或 `ORCA_USER_DATA_PATH` 指定位置。你可以在設定中加入其他位置和帳號。

### 從原始碼建置

你需要 [Rust](https://rustup.rs) 1.92 或更新版本、[Node.js](https://nodejs.org) 24 或更新版本、[pnpm](https://pnpm.io)，以及適用於你的作業系統的 [Tauri 必要條件](https://v2.tauri.app/start/prerequisites/)。

```sh
git clone https://github.com/hukusuke1007/shoherd.git
cd shoherd
pnpm install
pnpm build --bundles app                               # macOS
pnpm build --bundles deb                               # Ubuntu
cargo install --locked --path crates/shoherd-cli       # 僅 shoherd 指令
```

在 macOS 上，把 `target/release/bundle/macos/ShoHerd.app` 移到「應用程式」資料夾。在 Ubuntu 上，用 `apt` 安裝 `target/release/bundle/deb` 中的 `.deb`。

### 命令列

```sh
shoherd sessions      # 列出工作階段
shoherd watch         # 持續顯示工作階段
shoherd context <ID>  # 傳送給代理的內容
shoherd network <ID>  # 正在與誰通訊
shoherd files <ID>    # 工作階段建立的檔案和資料夾
shoherd history       # 對話記錄（加上 ID 可閱讀該對話）
shoherd memory        # 代理記住的內容
shoherd storage       # 占用的空間
shoherd open <ID>     # 在原工具中開啟工作階段
shoherd exclude <ID>  # 停止監看（用 include 恢復）
shoherd status        # 各工具資料所在的位置
```

ID 可以縮短，只要不與其他 ID 混淆即可。加上 `--json` 會輸出 JSON，加上 `--help` 可以查看各指令的選項。

在指令碼中，可以用 `shoherd context --session-id <ID> --json` 輸出單一工作階段的 token 用量和工具名稱，不包含對話內容。輸出格式、錯誤和限制請見 [CLI-CONTEXT.md](../../CLI-CONTEXT.md)（英文）。

### MCP

在應用程式中開啟「設定」的「MCP」，按下 Claude Code、Codex、Antigravity、Grok Build 或 OpenCode 旁邊的「加入」。從下一個工作階段開始，該代理就能使用 ShoHerd。在 T3 Code 中，可以透過已加入的代理使用。

如果只想在一個專案中使用，請在右上角切換到「專案」後再加入。Claude Code 會在首次使用時請求你的許可，Codex 只在你信任的資料夾中讀取專案設定。展開一列，可以看到按鈕所執行的指令，也可以複製它，或在終端機中執行。

如果只安裝了指令，請自行加入：

```sh
claude mcp add --scope user shoherd -- ~/.local/bin/shoherd mcp
codex mcp add shoherd -- ~/.local/bin/shoherd mcp
```

要讓本機的代理查看伺服器，請讓它透過 SSH 啟動 ShoHerd。這不會開啟任何連接埠。

```sh
claude mcp add --scope user shoherd-vps -- ssh my-vps .local/bin/shoherd mcp
```

代理也能讀取其他專案和其他工具中的對話，讀取的內容可能會傳送給該代理的提供商。如果只想提供標題和大小等資訊，請在「設定」的「MCP」中關閉「同時提供對話內容」。

## 隱私

ShoHerd 只讀取各工具的資料。只有在你要求時才會更動它們：把內容移到垃圾桶，或透過工具本身的 CLI 刪除 OpenCode 對話、登入、登出、加入 ShoHerd 作為 MCP 伺服器。API 金鑰和 token 在畫面上會被遮蔽。

ShoHerd 沒有伺服器，所以你的對話和設定不會被傳送出去。ShoHerd 只在以下情況連線到外部：

| 何時 | 連線到 | 傳送的內容 |
|---|---|---|
| 顯示工作階段的通訊對象時 | 你使用的 DNS 伺服器 | IP 位址和可能的主機名稱 |
| 啟動時和每小時檢查新版本，以及你選擇更新後下載時 | GitHub | 只有對檔案的請求，連目前的版本也不會傳送。可以在設定中關閉自動檢查 |
| 製作圖像或音效時 | 你選擇的工具：Claude Code、Codex 或 Antigravity | 你輸入的描述；修改圖像時還包括目前的草稿 |
| 在設定中登入或登出時 | 由工具本身的 CLI 連線到其服務 | 該 CLI 傳送的內容 |
| 在設定的「MCP」中加入的代理進行查詢時 | 該代理，它可能會把內容傳送給提供商 | 它查詢的工作階段、對話、記憶、通訊記錄和占用空間。可以在設定中選擇不提供內容 |

ShoHerd 自己的設定在 macOS 上存放於 `~/Library/Application Support/app.product.shoherd`，在 Linux 上存放於 `~/.config/shoherd`。

## 已知限制

- 各工具沒有公開其資料的儲存方式。工具更新後，ShoHerd 的部分功能可能會失效，直到 ShoHerd 完成因應。
- OpenCode 不會記錄它何時要求許可。如果指令或檔案修改在幾秒後仍未開始，ShoHerd 會顯示為等待許可。網頁和 MCP 伺服器的許可要求無法辨識。
- OpenCode 在同一個背景程序中執行所有工作階段，因此 ShoHerd 無法單獨結束某個工作階段。
- 收發位元組數只在 macOS 上測量，而且只在 ShoHerd 執行期間測量。
- 在 Linux 上，應用程式已在虛擬機器中的 Ubuntu 26.04（GNOME、arm64）上確認。在 Ubuntu 24.04（x64、arm64）上只確認了安裝和啟動。尚未在有 GPU 的電腦和其他桌面環境上試用。在 GNOME 以外的桌面環境上，選單列裡的小羊可能不會動。

## 參與開發

執行 `pnpm install` 和 `pnpm dev` 即可從原始碼啟動應用程式。需要執行的檢查、儲存庫結構和設計文件請見 [CONTRIBUTING.md](../../CONTRIBUTING.md)（英文）。

## 授權條款

[MIT](../../LICENSE)。所用開放原始碼函式庫的授權條款可在應用程式的「設定」>「關於」中查看。

ShoHerd 是非官方專案，與 Anthropic、OpenAI、Google、xAI、OpenCode、T3 Tools、cmux、Herdr 或 Orca 沒有關聯，也未獲得其認可。產品名稱和標誌歸各自擁有者所有，不在 MIT 授權條款的範圍內。在 macOS 上，應用程式會顯示你電腦上已安裝工具的圖像。

名稱來自英文 herd（牧群）：讓你的一群代理始終在視線之內。
