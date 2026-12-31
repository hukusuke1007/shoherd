<p align="center"><img src="../../apps/desktop/app-icon.svg" width="120" alt=""></p>

<h1 align="center">ShoHerd</h1>

<p align="center">I tuoi agenti sono al lavoro. Sai cosa stanno facendo?</p>

<p align="center"><a href="https://shoherd.pages.dev/it/"><b>shoherd.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoherd/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoherd?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoherd/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoherd/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#installazione"><img src="https://img.shields.io/badge/macOS-supported-blue" alt="macOS: supported"></a>
  <a href="#installazione"><img src="https://img.shields.io/badge/Linux-supported-blue" alt="Linux: supported"></a>
</p>

<p align="center">
  <a href="#strumenti-supportati"><img src="https://img.shields.io/badge/Claude_Code-supported-blueviolet" alt="Claude Code: supported"></a>
  <a href="#strumenti-supportati"><img src="https://img.shields.io/badge/Codex-supported-blueviolet" alt="Codex: supported"></a>
  <a href="#strumenti-supportati"><img src="https://img.shields.io/badge/Antigravity-supported-blueviolet" alt="Antigravity: supported"></a>
  <a href="#strumenti-supportati"><img src="https://img.shields.io/badge/Grok_Build-supported-blueviolet" alt="Grok Build: supported"></a>
  <a href="#strumenti-supportati"><img src="https://img.shields.io/badge/OpenCode-supported-blueviolet" alt="OpenCode: supported"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  Italiano |
  <a href="README.pt.md">Português</a>
</p>

---

## Che cos’è ShoHerd?

**Fai lavorare più agenti insieme e in poco tempo non sai più chi sta facendo cosa.**

Sta andando avanti o si è bloccato? Che cosa ha letto, e a che cosa si è collegato? Da dove arriva questa cartella?

ShoHerd rende di nuovo visibile il lavoro che affidi agli agenti.

- **Lavoro:** che cosa sta facendo ogni sessione in questo momento, e quale ha bisogno di te
- **Contesto:** che cosa ha caricato, e dove finiscono i token
- **Rete:** con chi comunica, e quanti dati scambia
- **Conversazioni e memoria:** che cosa registra, e che cosa ricorda
- **File:** che cosa crea, e quanto spazio occupa

Funziona con Claude Code, Codex, Antigravity, Grok e OpenCode. Non devi cambiare il modo in cui li usi, e ShoHerd non invia mai le tue conversazioni da nessuna parte.

<p align="center"><img src="../images/sessions.it.webp" alt="Elenco delle sessioni in ShoHerd con stato, tempo trascorso e un avviso di conflitto"></p>

È un’app desktop per macOS e Linux che resta nella barra dei menu. Con il comando `shoherd` e il suo server MCP, tu e i tuoi agenti potete consultare le stesse informazioni anche su un server senza schermo. Tutto viene eseguito sul tuo computer. Non servono account e non c’è telemetria.

**[Scarica per macOS](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)** (Apple Silicon) o per Ubuntu ([x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb), [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb)). Per i server e gli altri metodi, vedi [Installazione](#installazione).

## Cosa puoi fare

### Trovare la sessione che ha bisogno di te

- Controlla lo stato di ogni sessione, a cosa sta lavorando, il tempo trascorso, i token e l’uso di CPU, GPU (macOS) e memoria.
- Ricevi una notifica quando una sessione attende la tua autorizzazione o una risposta, non risponde, viene interrotta, lascia processi residui o modifica lo stesso worktree di un’altra sessione. Le notifiche di attesa, quelle di completamento e i suoni si possono attivare e disattivare separatamente.
- Fai clic sul titolo di una sessione per passare allo strumento in cui è in esecuzione. Una sessione CLI già terminata riprende in un nuovo terminale.
- Termina i processi di una sessione bloccata.

### Vedere cosa viene inviato all’agente

![Il contesto di una sessione, diviso in definizioni degli strumenti, file di istruzioni, messaggi e altro, con la dimensione di ogni parte](../images/context.it.webp)

Espandi una sessione per vedere il contesto attuale: definizioni degli strumenti, prompt di sistema, file di istruzioni, riepiloghi e messaggi, con una stima dei token di ogni parte. Puoi anche aprire il testo completo nel tuo editor.

### Vedere con chi comunica

![Il traffico di rete di una sessione, con host, scopo, byte inviati e ricevuti e durata](../images/network.it.webp)

La scheda Rete elenca le richieste a modelli, server MCP, siti web e host raggiunti dai comandi, con i byte inviati e ricevuti e la durata. Puoi esportare l’elenco in un file di log.

### Recuperare spazio su disco

![Lo spazio usato dagli agenti, con le cartelle che hanno creato dalla più grande alla più piccola](../images/storage.it.webp)

Gli agenti lasciano dietro di sé `node_modules`, file di build, worktree e vecchie conversazioni. ShoHerd li trova, ne mostra la dimensione e sposta nel Cestino quelli che scegli. Solo le conversazioni di OpenCode, che non possono finire nel Cestino, vengono eliminate definitivamente, una alla volta e dopo la tua conferma. Per vedere solo ciò che ha creato una sessione, espandila e apri la scheda Spazio.

### Consultare da un terminale, un server o un agente

Quando T3 Code, Claude Code o Codex gira su un VPS, il comando `shoherd` mostra lì le stesse sessioni, contesto, traffico di rete, conversazioni, memoria e spazio occupato. Non serve uno schermo e funziona via SSH.

Gli agenti possono consultare tutto questo tramite MCP. Aggiungi ShoHerd a un agente in Impostazioni > MCP e potrai chiedergli, per esempio, “Quali sessioni aspettano una mia risposta?” o “Cosa ha fatto Codex ieri in questo progetto?”.

Né il comando né MCP possono eliminare qualcosa o terminare un processo.

### Saperlo senza guardare

Mentre un agente lavora, la pecora nella barra dei menu cammina. Più CPU, GPU e memoria usano le sessioni, più va veloce. Puoi descrivere a parole un’icona o un suono di completamento e farli creare a Claude Code, Codex o Antigravity.

L’app e il comando `shoherd` sono disponibili in italiano, inglese, francese, giapponese, coreano, portoghese, spagnolo e cinese (semplificato e tradizionale).

## Strumenti supportati

| Strumento | Sessioni, contesto e rete | Cronologia | Memoria agenti |
|---|---|---|---|
| Claude Code (CLI) | Sì | Sì | Sì |
| Codex (CLI e app ChatGPT) | Sì | Sì | Sì |
| Antigravity (CLI `agy` e app) | Sì | Sì | Non ancora |
| Grok Build (CLI) | Sì, senza definizioni degli strumenti | Sì | Sì |
| OpenCode 2 (CLI) | Sì, senza il prompt di sistema e le definizioni degli strumenti | Sì | Sì |

Le sessioni avviate da T3 Code, cmux, Orca o Herdr sono elencate sotto quell’app, e un clic sul titolo ti porta lì. Le sessioni avviate nell’app desktop di Claude non sono elencate, perché alcune vengono eseguite nel cloud e non lasciano traccia sul tuo computer.

## Installazione

### macOS

Ti serve un Mac con Apple Silicon. Scarica [ShoHerd.dmg](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg), aprilo e trascina ShoHerd nella cartella Applicazioni. ShoHerd ti avvisa quando c’è una nuova versione.

### Linux

Su Ubuntu 24.04 o versioni successive, scarica il `.deb` per [x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb) o [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb) e installalo. Include il comando `shoherd`. ShoHerd ti avvisa quando c’è una nuova versione.

```sh
sudo apt install ./ShoHerd-linux-x64.deb
```

A un server senza schermo basta il comando. La riga seguente lo installa su qualsiasi distribuzione (x64 e arm64).

### Installare con un comando

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoherd/main/install.sh | sh
```

Su macOS e su un desktop Ubuntu installa l’app insieme al comando `shoherd`. Su Ubuntu usa `apt`, quindi chiede la password. Sui server, via SSH e sulle altre distribuzioni Linux installa solo il comando. Eseguilo di nuovo per aggiornare. Se vuoi solo il comando, termina la riga con `| sh -s -- --cli-only`.

### Dove si trovano i dati

ShoHerd trova da solo i dati dei tuoi strumenti, comprese le posizioni impostate con `CLAUDE_CONFIG_DIR` e `CODEX_HOME` e i dati dei server T3 Code e Orca in esecuzione. Per consultare quelli di un server fermo, indica la posizione con `T3CODE_HOME` o `ORCA_USER_DATA_PATH`. Puoi aggiungere altre posizioni e altri account nelle Impostazioni.

### Compilare dal codice sorgente

Ti servono [Rust](https://rustup.rs) 1.92 o successivo, [Node.js](https://nodejs.org) 24 o successivo, [pnpm](https://pnpm.io) e i [prerequisiti di Tauri](https://v2.tauri.app/start/prerequisites/) per il tuo sistema.

```sh
git clone https://github.com/hukusuke1007/shoherd.git
cd shoherd
pnpm install
pnpm build --bundles app                               # macOS
pnpm build --bundles deb                               # Ubuntu
cargo install --locked --path crates/shoherd-cli       # Solo il comando shoherd
```

Su macOS, sposta `target/release/bundle/macos/ShoHerd.app` nella cartella Applicazioni. Su Ubuntu, installa con `apt` il `.deb` in `target/release/bundle/deb`.

### Riga di comando

```sh
shoherd sessions      # Elenca le sessioni
shoherd watch         # Le mostra di continuo
shoherd context <ID>  # Cosa viene inviato all’agente
shoherd network <ID>  # Con chi comunica
shoherd files <ID>    # Cosa ha creato
shoherd history       # Conversazioni salvate (aggiungi un ID per leggerne una)
shoherd memory        # Cosa ricordano gli agenti
shoherd storage       # Quanto spazio occupano
shoherd open <ID>     # Apre la sessione nel suo strumento
shoherd exclude <ID>  # Smette di monitorarla (include per annullare)
shoherd status        # Dove sono stati trovati i dati di ogni strumento
```

Puoi abbreviare gli ID finché restano univoci. Aggiungi `--json` per ottenere JSON e `--help` per vedere le opzioni di ogni comando.

Per gli script, `shoherd context --session-id <ID> --json` stampa le quantità di token e i nomi degli strumenti di una sessione, senza il contenuto della conversazione. [CLI-CONTEXT.md](../../CLI-CONTEXT.md) (in inglese) descrive l’output, gli errori e i limiti.

### MCP

Nell’app, apri Impostazioni > MCP e fai clic su **Aggiungi** accanto a Claude Code, Codex, Antigravity, Grok Build o OpenCode. L’agente può usare ShoHerd dalla prossima sessione che avvii. T3 Code può usarlo tramite gli agenti aggiunti.

Per aggiungerlo a un solo progetto, passa a **Progetto** in alto a destra. Claude Code chiede la tua approvazione la prima volta, e Codex legge le impostazioni di un progetto solo nelle cartelle che consideri attendibili. Apri una riga per vedere il comando eseguito dal suo pulsante. Puoi copiarlo o eseguirlo nel terminale.

Se hai installato solo il comando, aggiungilo tu:

```sh
claude mcp add --scope user shoherd -- ~/.local/bin/shoherd mcp
codex mcp add shoherd -- ~/.local/bin/shoherd mcp
```

Per far consultare un server a un agente del tuo computer, fagli avviare ShoHerd via SSH. Non viene aperta nessuna porta.

```sh
claude mcp add --scope user shoherd-vps -- ssh my-vps .local/bin/shoherd mcp
```

Gli agenti possono leggere le conversazioni degli altri tuoi progetti e strumenti, e ciò che leggono può essere inviato all’azienda che li fornisce. Per dare loro solo dettagli come titoli e dimensioni, disattiva **Condividi il contenuto delle conversazioni** in Impostazioni > MCP.

## Privacy

ShoHerd si limita a leggere i dati dei tuoi strumenti. Li modifica solo quando lo chiedi tu: spostando qualcosa nel Cestino, oppure usando la CLI dello strumento per eliminare una conversazione di OpenCode, accedere, uscire o aggiungere ShoHerd come server MCP. Le chiavi API e i token sono nascosti sullo schermo.

Le tue conversazioni e le tue impostazioni non vengono inviate a nessun server di ShoHerd, perché non ne esistono. ShoHerd si connette all’esterno solo in questi casi:

| Quando | Dove | Cosa viene inviato |
|---|---|---|
| Per mostrare con chi comunica una sessione | Il tuo server DNS | Indirizzi IP e possibili nomi host |
| Per cercare una nuova versione all’avvio e ogni ora, e per scaricarla quando scegli di aggiornare | GitHub | Solo la richiesta del file, nemmeno la tua versione attuale. Puoi disattivare il controllo automatico nelle Impostazioni |
| Per creare un’icona o un suono | Lo strumento che scegli: Claude Code, Codex o Antigravity | La descrizione che scrivi e, quando ritocchi un’icona, la bozza attuale |
| Per accedere o uscire dalle Impostazioni | La CLI dello strumento si connette al suo servizio | Ciò che invia quella CLI |
| Quando un agente aggiunto in Impostazioni > MCP consulta qualcosa | Quell’agente, che può inviarlo all’azienda che lo fornisce | Le sessioni, le conversazioni, la memoria, i registri del traffico e le dimensioni che ha consultato. Nelle Impostazioni puoi escludere il contenuto |

ShoHerd conserva le proprie impostazioni in `~/Library/Application Support/app.product.shoherd` su macOS e in `~/.config/shoherd` su Linux.

## Limiti noti

- Gli strumenti non documentano come salvano i dati, quindi un loro aggiornamento può impedire a una parte di ShoHerd di funzionare finché ShoHerd non viene adeguato.
- OpenCode non registra quando chiede il tuo permesso. ShoHerd mostra una sessione in attesa quando un comando o una modifica a un file non è iniziata dopo qualche secondo. Non può sapere quando una pagina web o un server MCP richiede il permesso.
- OpenCode esegue tutte le sessioni in un unico processo in background, quindi ShoHerd non può terminarle una alla volta.
- I byte inviati e ricevuti sono misurati solo su macOS e solo mentre ShoHerd è aperto.
- Su Linux l’app è stata provata su Ubuntu 26.04 (GNOME, arm64) in una macchina virtuale. Su Ubuntu 24.04 (x64 e arm64) sono stati verificati solo l’installazione e l’avvio. Non è stata provata su computer con GPU né su altri desktop. Sui desktop diversi da GNOME la pecora nella barra dei menu potrebbe restare ferma.

## Contribuire

Esegui `pnpm install` e `pnpm dev` per avviare l’app dal codice sorgente. [CONTRIBUTING.md](../../CONTRIBUTING.md) (in inglese) descrive i controlli da eseguire, la struttura del repository e i documenti di progettazione.

## Licenza

[MIT](../../LICENSE). Le licenze delle librerie usate sono elencate nell’app, in Impostazioni > Informazioni.

ShoHerd è un progetto non ufficiale e non è affiliato ad Anthropic, OpenAI, Google, xAI, OpenCode, T3 Tools, cmux, Herdr o Orca, né approvato da loro. I nomi e i loghi dei prodotti appartengono ai rispettivi proprietari e non sono coperti dalla licenza MIT. Su macOS l’app mostra le icone degli strumenti installati sul tuo computer.

Il nome viene da “herd”, “gregge” in inglese: tiene d’occhio il tuo gregge di agenti.
