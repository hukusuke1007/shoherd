<p align="center"><img src="../../apps/desktop/app-icon.svg" width="120" alt=""></p>

<h1 align="center">ShoHerd</h1>

<p align="center">Tus agentes están ocupados. ¿Sabes qué están haciendo?</p>

<p align="center"><a href="https://shoherd.pages.dev/es/"><b>shoherd.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoherd/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoherd?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoherd/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoherd/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#instalación"><img src="https://img.shields.io/badge/macOS-supported-blue" alt="macOS: supported"></a>
  <a href="#instalación"><img src="https://img.shields.io/badge/Linux-supported-blue" alt="Linux: supported"></a>
</p>

<p align="center">
  <a href="#herramientas-compatibles"><img src="https://img.shields.io/badge/Claude_Code-supported-blueviolet" alt="Claude Code: supported"></a>
  <a href="#herramientas-compatibles"><img src="https://img.shields.io/badge/Codex-supported-blueviolet" alt="Codex: supported"></a>
  <a href="#herramientas-compatibles"><img src="https://img.shields.io/badge/Antigravity-supported-blueviolet" alt="Antigravity: supported"></a>
  <a href="#herramientas-compatibles"><img src="https://img.shields.io/badge/Grok_Build-supported-blueviolet" alt="Grok Build: supported"></a>
  <a href="#herramientas-compatibles"><img src="https://img.shields.io/badge/OpenCode-supported-blueviolet" alt="OpenCode: supported"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  Español |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## ¿Qué es ShoHerd?

**Pon a trabajar a varios agentes a la vez y enseguida perderás la cuenta de quién hace qué.**

¿Está avanzando o se ha quedado atascado? ¿Qué ha leído y a qué se ha conectado? ¿De dónde ha salido esta carpeta?

ShoHerd vuelve a hacer visible el trabajo que delegas en los agentes.

- **Trabajo:** qué está haciendo cada sesión ahora mismo y cuál te necesita
- **Contexto:** qué ha cargado y en qué se van los tokens
- **Red:** con qué se comunica y cuántos datos intercambia
- **Conversaciones y memoria:** qué registra y qué recuerda
- **Archivos:** qué crea y cuánto espacio ocupa

Funciona con Claude Code, Codex, Antigravity, Grok y OpenCode. No tienes que cambiar tu forma de usarlos, y ShoHerd nunca envía tus conversaciones a ningún sitio.

<p align="center"><img src="../images/sessions.es.webp" alt="Lista de sesiones de ShoHerd con su estado, el tiempo transcurrido y un aviso de conflicto"></p>

Es una app de escritorio para macOS y Linux que permanece en la barra de menús. Con el comando `shoherd` y su servidor MCP, tú y tus agentes podéis consultar la misma información incluso en un servidor sin pantalla. Todo se ejecuta en tu equipo. No necesitas una cuenta y no hay telemetría.

**[Descargar para macOS](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg)** (Apple Silicon) o para Ubuntu ([x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb), [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb)). Para servidores y otras formas de instalarlo, consulta [Instalación](#instalación).

## Qué puedes hacer

### Encontrar la sesión que te necesita

- Consulta el estado de cada sesión, en qué está trabajando, el tiempo transcurrido, los tokens y el uso de CPU, GPU (macOS) y memoria.
- Recibe un aviso cuando una sesión espera tu permiso o tu respuesta, no responde, se interrumpe, deja procesos residuales o modifica el mismo worktree que otra sesión. Los avisos de espera, los de finalización y los sonidos se pueden activar y desactivar por separado.
- Haz clic en el título de una sesión para ir a la herramienta donde se ejecuta. Una sesión de CLI que ya terminó se reanuda en un terminal nuevo.
- Finaliza los procesos de una sesión atascada.

### Ver qué se le envía al agente

![El contexto de una sesión, dividido en definiciones de herramientas, archivos de instrucciones, mensajes y más, con el tamaño de cada parte](../images/context.es.webp)

Despliega una sesión para ver su contexto actual: las definiciones de herramientas, el prompt del sistema, los archivos de instrucciones, los resúmenes y los mensajes, con una estimación de los tokens que ocupa cada parte. También puedes abrir el texto completo en tu editor.

### Ver con quién se comunica

![El tráfico de red de una sesión, con el host, el propósito, los bytes enviados y recibidos y la duración](../images/network.es.webp)

La pestaña Red muestra las solicitudes a modelos, servidores MCP, sitios web y hosts a los que acceden los comandos, con los bytes enviados y recibidos y la duración. Puedes exportar la lista a un archivo de registro.

### Recuperar espacio en disco

![El almacenamiento que usan los agentes, con las carpetas que crearon ordenadas de mayor a menor](../images/storage.es.webp)

Los agentes dejan atrás `node_modules`, resultados de compilación, worktrees y conversaciones antiguas. ShoHerd los encuentra, muestra su tamaño y mueve a la papelera los que elijas. Solo las conversaciones de OpenCode, que no pueden ir a la papelera, se eliminan de forma permanente, una a una y tras tu confirmación. Para ver solo lo que creó una sesión, despliégala y abre su pestaña Almacenamiento.

### Consultar desde un terminal, un servidor o un agente

Si ejecutas T3 Code, Claude Code o Codex en un VPS, el comando `shoherd` muestra allí las mismas sesiones, contexto, tráfico de red, conversaciones, memoria y almacenamiento. No necesita pantalla y funciona por SSH.

Los agentes pueden consultarlo por MCP. Añade ShoHerd a un agente en Ajustes > MCP y podrás preguntarle cosas como «¿Qué sesiones esperan mi respuesta?» o «¿Qué hizo Codex ayer en este proyecto?».

Ni el comando ni MCP pueden eliminar nada ni terminar procesos.

### Saberlo sin mirar

Mientras un agente trabaja, la oveja de la barra de menús camina. Cuanta más CPU, GPU y memoria usan las sesiones, más rápido va. Puedes describir con palabras un icono o un sonido de finalización y pedir a Claude Code, Codex o Antigravity que lo cree.

La app y el comando `shoherd` están disponibles en español, inglés, francés, italiano, japonés, coreano, portugués y chino (simplificado y tradicional).

## Herramientas compatibles

| Herramienta | Sesiones, contexto y red | Historial | Memoria de agentes |
|---|---|---|---|
| Claude Code (CLI) | Sí | Sí | Sí |
| Codex (CLI y la app ChatGPT) | Sí | Sí | Sí |
| Antigravity (CLI `agy` y app) | Sí | Sí | Aún no |
| Grok Build (CLI) | Sí, sin definiciones de herramientas | Sí | Sí |
| OpenCode 2 (CLI) | Sí, sin el prompt del sistema ni las definiciones de herramientas | Sí | Sí |

Las sesiones iniciadas desde T3 Code, cmux, Orca o Herdr aparecen bajo esa app, y al hacer clic en el título se abre allí. Las sesiones iniciadas en la app de escritorio de Claude no aparecen, porque algunas se ejecutan en la nube y no dejan ningún registro en tu equipo.

## Instalación

### macOS

Necesitas un Mac con Apple Silicon. Descarga [ShoHerd.dmg](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd.dmg), ábrelo y arrastra ShoHerd a la carpeta Aplicaciones. ShoHerd te avisa cuando hay una versión nueva.

### Linux

En Ubuntu 24.04 o posterior, descarga el `.deb` para [x64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-x64.deb) o [arm64](https://github.com/hukusuke1007/shoherd/releases/latest/download/ShoHerd-linux-arm64.deb) e instálalo. Incluye el comando `shoherd`. ShoHerd te avisa cuando hay una versión nueva.

```sh
sudo apt install ./ShoHerd-linux-x64.deb
```

Un servidor sin pantalla solo necesita el comando. La línea siguiente lo instala en cualquier distribución (x64 y arm64).

### Instalar con un comando

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoherd/main/install.sh | sh
```

En macOS y en un escritorio Ubuntu, instala la app junto con el comando `shoherd`. En Ubuntu usa `apt`, así que pide tu contraseña. En servidores, por SSH y en otras distribuciones de Linux, instala solo el comando. Ejecútalo de nuevo para actualizar. Si solo quieres el comando, termina la línea con `| sh -s -- --cli-only`.

### Dónde se buscan los datos

ShoHerd encuentra por sí solo los datos de tus herramientas, incluidas las ubicaciones definidas con `CLAUDE_CONFIG_DIR` y `CODEX_HOME`, y los datos de los servidores de T3 Code y Orca que estén en marcha. Para consultar los de un servidor detenido, indica la ubicación con `T3CODE_HOME` u `ORCA_USER_DATA_PATH`. Puedes añadir otras ubicaciones y cuentas en Ajustes.

### Compilar desde el código fuente

Necesitas [Rust](https://rustup.rs) 1.92 o posterior, [Node.js](https://nodejs.org) 24 o posterior, [pnpm](https://pnpm.io) y los [requisitos previos de Tauri](https://v2.tauri.app/start/prerequisites/) para tu sistema.

```sh
git clone https://github.com/hukusuke1007/shoherd.git
cd shoherd
pnpm install
pnpm build --bundles app                               # macOS
pnpm build --bundles deb                               # Ubuntu
cargo install --locked --path crates/shoherd-cli       # Solo el comando shoherd
```

En macOS, mueve `target/release/bundle/macos/ShoHerd.app` a la carpeta Aplicaciones. En Ubuntu, instala con `apt` el `.deb` de `target/release/bundle/deb`.

### Línea de comandos

```sh
shoherd sessions      # Lista tus sesiones
shoherd watch         # Las muestra continuamente
shoherd context <ID>  # Qué se le envía al agente
shoherd network <ID>  # Con quién se comunica
shoherd files <ID>    # Qué ha creado
shoherd history       # Conversaciones guardadas (añade un ID para leer una)
shoherd memory        # Qué recuerdan los agentes
shoherd storage       # Cuánto espacio ocupan
shoherd open <ID>     # Abre la sesión en su herramienta
shoherd exclude <ID>  # Deja de vigilarla (se deshace con include)
shoherd status        # Dónde se encontraron los datos de cada herramienta
```

Puedes acortar los ID mientras sigan siendo únicos. Añade `--json` para obtener JSON y `--help` para ver las opciones de cada comando.

Para scripts, `shoherd context --session-id <ID> --json` imprime las cantidades de tokens y los nombres de las herramientas de una sesión, sin el contenido de la conversación. [CLI-CONTEXT.md](../../CLI-CONTEXT.md) (en inglés) describe la salida, los errores y los límites.

### MCP

En la app, abre Ajustes > MCP y pulsa **Añadir** junto a Claude Code, Codex, Antigravity, Grok Build u OpenCode. El agente podrá usar ShoHerd desde la próxima sesión que inicies. T3 Code puede usarlo a través de los agentes añadidos.

Para añadirlo a un solo proyecto, cambia a **Proyecto** arriba a la derecha. Claude Code te pide permiso la primera vez, y Codex solo lee los ajustes de un proyecto en las carpetas en las que confías. Abre una fila para ver el comando que ejecuta su botón. Puedes copiarlo o ejecutarlo en tu terminal.

Si instalaste solo el comando, añádelo tú:

```sh
claude mcp add --scope user shoherd -- ~/.local/bin/shoherd mcp
codex mcp add shoherd -- ~/.local/bin/shoherd mcp
```

Para que un agente de tu equipo consulte un servidor, haz que inicie ShoHerd por SSH. No se abre ningún puerto.

```sh
claude mcp add --scope user shoherd-vps -- ssh my-vps .local/bin/shoherd mcp
```

Los agentes pueden leer conversaciones de tus otros proyectos y herramientas, y lo que lean puede enviarse a la empresa que los ofrece. Para darles solo datos como títulos y tamaños, desactiva **Compartir el contenido de las conversaciones** en Ajustes > MCP.

## Privacidad

ShoHerd solo lee los datos de tus herramientas. Los cambia únicamente cuando tú lo pides: al mover algo a la papelera, o al usar la CLI de la propia herramienta para eliminar una conversación de OpenCode, iniciar sesión, cerrarla o añadir ShoHerd como servidor MCP. Las claves de API y los tokens se ocultan en pantalla.

Tus conversaciones y ajustes no se envían a ningún servidor de ShoHerd, porque no existe ninguno. ShoHerd se conecta al exterior solo en estos casos:

| Cuándo | A dónde | Qué se envía |
|---|---|---|
| Al mostrar con quién se comunica una sesión | Tu servidor DNS | Direcciones IP y posibles nombres de host |
| Al buscar una versión nueva al iniciar y cada hora, y al descargarla cuando decides actualizar | GitHub | Solo la solicitud del archivo, ni siquiera tu versión actual. Puedes desactivar la comprobación automática en Ajustes |
| Al crear un icono o un sonido | La herramienta que elijas: Claude Code, Codex o Antigravity | La descripción que escribes y, al retocar un icono, el borrador actual |
| Al iniciar o cerrar sesión desde Ajustes | La CLI de la herramienta se conecta a su servicio | Lo que envíe esa CLI |
| Cuando un agente añadido en Ajustes > MCP consulta algo | Ese agente, que puede enviarlo a la empresa que lo ofrece | Las sesiones, conversaciones, memoria, registros de tráfico y tamaños que haya consultado. En Ajustes puedes excluir el contenido |

ShoHerd guarda sus propios ajustes en `~/Library/Application Support/app.product.shoherd` en macOS y en `~/.config/shoherd` en Linux.

## Limitaciones conocidas

- Las herramientas no documentan cómo guardan sus datos, así que una actualización puede hacer que una parte de ShoHerd deje de funcionar hasta que se adapte.
- OpenCode no registra cuándo pide tu permiso. ShoHerd muestra una sesión como en espera cuando un comando o un cambio de archivo no ha empezado tras unos segundos. No puede saber cuándo una página web o un servidor MCP necesita permiso.
- OpenCode ejecuta todas sus sesiones en un solo proceso en segundo plano, así que ShoHerd no puede terminarlas una por una.
- Los bytes enviados y recibidos se miden solo en macOS y solo mientras ShoHerd está abierto.
- En Linux, la app se ha probado en Ubuntu 26.04 (GNOME, arm64) en una máquina virtual. En Ubuntu 24.04 (x64 y arm64) solo se ha comprobado que se instala y se inicia. No se ha probado en equipos con GPU ni en otros escritorios. En escritorios distintos de GNOME, la oveja de la barra de menús puede quedarse quieta.

## Contribuir

Ejecuta `pnpm install` y `pnpm dev` para iniciar la app desde el código fuente. [CONTRIBUTING.md](../../CONTRIBUTING.md) (en inglés) explica las comprobaciones que hay que ejecutar, la estructura del repositorio y los documentos de diseño.

## Licencia

[MIT](../../LICENSE). Las licencias de las bibliotecas que usa se pueden consultar en la app, en Ajustes > Acerca de.

ShoHerd es un proyecto no oficial y no está afiliado a Anthropic, OpenAI, Google, xAI, OpenCode, T3 Tools, cmux, Herdr ni Orca, ni cuenta con su respaldo. Los nombres y logotipos de los productos pertenecen a sus propietarios y no están cubiertos por la licencia MIT. En macOS, la app muestra los iconos de las herramientas instaladas en tu equipo.

El nombre viene de «herd», «rebaño» en inglés: mantiene a la vista tu rebaño de agentes.
