<div align="center">

<img src="docs/banner.svg" alt="ABJ - Motor de identidad de juego" width="100%" />

# ABJ

**Motor de identidad de juego y Discord Rich Presence para Windows.**

[![Plataforma](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6?logo=windows&logoColor=white)](#requisitos)
[![Tauri](https://img.shields.io/badge/built%20with-Tauri%202-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-2021-B7410E?logo=rust&logoColor=white)](#stack)
[![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)](#stack)
[![Licencia](https://img.shields.io/badge/license-MIT-8A2BE2)](LICENSE)

[English](README.md) · [Funciones](#funciones) · [Instalación](#instalación) · [Compilar](#compilar-desde-el-código) · [Contribuir](CONTRIBUTING.md)

</div>

ABJ es una aplicación de escritorio independiente para Windows. Sigue un proceso de juego configurable, mantiene un temporizador de sesión real y publica una actividad personalizable de **Discord Rich Presence** por el IPC local de Discord. Nunca modifica archivos de juego, inyecta código, usa bots o tokens de usuario, ni requiere permisos de administrador.

## Capturas

| Panel | Identidad de juego |
| --- | --- |
| ![Panel](docs/screenshots/dashboard.png) | ![Identidad de juego](docs/screenshots/game-identity.png) |

| Discord |
| --- |
| ![Discord](docs/screenshots/discord.png) |

## Funciones

### Motor de identidad de juego
- Una identidad a la vez: identificador, nombre visible, ejecutable asociado, estado de sesión y temporizador.
- Identidad de ejemplo por defecto: **Example Game** (`abj.example`) vigilando `game.exe`. Todo es configurable desde la interfaz.
- Distingue estados que suelen confundirse: ABJ abierto, identidad activada, sesión activa, Discord conectado, Medal disponible y captura disponible.
- Sesiones estables: sin duplicados, sin reiniciar el temporizador en cada comprobación y con sesión nueva limpia si cambia el PID.
- Inicio y fin manuales, más inicio automático opcional cuando aparece el proceso.

### Discord Rich Presence
- IPC real sobre `\\.\pipe\discord-ipc-0` … `discord-ipc-9`.
- Protocolo binario completo: opcode, longitud little-endian, payload JSON, handshake, `READY`, `SET_ACTIVITY`, `CLEAR_ACTIVITY`, `CLOSE`, `PING/PONG`, errores y reconexión automática.
- La conexión solo cuenta como válida tras un handshake verificado. Que `Discord.exe` esté abierto no basta.
- Detalles, estado, imágenes grande/pequeña, tooltips, marca de tiempo y **botón de servidor** con enlace `https://` configurables.
- **Vista previa de actividad**: publica la actividad 15 segundos y la borra, para comprobar visualmente tu Application ID.

### Integraciones y sistema
- **Medal**: detecta instalación y ejecución mediante rutas y el registro de Windows, y abre la captura de escritorio documentada de Medal. Medal no expone registro de juegos personalizados, así que ABJ nunca afirma que Medal reconozca un juego.
- **Test Center** con pruebas reales: detección, disponibilidad de Discord, captura, transporte IPC, handshake, `SET_ACTIVITY`, `CLEAR_ACTIVITY` y reconexión. Los resultados son correcto, error, no disponible o no probado.
- **Bandeja del sistema**: abrir, mostrar estado, activar/desactivar presencia y salir limpiamente.
- **Inicio con Windows** mediante una entrada reversible en `HKCU\...\Run`.
- **Instancia única**, sincronización del inicio automático y cierre limpio.
- **Apariencia**: presets de color de acento o cualquier `#RRGGBB`, y modo de efectos reducidos.
- **Idioma**: Español e English, persistido en AppData.
- **Local-first**: configuración en `%APPDATA%\ABJ\config.json`, logs estructurados, sin telemetría y sin red salvo el IPC de Discord.

## Stack

| Capa | Tecnología |
| --- | --- |
| Backend | Rust, Tauri 2, Tokio |
| Frontend | Svelte 5, TypeScript, Vite |
| Estilos | Tailwind CSS 4 + CSS propio |
| Discord | IPC nativo por named pipes, sin SDK ni bot |
| Detección de procesos | `sysinfo` (solo lectura) |
| Persistencia | JSON en AppData |
| Instalador | Instalador nativo en Rust (por usuario) |

## Cómo funciona

```mermaid
flowchart LR
    UI["Interfaz Svelte 5"] <-->|"Comandos / eventos Tauri"| ENGINE["Motor de identidad de juego"]
    ENGINE --> DETECT["Detector de procesos<br/>solo lectura"]
    ENGINE --> SESSION["Sesión<br/>temporizador, PID, estado"]
    ENGINE --> DISCORD["Cliente IPC Discord<br/>handshake, SET/CLEAR activity"]
    DISCORD --> CLIENT[("Discord de escritorio")]
    ENGINE --> MEDAL["Estado de Medal / captura"]
    CONFIG[("%APPDATA%\\ABJ<br/>config.json")] <--> ENGINE
```

El backend Rust es la fuente de verdad. El frontend solo muestra los estados que recibe por eventos Tauri, de modo que los indicadores reflejan el estado real y no valores optimistas.

## Requisitos

- Windows 10 u 11 (x64)
- WebView2 Runtime (incluido en Windows modernos)
- Para compilar: Node.js 22+, Rust estable (MSVC) y Visual Studio Build Tools con C++ y el Windows SDK

## Instalación

1. Descarga `ABJ-Setup-x.y.z.exe` desde la página de Releases.
2. Ejecútalo. Se instala para el usuario actual en `%LOCALAPPDATA%\Programs\ABJ`, sin permisos de administrador.
3. Abre **ABJ** desde el menú Inicio.

También se publica un `ABJ.exe` portable con cada versión.

## Configurar Discord

1. Crea una aplicación en el [Discord Developer Portal](https://discord.com/developers/applications).
2. Copia su **Application ID** numérico.
3. En ABJ → **Identidad de juego** o **Discord**, pega el ID.
4. Opcional: sube imágenes en *Rich Presence → Art Assets* y usa exactamente las mismas claves en los campos de imagen.
5. Mantén Discord abierto y pulsa **Probar conexión** para verificar el handshake.
6. Pulsa **Vista previa 15 s** para ver la actividad en tu perfil y comprobar que desaparece.
7. Configura el proceso que quieres vigilar e inicia una sesión.

> El nombre de la actividad que se ve en Discord es el nombre de la aplicación en el Developer Portal. Los botones requieren una URL `https://`.

## Medal y captura

La documentación oficial para desarrolladores de Medal solo expone **eventos de auto-clipping para juegos reclamados en su Developer Portal**. No documenta una API para registrar juegos personalizados ni para reconocer aplicaciones auxiliares. ABJ, por tanto, detecta Medal, muestra su estado real y puede abrir su captura de escritorio documentada (`medal://library?captureSource=desktop`). Nunca inyecta en Medal, modifica sus archivos ni suplanta un proceso de juego.

## Datos y logs

- Configuración: `%APPDATA%\ABJ\config.json`
- Logs: `%APPDATA%\ABJ\logs\abj-presence-AAAA-MM-DD.log`

La configuración nunca guarda tokens ni contraseñas de Discord.

## Compilar desde el código

```powershell
npm install
npm run check
npm run build
cd src-tauri
cargo test
cargo build --release --features custom-protocol
```

> La feature `custom-protocol` es obligatoria en producción. Sin ella, Tauri carga el servidor de desarrollo en `localhost:1420` en lugar del frontend empaquetado.

El instalador nativo es un crate Rust aparte:

```powershell
cd installer
cargo build --release
```

O compila todo (checks, pruebas, binario release, instalador y ZIP portable) con un solo comando:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

## Estructura del proyecto

```text
abj-presence/
├─ src/                          # Svelte 5 + TypeScript
│  ├─ components/                # TitleBar, Sidebar, Icon, Logo, Toggle, LogsDrawer, ToastHost
│  ├─ lib/                       # API Tauri, store reactivo, i18n, tipos, formato
│  └─ views/                     # Dashboard, Game Identity, Discord, Detection, Test Center, Settings, About
├─ src-tauri/
│  ├─ src/
│  │  ├─ config.rs               # Persistencia validada y migración
│  │  ├─ detection.rs            # Detección de procesos de solo lectura
│  │  ├─ game_identity/          # identity.rs, session.rs, capture.rs
│  │  ├─ discord/                # frame.rs, ipc.rs, activity.rs
│  │  ├─ engine.rs               # Supervisor de identidad, sesión y presencia
│  │  ├─ autostart.rs            # Entrada HKCU Run
│  │  ├─ logging.rs              # Logs en archivo y en memoria
│  │  ├─ tray.rs                 # Bandeja del sistema
│  │  ├─ commands.rs             # Comandos Tauri validados
│  │  └─ state.rs                # Estado compartido
│  ├─ capabilities/default.json  # Permisos mínimos de ventana
│  └─ tauri.conf.json
├─ installer/                    # Instalador y desinstalador nativos en Rust
├─ docs/                         # Banner y capturas
├─ scripts/                      # Iconos, build de release, script NSIS opcional
└─ README.md
```

## Seguridad y privacidad

- Detección de procesos de solo lectura; sin handles de escritura a procesos de juego.
- Sin inyección, sin modificar archivos de juego, sin bots ni tokens de usuario.
- Comandos Tauri validados y Content Security Policy estricta.
- Permisos de ventana mínimos en `capabilities/default.json`.
- Ejecución por usuario sin elevación.
- Sin telemetría: el único IPC es el pipe local de Discord.

Reporta vulnerabilidades según [SECURITY.md](SECURITY.md).

## Limitaciones

- Solo Windows.
- El usuario debe aportar su propio Application ID y assets de Discord.
- La presencia requiere que Discord esté abierto y acepte el handshake IPC.
- Medal no expone registro de juegos personalizados ni API para apps auxiliares; ABJ no puede hacer que Medal reconozca un juego ni verificar que la grabación esté activa.
- El texto estático de la interfaz está traducido; algunos estados dinámicos del backend y entradas de log siguen en inglés.
- Las compilaciones no están firmadas, por lo que SmartScreen puede avisar la primera vez.
- Las pruebas automáticas cubren framing, sesiones, temporizadores, identidades, persistencia y construcción de actividad. Las pruebas end-to-end con Discord o Medal requieren esas aplicaciones y están disponibles en Test Center.

## Contribuir

Las contribuciones son bienvenidas. Lee [CONTRIBUTING.md](CONTRIBUTING.md) y abre un issue antes de cambios grandes.

## Licencia

MIT © 2026 ABJ. Consulta [LICENSE](LICENSE).
