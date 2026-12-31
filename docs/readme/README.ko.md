<p align="center"><img src="../../apps/desktop/app-icon.svg" width="120" alt=""></p>

<h1 align="center">ShoHerd</h1>

<p align="center">그 에이전트, 지금 뭐 하고 있나요?</p>

<p align="center"><a href="https://shoherd.pages.dev/ko/"><b>shoherd.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoherd/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoherd?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoherd/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoherd/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#설치"><img src="https://img.shields.io/badge/macOS-supported-blue" alt="macOS: supported"></a>
  <a href="#설치"><img src="https://img.shields.io/badge/Linux-supported-blue" alt="Linux: supported"></a>
</p>

<p align="center">
  <a href="#지원하는-도구"><img src="https://img.shields.io/badge/Claude_Code-supported-blueviolet" alt="Claude Code: supported"></a>
  <a href="#지원하는-도구"><img src="https://img.shields.io/badge/Codex-supported-blueviolet" alt="Codex: supported"></a>
  <a href="#지원하는-도구"><img src="https://img.shields.io/badge/Antigravity-supported-blueviolet" alt="Antigravity: supported"></a>
  <a href="#지원하는-도구"><img src="https://img.shields.io/badge/Grok_Build-supported-blueviolet" alt="Grok Build: supported"></a>
  <a href="#지원하는-도구"><img src="https://img.shields.io/badge/OpenCode-supported-blueviolet" alt="OpenCode: supported"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  한국어 |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## ShoHerd란?

**에이전트를 여러 개 동시에 돌리면, 누가 무엇을 하는지 금세 놓치게 됩니다.**

작업이 진행되고 있을까요, 멈춰 있을까요? 무엇을 읽고, 어디에 연결했을까요? 어느새 생긴 이 폴더는 무엇일까요?

ShoHerd는 맡겨 두고 보이지 않게 된 에이전트의 작업을 다시 보이게 합니다.

- **작업:** 각 세션이 지금 무엇을 하는지, 어느 세션에 도움이 필요한지
- **컨텍스트:** 무엇을 불러왔고, 토큰을 어디에 쓰는지
- **네트워크:** 어디와 통신하고, 데이터를 얼마나 주고받는지
- **대화와 메모리:** 무엇을 기록하고, 무엇을 기억하는지
- **파일:** 무엇을 만들고, 공간을 얼마나 차지하는지

Claude Code, Codex, Antigravity, Grok, OpenCode를 지원합니다. 평소 사용 방식을 바꿀 필요가 없고, ShoHerd가 대화 내용을 외부로 보내는 일도 없습니다.

<p align="center"><img src="../images/sessions.ko.webp" alt="ShoHerd의 세션 목록. 상태, 경과 시간, 충돌 경고가 표시됨"></p>

메뉴 막대에 상주하는 macOS·Linux용 데스크톱 앱입니다. `shoherd` 명령과 MCP 서버를 쓰면 화면이 없는 VPS에서도 터미널이나 에이전트에서 같은 정보를 확인할 수 있습니다. 모든 것이 내 컴퓨터에서 실행됩니다. 계정도 필요 없고, 사용 정보를 수집하지도 않습니다.

**[macOS용 다운로드](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)** (Apple 실리콘). Ubuntu용은 [x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb)와 [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb)가 있습니다. 서버와 다른 설치 방법은 [설치](#설치)를 참고하세요.

## 할 수 있는 일

### 손길이 필요한 세션 찾기

- 세션마다 상태, 작업 내용, 경과 시간, 토큰 수, CPU, GPU(macOS), 메모리 사용량을 확인할 수 있습니다.
- 세션이 허가나 답변을 기다리고 있거나, 응답하지 않거나, 중단되었거나, 프로세스를 남겼거나, 다른 세션과 같은 워크트리를 변경하고 있으면 알려 줍니다. 입력 대기 알림, 완료 알림, 완료 효과음은 각각 켜고 끌 수 있습니다.
- 세션 제목을 클릭하면 세션이 실행 중인 도구로 이동합니다. 이미 끝난 CLI 세션은 새 터미널에서 이어집니다.
- 멈춘 세션의 프로세스를 종료할 수 있습니다.

### 에이전트에 무엇이 전달되는지 보기

![세션의 컨텍스트. 도구 정의, 지시 파일, 메시지 등의 크기가 나열되어 있음](../images/context.ko.webp)

세션을 펼치면 현재 컨텍스트를 볼 수 있습니다. 도구 정의, 시스템 프롬프트, 지시 파일, 요약, 메시지로 나누어 각각의 대략적인 토큰 수를 보여 줍니다. 전체 텍스트를 편집기에서 열 수도 있습니다.

### 어디와 통신하는지 보기

![세션의 네트워크 통신. 호스트, 용도, 송수신량, 소요 시간이 나열되어 있음](../images/network.ko.webp)

네트워크 탭에는 모델, MCP 서버, 웹사이트, 명령이 접속한 호스트로 보낸 요청이 송수신량, 소요 시간과 함께 표시됩니다. 목록은 로그 파일로 내보낼 수 있습니다.

### 디스크 공간 되찾기

![에이전트가 사용하는 저장 공간. 에이전트가 만든 폴더가 큰 순서대로 나열되어 있음](../images/storage.ko.webp)

에이전트는 `node_modules`, 빌드 결과물, 워크트리, 오래된 대화를 남깁니다. ShoHerd는 이것들을 찾아 크기를 보여 주고, 선택한 것을 휴지통으로 옮깁니다. 휴지통으로 옮길 수 없는 OpenCode 대화만 확인을 거쳐 하나씩 완전히 삭제합니다. 한 세션이 만든 것만 보려면 세션을 펼쳐 저장 공간 탭을 여세요.

### 터미널, 서버, 에이전트에서 확인하기

VPS에서 T3 Code, Claude Code, Codex를 실행할 때도 `shoherd` 명령으로 그곳의 세션, 컨텍스트, 통신, 대화 기록, 메모리, 용량을 똑같이 확인할 수 있습니다. 화면이 필요 없고, SSH로도 쓸 수 있습니다.

에이전트는 MCP로 이 정보를 찾아볼 수 있습니다. 설정의 ‘MCP’에서 에이전트에 등록하면 “내 답을 기다리는 세션이 어떤 거야?”, “어제 이 프로젝트에서 Codex가 뭘 했어?”처럼 물어볼 수 있습니다.

명령과 MCP로는 아무것도 삭제할 수 없고, 프로세스를 종료할 수도 없습니다.

### 화면을 보지 않아도 알기

에이전트가 작업하는 동안 메뉴 막대의 양이 걷습니다. 세션이 CPU, GPU, 메모리를 많이 쓸수록 더 빨리 걷습니다. 원하는 아이콘이나 완료 효과음을 글로 설명하면 Claude Code, Codex, Antigravity가 만들어 줍니다.

앱과 `shoherd` 명령은 한국어, 영어, 일본어, 프랑스어, 이탈리아어, 포르투갈어, 스페인어, 중국어(간체, 번체)로 사용할 수 있습니다.

## 지원하는 도구

| 도구 | 세션, 컨텍스트, 네트워크 | 대화 기록 | 에이전트 메모리 |
|---|---|---|---|
| Claude Code(CLI) | 지원 | 지원 | 지원 |
| Codex(CLI와 ChatGPT 앱) | 지원 | 지원 | 지원 |
| Antigravity(`agy` CLI와 앱) | 지원 | 지원 | 아직 미지원 |
| Grok Build(CLI) | 지원(도구 정의 제외) | 지원 | 지원 |
| OpenCode 2(CLI) | 지원(시스템 프롬프트와 도구 정의 제외) | 지원 | 지원 |

T3 Code, cmux, Orca, Herdr에서 시작한 세션은 해당 앱의 세션으로 표시되며, 제목을 클릭하면 그 앱으로 이동합니다. Claude 데스크톱 앱에서 시작한 세션은 표시하지 않습니다. 일부는 클라우드에서 실행되어 컴퓨터에 기록이 남지 않기 때문입니다.

## 설치

### macOS

Apple 실리콘 Mac이 필요합니다. [ShoHerd.dmg](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)를 내려받아 열고 ShoHerd를 응용 프로그램 폴더로 드래그하세요. 새 버전이 나오면 ShoHerd가 알려 줍니다.

### Linux

Ubuntu 24.04 이상에서 쓸 수 있습니다. [x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb) 또는 [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb)용 `.deb`를 내려받아 설치하세요. `shoherd` 명령도 함께 들어 있습니다. 새 버전이 나오면 앱이 알려 줍니다.

```sh
sudo apt install ./ShoHerd-linux-x64.deb
```

화면이 없는 서버에는 명령만 있으면 됩니다. 아래 한 줄로 어떤 배포판(x64, arm64)에도 설치할 수 있습니다.

### 명령으로 설치

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoherd/main/install.sh | sh
```

macOS와 Ubuntu 데스크톱에서는 앱과 `shoherd` 명령을 함께 설치합니다. Ubuntu에서는 `apt`를 쓰므로 암호를 묻습니다. 서버, SSH로 접속한 컴퓨터, 다른 Linux 배포판에서는 명령만 설치합니다. 다시 실행하면 최신 버전으로 업데이트됩니다. 명령만 설치하려면 줄 끝을 `| sh -s -- --cli-only`로 바꾸세요.

### 데이터 위치

ShoHerd는 각 도구의 데이터를 자동으로 찾습니다. `CLAUDE_CONFIG_DIR`과 `CODEX_HOME`으로 바꾼 위치와, 실행 중인 T3 Code와 Orca 서버의 데이터도 찾습니다. 멈춘 서버의 데이터를 보려면 `T3CODE_HOME`이나 `ORCA_USER_DATA_PATH`로 위치를 지정하세요. 다른 위치와 계정은 설정에서 추가할 수 있습니다.

### 소스에서 빌드

[Rust](https://rustup.rs) 1.92 이상, [Node.js](https://nodejs.org) 24 이상, [pnpm](https://pnpm.io), 그리고 운영체제에 맞는 [Tauri 필수 구성 요소](https://v2.tauri.app/start/prerequisites/)가 필요합니다.

```sh
git clone https://github.com/hukusuke1007/shoherd.git
cd shoherd
pnpm install
pnpm build --bundles app                               # macOS
pnpm build --bundles deb                               # Ubuntu
cargo install --locked --path crates/shoherd-cli       # shoherd 명령만
```

macOS에서는 만들어진 `target/release/bundle/macos/ShoHerd.app`을 응용 프로그램 폴더로 옮깁니다. Ubuntu에서는 `target/release/bundle/deb`의 `.deb`를 `apt`로 설치합니다.

### 명령줄

```sh
shoherd sessions      # 세션 목록
shoherd watch         # 세션을 계속 표시
shoherd context <ID>  # 에이전트에 전달되는 내용
shoherd network <ID>  # 통신하는 상대
shoherd files <ID>    # 세션이 만든 파일과 폴더
shoherd history       # 대화 기록 (ID를 붙이면 그 대화를 읽음)
shoherd memory        # 에이전트가 기억하는 내용
shoherd storage       # 사용 중인 용량
shoherd open <ID>     # 원래 도구에서 세션 열기
shoherd exclude <ID>  # 감시에서 제외 (되돌리려면 include)
shoherd status        # 각 도구의 데이터를 찾은 위치
```

ID는 다른 것과 구별되는 만큼만 줄여 쓸 수 있습니다. `--json`을 붙이면 JSON으로 출력하고, `--help`를 붙이면 각 명령의 옵션을 보여 줍니다.

스크립트에서는 `shoherd context --session-id <ID> --json`으로 한 세션의 토큰 양과 도구 이름을 대화 내용 없이 출력할 수 있습니다. 출력, 오류, 제한 사항은 [CLI-CONTEXT.md](../../CLI-CONTEXT.md)(영어)에 정리되어 있습니다.

### MCP

앱에서 설정의 ‘MCP’를 열고 Claude Code, Codex, Antigravity, Grok Build, OpenCode 옆의 **등록**을 누르세요. 다음에 시작하는 세션부터 그 에이전트가 ShoHerd를 쓸 수 있습니다. T3 Code에서는 등록한 에이전트를 통해 쓸 수 있습니다.

한 프로젝트에서만 쓰려면 오른쪽 위에서 **프로젝트**로 바꾼 뒤 등록하세요. Claude Code는 처음 쓸 때 허용할지 묻고, Codex는 신뢰한 폴더에서만 프로젝트 설정을 읽습니다. 행을 열면 버튼이 실행하는 명령이 보입니다. 복사하거나 터미널에서 실행할 수도 있습니다.

명령만 설치했다면 직접 등록하세요.

```sh
claude mcp add --scope user shoherd -- ~/.local/bin/shoherd mcp
codex mcp add shoherd -- ~/.local/bin/shoherd mcp
```

내 컴퓨터의 에이전트가 서버를 살펴보게 하려면 SSH로 ShoHerd를 실행하게 하세요. 포트는 열리지 않습니다.

```sh
claude mcp add --scope user shoherd-vps -- ssh my-vps .local/bin/shoherd mcp
```

에이전트는 다른 프로젝트나 다른 도구의 대화도 읽을 수 있으며, 읽은 내용은 그 에이전트의 제공사로 전송될 수 있습니다. 제목이나 크기 같은 정보만 전달하려면 설정의 ‘MCP’에서 **대화 내용도 전달**을 끄세요.

## 개인정보 보호

ShoHerd는 각 도구의 데이터를 읽기만 합니다. 데이터를 바꾸는 것은 사용자가 요청할 때뿐입니다. 휴지통으로 옮길 때와, 도구 자체의 CLI로 OpenCode 대화를 삭제하거나 로그인, 로그아웃하거나 ShoHerd를 MCP 서버로 등록할 때가 여기에 해당합니다. API 키와 토큰은 화면에서 가려집니다.

ShoHerd의 서버는 존재하지 않으므로 대화와 설정이 전송될 일이 없습니다. ShoHerd가 외부와 통신하는 경우는 다음뿐입니다.

| 언제 | 어디로 | 보내는 내용 |
|---|---|---|
| 세션이 통신하는 상대의 이름을 표시할 때 | 사용 중인 DNS 서버 | IP 주소와 호스트 이름 후보 |
| 시작할 때와 1시간마다 새 버전을 확인할 때와, 업데이트를 선택해 내려받을 때 | GitHub | 파일 요청만 보내며 현재 버전도 보내지 않음. 자동 확인은 설정에서 끌 수 있음 |
| 아이콘이나 효과음을 만들 때 | 선택한 도구(Claude Code, Codex, Antigravity) | 입력한 설명과, 아이콘을 다듬을 때는 현재 시안 |
| 설정에서 로그인하거나 로그아웃할 때 | 도구 자체의 CLI가 해당 서비스에 접속 | 그 CLI가 보내는 내용 |
| 설정의 ‘MCP’에서 등록한 에이전트가 정보를 찾아볼 때 | 그 에이전트. 제공사로 전송할 수 있음 | 찾아본 세션, 대화, 메모리, 통신 기록, 용량. 내용을 전달하지 않도록 설정에서 고를 수 있음 |

ShoHerd의 설정은 macOS에서는 `~/Library/Application Support/app.product.shoherd`, Linux에서는 `~/.config/shoherd`에 저장됩니다.

## 알려진 제한 사항

- 각 도구는 데이터 저장 방식을 공개하지 않습니다. 도구가 업데이트되면 ShoHerd가 대응할 때까지 일부 기능이 동작하지 않을 수 있습니다.
- OpenCode는 권한을 요청한 사실을 기록하지 않습니다. 명령이나 파일 변경이 몇 초가 지나도 시작되지 않으면 권한 대기로 표시합니다. 웹 페이지와 MCP 서버의 권한 대기는 알 수 없습니다.
- OpenCode는 모든 세션을 하나의 백그라운드 프로세스에서 실행하므로, 세션을 하나씩 종료할 수 없습니다.
- 송수신량은 macOS에서만, 그리고 ShoHerd가 실행 중일 때만 측정됩니다.
- Linux 앱은 가상 머신의 Ubuntu 26.04(GNOME, arm64)에서 확인했습니다. Ubuntu 24.04(x64, arm64)에서는 설치와 실행만 확인했습니다. GPU가 있는 PC와 다른 데스크톱에서는 시험하지 않았습니다. GNOME이 아닌 데스크톱에서는 메뉴 막대의 양이 움직이지 않을 수 있습니다.

## 기여하기

`pnpm install`과 `pnpm dev`를 실행하면 소스에서 앱이 시작됩니다. 실행해야 할 검사, 저장소 구조, 설계 문서는 [CONTRIBUTING.md](../../CONTRIBUTING.md)(영어)에 정리되어 있습니다.

## 라이선스

[MIT](../../LICENSE) 라이선스입니다. 사용한 라이브러리의 라이선스는 앱의 설정 > 앱 정보에서 볼 수 있습니다.

ShoHerd는 비공식 프로젝트이며 Anthropic, OpenAI, Google, xAI, OpenCode, T3 Tools, cmux, Herdr, Orca와 제휴 관계가 없고 승인을 받지도 않았습니다. 제품 이름과 로고는 각 소유자의 것이며 MIT 라이선스가 적용되지 않습니다. macOS에서는 컴퓨터에 설치된 도구의 아이콘을 표시합니다.

이름은 ‘무리’를 뜻하는 영어 herd에서 따왔습니다. 에이전트 무리를 늘 눈앞에 두자는 뜻입니다.
