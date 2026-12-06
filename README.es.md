# ABJ

Aplicación de escritorio independiente para Windows con **Game Identity Engine**: identifica una sesión de juego configurable y publica una actividad personalizable de **Discord Rich Presence** mediante el canal IPC local de Discord.

No modifica archivos del juego, no inyecta DLL, no usa bots, no usa tokens de usuario y no requiere permisos de administrador para funcionar.

## Funcionalidades

- **Game Identity Engine** independiente: identidad configurable (`abj.gta6`), nombre visible, proceso asociado, estado, sesión, temporizador, integraciones y errores.
- Identidad inicial: **Grand Theft Auto VI**, proceso **`game_scarlett_master.exe`**, activación configurable y arranque automático de sesión.
- Estados diferenciados: ABJ abierto, identidad activada, sesión iniciada, Discord conectado, Medal compatible y captura disponible.
- Detección exclusiva del proceso configurado por nombre exacto, con PID y sesión estable (sin duplicados).
- Discord Rich Presence mediante named pipes `\\.\pipe\discord-ipc-0` … `discord-ipc-9`.
- Protocolo binario completo: opcode, longitud little-endian, payload JSON, handshake, `READY`, `SET_ACTIVITY`, `CLEAR_ACTIVITY`, `CLOSE`, `PING/PONG`, errores y reconexión.
- La conexión solo se considera válida después de un handshake verificado; no basta con que `Discord.exe` exista.
- **Botón de servidor en Discord**: enlace configurable (`https://…`) y etiqueta que aparecen como botón al pulsar la actividad, para llevar al servidor del juego.
- **Preview de actividad**: publica la actividad configurada en Discord durante 15 segundos y la limpia, para comprobar visualmente que el Application ID funciona sin iniciar una sesión de juego.
- Integración con Medal limitada a mecanismos legítimos: detección del proceso y de la instalación (incluido el registro de Windows), estado real y apertura del modo de captura de escritorio documentado (`medal://library?captureSource=desktop`). Sin inyección, sin manipulación de archivos internos y sin suplantación de procesos.
- Interfaz Svelte 5 con estética synthwave: Dashboard, Game Identity, Discord, Detection, Test Center, Settings y About.
- Tema personalizable: color de acento con presets o selector libre (`#RRGGBB`), efectos reducidos y persistencia en AppData.
- Bandeja del sistema con abrir, mostrar estado, activar/desactivar presencia y salir limpiamente.
- Inicio con Windows reversible mediante `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- Configuración persistente y logs locales con fecha, nivel, componente y mensaje.
- Test Center con pruebas reales de detección, Discord, captura, IPC, handshake, `SET_ACTIVITY`, `CLEAR_ACTIVITY` y reconexión.

## Stack

| Capa | Tecnología |
| --- | --- |
| Backend | Rust, Tauri 2 |
| Frontend | Svelte 5, TypeScript, Vite |
| Estilos | Tailwind CSS 4 + CSS propio |
| IPC | Tokio named pipes en Windows |
| Detección | `sysinfo` |
| Persistencia | JSON en AppData |
| Instalador | Instalador nativo en Rust (usuario actual, sin administrador) |

## Requisitos

- Windows 10/11 x64.
- WebView2 Runtime (incluido en Windows modernos).
- Para compilar: Node.js 22+, Rust estable (MSVC) y Visual Studio Build Tools con C++ y Windows SDK.

## Instalación para el usuario

1. Ejecuta `ABJ-Setup-1.0.0.exe`.
2. El instalador copia la aplicación a `%LOCALAPPDATA%\Programs\ABJ`.
3. Abre ABJ desde el menú Inicio.

También puede ejecutarse el binario portable `ABJ.exe` directamente.

## Configurar Discord

1. Crea una aplicación en el [Discord Developer Portal](https://discord.com/developers/applications).
2. Copia el **Application ID** numérico.
3. En ABJ → **Game Identity** o **Discord**, pega el Application ID.
4. Opcional: sube imágenes en *Rich Presence → Art Assets* y usa exactamente las mismas claves en los campos de imagen.
5. Mantén Discord abierto y pulsa **Test connection**.
6. Inicia la sesión desde Game Identity; ABJ publicará la actividad mientras la sesión esté activa.

> El nombre visible de la actividad en Discord corresponde al nombre de la aplicación creada en el Developer Portal.

## Datos y logs

- Configuración: `%APPDATA%\ABJ\config.json`
- Logs: `%APPDATA%\ABJ\logs\abj-presence-AAAA-MM-DD.log`

La configuración nunca contiene tokens de Discord.

## Desarrollo

```powershell
npm install
npm run check
npm run build
npm run tauri dev
```

## Compilar y probar

```powershell
npm run check
npm run build
cd src-tauri
cargo test
cargo build --release --features custom-protocol
```

> La feature `custom-protocol` es obligatoria para producción: sin ella Tauri intenta cargar el servidor de desarrollo en `localhost:1420` en lugar del frontend empaquetado.

Para generar el ejecutable y el instalador con un solo comando:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

El script compila Vite, ejecuta las pruebas Rust, genera el binario release, construye el instalador nativo en Rust y crea el ZIP portable.

## Arquitectura

```text
abj-presence/
├─ src/                         # Svelte 5 + TypeScript
│  ├─ components/               # TitleBar, Sidebar, Icon, Toggle, LogsDrawer, ToastHost
│  ├─ lib/                      # API Tauri, store reactivo, tipos, formato
│  └─ views/                    # Dashboard, Game Identity, Discord, Detection, Test Center, Settings, About
├─ src-tauri/
│  ├─ src/
│  │  ├─ config.rs              # Validación y persistencia
│  │  ├─ detection.rs           # Detección de procesos
│  │  ├─ game_identity/         # identity.rs, session.rs, capture.rs
│  │  ├─ discord/               # frame.rs, ipc.rs, activity.rs
│  │  ├─ engine.rs              # Supervisor de identidad, sesión y presencia
│  │  ├─ autostart.rs           # HKCU Run
│  │  ├─ logging.rs             # Logs en archivo + buffer
│  │  ├─ tray.rs                # Bandeja del sistema
│  │  ├─ commands.rs            # Comandos Tauri validados
│  │  └─ state.rs               # Estado compartido
│  ├─ capabilities/default.json # Permisos mínimos
│  └─ tauri.conf.json
├─ installer/                    # Instalador nativo (Rust): accesos directos, registro y desinstalador
├─ scripts/
│  ├─ generate-icons.ps1
│  ├─ build-release.ps1
│  └─ installer.nsi             # Alternativa NSIS opcional
└─ README.md
```

## Seguridad

- Detección de procesos de solo lectura; nunca se abren handles de escritura al juego.
- Sin inyección, sin modificación de archivos del juego, sin bots ni tokens.
- Comandos Tauri con validación de entrada y CSP estricta.
- Permisos de ventana mínimos en `capabilities/default.json`.
- El instalador y la aplicación se ejecutan por usuario, sin elevación.

## Limitaciones conocidas

- Solo Windows.
- Requiere que el usuario configure su propio Application ID y assets.
- La actividad de Discord depende de que Discord esté abierto y acepte el handshake.
- **Medal no expone una API pública para registrar juegos personalizados ni para reconocer aplicaciones auxiliares.** ABJ detecta si Medal está instalado/en ejecución y puede abrir su captura de escritorio documentada, pero no puede hacer que Medal reconozca ABJ como GTA VI ni verificar que la grabación está funcionando.
- Las pruebas automáticas del protocolo cubren framing, sesión, temporizador, identidad, persistencia y construcción de actividad; las pruebas de extremo a extremo con Discord o Medal requieren esas aplicaciones instaladas y se ofrecen desde Test Center.

## Licencia

MIT © 2026 ABJ.
