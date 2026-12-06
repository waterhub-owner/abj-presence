# ABJ

**ABJ** is an independent Windows desktop companion with a **Game Identity Engine**: it tracks a configurable game process, keeps a real session timer, and publishes a customizable **Discord Rich Presence** activity over Discord's local IPC.

It does not modify game files, inject DLLs, use bots or user tokens, or require administrator rights.

[Español](README.es.md) · [License](LICENSE)

## Features

- **Game Identity Engine** (`darner.gta6` by default): identity name, associated process, session state, timer, integrations and errors.
- **Grand Theft Auto VI** as the initial identity, with `game_scarlett_master.exe` as the default monitored process (fully configurable).
- **Real process detection** by exact executable name, with PID and stable sessions (no duplicates, no timer resets on every poll).
- **Discord Rich Presence** over named pipes `\\.\pipe\discord-ipc-0` … `discord-ipc-9`.
- Complete binary protocol: opcode, little-endian length, JSON payload, handshake, `READY`, `SET_ACTIVITY`, `CLEAR_ACTIVITY`, `CLOSE`, `PING/PONG`, error handling and automatic reconnection.
- The connection is only considered valid after a **verified handshake**; a running `Discord.exe` is not enough.
- **Server button**: a configurable `https://` link and label shown as a Discord activity button.
- **Activity preview**: publishes the configured activity to Discord for 15 seconds and clears it.
- **Medal integration** using legitimate mechanisms only: process and installation detection, real status, and launching Medal's documented desktop capture. Medal does not expose custom-game registration, so ABJ never claims Medal recognizes a game.
- **Test Center** with real probes: detection, Discord availability, capture, IPC transport, handshake, `SET_ACTIVITY`, `CLEAR_ACTIVITY` and reconnection. Results are classified as passed, failed, unavailable or not tested.
- **Customizable appearance**: accent color presets or any `#RRGGBB` color, reduced-effects mode.
- **Interface language**: English and Spanish, persisted in AppData.
- **System tray**: open, show status, toggle presence and quit cleanly.
- **Start with Windows** through a reversible `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entry.
- **Persistent configuration** in `%APPDATA%\ABJ\config.json` and structured local logs.
- **Native per-user installer** written in Rust: shortcuts, uninstall registry entry and uninstaller. No administrator rights required.

## Stack

| Layer | Technology |
| --- | --- |
| Backend | Rust, Tauri 2 |
| Frontend | Svelte 5, TypeScript, Vite |
| Styling | Tailwind CSS 4 + custom CSS |
| IPC | Tokio named pipes (Windows) |
| Process detection | `sysinfo` |
| Persistence | JSON in AppData |
| Installer | Native Rust installer (per-user) |

## Requirements

- Windows 10/11 x64
- WebView2 Runtime (included in modern Windows)
- To build: Node.js 22+, stable Rust (MSVC) and Visual Studio Build Tools with C++ and the Windows SDK

## Installation

Download the latest `ABJ-Setup-x.y.z.exe` from the Releases page, run it, and open **ABJ** from the Start Menu. The installer runs as the current user and can be removed from Windows Settings or the Start Menu.

A portable `ABJ.exe` is also published with each release.

## Configure Discord

1. Create an application in the [Discord Developer Portal](https://discord.com/developers/applications).
2. Copy its numeric **Application ID**.
3. Open ABJ → **Game Identity** or **Discord** and paste the ID.
4. Optional: upload images under *Rich Presence → Art Assets* and use the exact same keys in the image fields.
5. Keep Discord open and press **Test connection**.
6. Start a session or let the engine start it when the configured process appears.

> The activity name shown in Discord comes from the application name in the Developer Portal. Buttons require an `https://` URL.

## Medal and capture

Medal's official developer documentation only exposes **auto-clipping events for games claimed in its Developer Portal**. It does not document an API to register custom games or to recognize helper applications. ABJ therefore:

- detects whether Medal is installed and running;
- reports that state honestly in the UI;
- can open Medal's documented desktop capture (`medal://library?captureSource=desktop`);
- never injects into Medal, modifies its files, or impersonates a game process.

Desktop or window capture through Medal remains a manual Medal operation.

## Development

```powershell
npm install
npm run check
npm run build
npm run tauri dev
```

## Build and test

```powershell
npm run check
npm run build
cd src-tauri
cargo test
cargo build --release --features custom-protocol
```

> `custom-protocol` is required for production builds. Without it, Tauri loads the development server at `localhost:1420` instead of the bundled frontend.

The native installer is a separate Rust crate:

```powershell
cd installer
cargo build --release
```

A one-command release script (frontend check, Vite build, Rust tests, release binary, installer and portable ZIP) is available:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

## Architecture

```text
abj-presence/
├─ src/                          # Svelte 5 + TypeScript
│  ├─ components/                # TitleBar, Sidebar, Icon, Logo, Toggle, LogsDrawer, ToastHost
│  ├─ lib/                       # Tauri API, reactive store, i18n, types, formatting
│  └─ views/                     # Dashboard, Game Identity, Discord, Detection, Test Center, Settings, About
├─ src-tauri/
│  ├─ src/
│  │  ├─ config.rs               # Validated persistence and legacy migration
│  │  ├─ detection.rs            # Read-only process detection
│  │  ├─ game_identity/          # identity.rs, session.rs, capture.rs
│  │  ├─ discord/                # frame.rs, ipc.rs, activity.rs
│  │  ├─ engine.rs               # Identity, session and presence supervisor
│  │  ├─ autostart.rs            # HKCU Run entry
│  │  ├─ logging.rs              # File + in-memory logs
│  │  ├─ tray.rs                 # System tray
│  │  ├─ commands.rs             # Validated Tauri commands
│  │  └─ state.rs                # Shared runtime state
│  ├─ capabilities/default.json  # Minimum window permissions
│  └─ tauri.conf.json
├─ installer/                    # Native Rust installer and uninstaller payload
├─ scripts/                      # Icon generation, release build, optional NSIS script
└─ README.md
```

## Data and logs

- Configuration: `%APPDATA%\ABJ\config.json`
- Logs: `%APPDATA%\ABJ\logs\abj-presence-YYYY-MM-DD.log`

The configuration never stores Discord tokens.

## Security

- Read-only process detection; no write handles to game processes.
- No injection, no game file modification, no bots and no user tokens.
- Validated Tauri commands and a strict Content Security Policy.
- Minimal window permissions in `capabilities/default.json`.
- The application and installer run per-user without elevation.

Please report vulnerabilities according to [SECURITY.md](SECURITY.md).

## Limitations

- Windows only.
- The user must provide their own Discord Application ID and art assets.
- Discord presence requires Discord to be running and to accept the IPC handshake.
- Medal does not expose custom-game registration or a helper-app API; ABJ cannot make Medal recognize a game or verify that recording is active.
- The interface is fully translated for static UI text; some dynamic backend status details and log entries remain in English.
- Builds are unsigned, so Windows SmartScreen may warn on first launch.
- Automated tests cover framing, sessions, timers, identities, persistence and activity construction. End-to-end Discord or Medal tests require those applications and are available from the Test Center.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Please open an issue before large changes.

## License

MIT © 2026 ABJ. See [LICENSE](LICENSE).
