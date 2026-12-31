<p align="center"><img src="../../apps/desktop/app-icon.svg" width="120" alt=""></p>

<h1 align="center">ShoHerd</h1>

<p align="center">你的代理，现在在做什么？</p>

<p align="center"><a href="https://shoherd.pages.dev/zh-hans/"><b>shoherd.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoherd/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoherd?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoherd/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoherd/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#安装"><img src="https://img.shields.io/badge/macOS-supported-blue" alt="macOS: supported"></a>
  <a href="#安装"><img src="https://img.shields.io/badge/Linux-supported-blue" alt="Linux: supported"></a>
</p>

<p align="center">
  <a href="#支持的工具"><img src="https://img.shields.io/badge/Claude_Code-supported-blueviolet" alt="Claude Code: supported"></a>
  <a href="#支持的工具"><img src="https://img.shields.io/badge/Codex-supported-blueviolet" alt="Codex: supported"></a>
  <a href="#支持的工具"><img src="https://img.shields.io/badge/Antigravity-supported-blueviolet" alt="Antigravity: supported"></a>
  <a href="#支持的工具"><img src="https://img.shields.io/badge/Grok_Build-supported-blueviolet" alt="Grok Build: supported"></a>
  <a href="#支持的工具"><img src="https://img.shields.io/badge/OpenCode-supported-blueviolet" alt="OpenCode: supported"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  简体中文 |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## ShoHerd 是什么？

**同时运行几个代理，很快就分不清谁在做什么了。**

它是在推进，还是卡住了？读取了什么，又连接了哪里？这个不知何时多出来的文件夹是什么？

ShoHerd 让你交给代理、却看不见的工作重新清晰可见。

- **工作：** 每个会话此刻在做什么，哪一个需要你出手
- **上下文：** 加载了什么，token 用在了哪里
- **网络：** 与哪里通信，收发了多少数据
- **对话与记忆：** 记录了什么，记住了什么
- **文件：** 创建了什么，占用了多少空间

支持 Claude Code、Codex、Antigravity、Grok 和 OpenCode。你无需改变平时的用法，ShoHerd 也绝不会把对话内容发送到外部。

<p align="center"><img src="../images/sessions.zh-Hans.webp" alt="ShoHerd 的会话列表，显示状态、已用时间和冲突警告"></p>

它是一款常驻菜单栏的 macOS 和 Linux 桌面应用。借助 `shoherd` 命令和 MCP 服务器，即使在没有屏幕的 VPS 上，你和代理也能查到同样的信息。一切都在你的电脑上运行，无需账号，也不收集使用数据。

**[下载 macOS 版](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)**（Apple 芯片），或下载 Ubuntu 版（[x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb)、[arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb)）。服务器及其他安装方式请参阅[安装](#安装)。

## 功能

### 找到需要你处理的会话

- 查看每个会话的状态、正在做的工作、已用时间、token 数，以及 CPU、GPU（macOS）和内存用量。
- 当会话正在等待你的许可或回答、无响应、已中断、残留进程，或与另一个会话修改同一工作树时，你会收到通知。等待输入通知、完成通知和完成提示音可以分别开启或关闭。
- 点击会话标题，即可跳转到运行它的工具。已经结束的 CLI 会话会在新的终端中继续。
- 结束卡住的会话的进程。

### 查看发送给代理的内容

![会话的上下文，按工具定义、指令文件、消息等分类，并显示各部分的大小](../images/context.zh-Hans.webp)

展开会话即可查看当前的上下文：工具定义、系统提示词、指令文件、摘要和消息，以及各部分大约占用的 token 数。你也可以在编辑器中打开全文。

### 查看它在与谁通信

![会话的网络通信，包括主机、用途、收发字节数和耗时](../images/network.zh-Hans.webp)

“网络”标签页列出发往模型、MCP 服务器、网站以及命令所访问主机的请求，并显示收发字节数和耗时。你可以把列表导出为日志文件。

### 找回磁盘空间

![代理使用的存储空间，按从大到小列出它们创建的文件夹](../images/storage.zh-Hans.webp)

代理会留下 `node_modules`、构建产物、工作树和旧对话。ShoHerd 会找到它们、显示大小，并把你选中的移到废纸篓。只有无法移到废纸篓的 OpenCode 对话会在你确认后逐个永久删除。要只看某个会话创建的内容，展开它并打开“存储”标签页。

### 在终端、服务器和代理中查询

在 VPS 上运行 T3 Code、Claude Code 或 Codex 时，也可以用 `shoherd` 命令查看那里的会话、上下文、网络通信、对话记录、记忆和占用空间。它不需要屏幕，也可以通过 SSH 使用。

代理可以通过 MCP 查询这些信息。在“设置”的“MCP”中把 ShoHerd 添加到代理后，就可以这样问它：“哪些会话在等我回答？”“Codex 昨天在这个项目里做了什么？”

命令和 MCP 都不能删除任何内容，也不能结束进程。

### 不看屏幕也能知道

代理工作时，菜单栏里的小羊会走动。会话占用的 CPU、GPU 和内存越多，它走得越快。你可以用文字描述想要的图标或完成提示音，让 Claude Code、Codex 或 Antigravity 为你制作。

应用和 `shoherd` 命令支持简体中文、繁体中文、英语、法语、意大利语、日语、韩语、葡萄牙语和西班牙语。

## 支持的工具

| 工具 | 会话、上下文和网络 | 对话历史 | 代理记忆 |
|---|---|---|---|
| Claude Code（CLI） | 支持 | 支持 | 支持 |
| Codex（CLI 和 ChatGPT 应用） | 支持 | 支持 | 支持 |
| Antigravity（`agy` CLI 和应用） | 支持 | 支持 | 暂不支持 |
| Grok Build（CLI） | 支持（不含工具定义） | 支持 | 支持 |
| OpenCode 2（CLI） | 支持（不含系统提示词和工具定义） | 支持 | 支持 |

从 T3 Code、cmux、Orca 或 Herdr 启动的会话会显示为该应用的会话，点击标题即可跳转过去。从 Claude 桌面应用启动的会话不会显示，因为其中一些在云端运行，不会在你的电脑上留下记录。

## 安装

### macOS

需要搭载 Apple 芯片的 Mac。下载并打开 [ShoHerd.dmg](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)，然后把 ShoHerd 拖到“应用程序”文件夹。有新版本时，ShoHerd 会提醒你。

### Linux

适用于 Ubuntu 24.04 及以上版本。下载 [x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb) 或 [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb) 的 `.deb` 并安装，其中已包含 `shoherd` 命令。有新版本时，应用会通知你。

```sh
sudo apt install ./ShoHerd-linux-x64.deb
```

没有屏幕的服务器只需要命令。用下面这一行，可以在任何发行版（x64 和 arm64）上安装。

### 用命令安装

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoherd/main/install.sh | sh
```

在 macOS 和 Ubuntu 桌面上，会同时安装应用和 `shoherd` 命令。在 Ubuntu 上使用 `apt`，因此会要求输入密码。在服务器、通过 SSH 连接的电脑和其他 Linux 发行版上，只安装命令。再次运行即可更新。如果只需要命令，请把行尾改为 `| sh -s -- --cli-only`。

### 数据的位置

ShoHerd 会自动找到各工具的数据，包括通过 `CLAUDE_CONFIG_DIR` 和 `CODEX_HOME` 指定的位置，以及正在运行的 T3 Code 和 Orca 服务器的数据。要查看已停止的服务器的数据，请用 `T3CODE_HOME` 或 `ORCA_USER_DATA_PATH` 指定位置。你可以在设置中添加其他位置和账号。

### 从源代码构建

你需要 [Rust](https://rustup.rs) 1.92 或更高版本、[Node.js](https://nodejs.org) 24 或更高版本、[pnpm](https://pnpm.io)，以及适用于你的操作系统的 [Tauri 前置依赖](https://v2.tauri.app/start/prerequisites/)。

```sh
git clone https://github.com/hukusuke1007/shoherd.git
cd shoherd
pnpm install
pnpm build --bundles app                               # macOS
pnpm build --bundles deb                               # Ubuntu
cargo install --locked --path crates/shoherd-cli       # 仅 shoherd 命令
```

在 macOS 上，把 `target/release/bundle/macos/ShoHerd.app` 移到“应用程序”文件夹。在 Ubuntu 上，用 `apt` 安装 `target/release/bundle/deb` 中的 `.deb`。

### 命令行

```sh
shoherd sessions      # 列出会话
shoherd watch         # 持续显示会话
shoherd context <ID>  # 发送给代理的内容
shoherd network <ID>  # 正在与谁通信
shoherd files <ID>    # 会话创建的文件和文件夹
shoherd history       # 对话记录（加上 ID 可阅读该对话）
shoherd memory        # 代理记住的内容
shoherd storage       # 占用的空间
shoherd open <ID>     # 在原工具中打开会话
shoherd exclude <ID>  # 停止监视（用 include 恢复）
shoherd status        # 各工具数据所在的位置
```

ID 可以缩短，只要不与其他 ID 混淆即可。加上 `--json` 会输出 JSON，加上 `--help` 可以查看各命令的选项。

在脚本中，可以用 `shoherd context --session-id <ID> --json` 输出单个会话的 token 用量和工具名称，不包含对话内容。输出格式、错误和限制见 [CLI-CONTEXT.md](../../CLI-CONTEXT.md)（英文）。

### MCP

在应用中打开“设置”的“MCP”，点击 Claude Code、Codex、Antigravity、Grok Build 或 OpenCode 旁边的“添加”。从下一个会话开始，该代理就能使用 ShoHerd。在 T3 Code 中，可以通过已添加的代理使用。

如果只想在一个项目中使用，请在右上角切换到“项目”后再添加。Claude Code 会在首次使用时请求你的许可，Codex 只在你信任的文件夹中读取项目设置。展开一行，可以看到按钮所运行的命令，也可以复制它，或在终端中运行。

如果只安装了命令，请自行添加：

```sh
claude mcp add --scope user shoherd -- ~/.local/bin/shoherd mcp
codex mcp add shoherd -- ~/.local/bin/shoherd mcp
```

要让本机的代理查看服务器，请让它通过 SSH 启动 ShoHerd。这不会打开任何端口。

```sh
claude mcp add --scope user shoherd-vps -- ssh my-vps .local/bin/shoherd mcp
```

代理也能读取其他项目和其他工具中的对话，读取的内容可能会发送给该代理的提供商。如果只想提供标题和大小等信息，请在“设置”的“MCP”中关闭“同时提供对话内容”。

## 隐私

ShoHerd 只读取各工具的数据。只有在你要求时才会改动它们：把内容移到废纸篓，或通过工具自身的 CLI 删除 OpenCode 对话、登录、退出登录、添加 ShoHerd 作为 MCP 服务器。API 密钥和 token 在屏幕上会被遮盖。

ShoHerd 没有服务器，所以你的对话和设置不会被发送出去。ShoHerd 只在以下情况下连接外部：

| 何时 | 连接到 | 发送的内容 |
|---|---|---|
| 显示会话的通信对象时 | 你使用的 DNS 服务器 | IP 地址和可能的主机名 |
| 启动时和每小时检查新版本，以及你选择更新后下载时 | GitHub | 只有对文件的请求，连当前版本也不会发送。可以在设置中关闭自动检查 |
| 制作图标或提示音时 | 你选择的工具：Claude Code、Codex 或 Antigravity | 你输入的描述；修改图标时还包括当前草稿 |
| 在设置中登录或退出登录时 | 由工具自身的 CLI 连接其服务 | 该 CLI 发送的内容 |
| 在设置的“MCP”中添加的代理进行查询时 | 该代理，它可能会把内容发送给提供商 | 它查询的会话、对话、记忆、通信记录和占用空间。可以在设置中选择不提供内容 |

ShoHerd 自己的设置在 macOS 上保存在 `~/Library/Application Support/app.product.shoherd`，在 Linux 上保存在 `~/.config/shoherd`。

## 已知限制

- 各工具没有公开其数据的存储方式。工具更新后，ShoHerd 的部分功能可能会失效，直到 ShoHerd 完成适配。
- OpenCode 不会记录它何时请求许可。如果命令或文件修改在几秒后仍未开始，ShoHerd 会显示为等待许可。网页和 MCP 服务器的许可请求无法识别。
- OpenCode 在同一个后台进程中运行所有会话，因此 ShoHerd 无法单独结束某个会话。
- 收发字节数只在 macOS 上测量，而且只在 ShoHerd 运行期间测量。
- 在 Linux 上，应用已在虚拟机中的 Ubuntu 26.04（GNOME、arm64）上确认。在 Ubuntu 24.04（x64、arm64）上只确认了安装和启动。尚未在带 GPU 的电脑和其他桌面环境上试用。在 GNOME 以外的桌面环境上，菜单栏里的小羊可能不会动。

## 参与开发

运行 `pnpm install` 和 `pnpm dev` 即可从源代码启动应用。需要运行的检查、仓库结构和设计文档见 [CONTRIBUTING.md](../../CONTRIBUTING.md)（英文）。

## 许可证

[MIT](../../LICENSE)。所用开源库的许可证可在应用的“设置”>“关于”中查看。

ShoHerd 是非官方项目，与 Anthropic、OpenAI、Google、xAI、OpenCode、T3 Tools、cmux、Herdr 或 Orca 没有关联，也未获得其认可。产品名称和标志归各自所有者所有，不在 MIT 许可证的范围内。在 macOS 上，应用会显示你电脑上已安装工具的图标。

名称来自英文 herd（畜群）：让你的一群代理始终在视线之内。
