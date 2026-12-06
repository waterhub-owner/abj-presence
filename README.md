<div align="center">

<img src="docs/banner.svg" alt="ABJ - Game Identity Engine" width="100%" />

# ABJ

**Game Identity Engine and Discord Rich Presence for Windows.**

[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6?logo=windows&logoColor=white)](#requirements)
[![Tauri](https://img.shields.io/badge/built%20with-Tauri%202-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-2021-B7410E?logo=rust&logoColor=white)](#stack)
[![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)](#stack)
[![License](https://img.shields.io/badge/license-MIT-8A2BE2)](LICENSE)

[Español](README.es.md) · [Features](#features) · [Install](#installation) · [Build](#build-from-source) · [Contributing](CONTRIBUTING.md)

</div>

ABJ is an independent Windows desktop companion. It tracks a configurable game process, keeps a real session timer, and publishes a customizable **Discord Rich Presence** activity over Discord's local IPC. It never modifies game files, injects code, uses bots or user tokens, or requires administrator rights.

## Screenshots

| Dashboard | Game Identity |
| --- | --- |
| ![Dashboard](docs/screenshots/dashboard.png) | ![Game Identity](docs/screenshots/game-identity.png) |

| Discord |
| --- |
| ![Discord](docs/screenshots/discord.png) |

## Features

### Game Identity Engine
- One identity at a time: identifier, display name, associated executable, session state and timer.
- Default example identity: **Example Game** (`abj.example`) monitoring `game.exe`. Everything is configurable from the UI.
- Separates what is often confused: ABJ running, identity enabled, session active, Discord connected, Medal available and capture available.
- Stable sessions: no duplicates, no timer resets on every poll, PID changes start a clean new session.
- Manual start/end plus optional automatic start when the process appears.

### Discord Rich Presence
- Real IPC over `\\.\pipe\discord-ipc-0` … `discord-ipc-9`.
- Full binary protocol: opcode, little-endian length, JSON payload, handshake, `READY`, `SET_ACTIVITY`, `CLEAR_ACTIVITY`, `CLOSE`, `PING/PONG`, errors and automatic reconnection.
- A connection only counts as valid after a verified handshake. A running `Discord.exe` is not enough.
- Configurable details, state, large and small art keys, tooltips, elapsed timestamp and a **server button** with an `https://` link.
- **Activity preview**: publishes the configured activity for 15 seconds and clears it, so you can verify your Application ID visually.

### Integrations and system
- **Medal**: detects installation and running state through paths and the Windows registry, and opens Medal's documented desktop capture. Medal does not expose custom-game registration, so ABJ never claims Medal recognizes a game.
- **Test Center** with real probes: detection, Discord availability, capture, IPC transport, handshake, `SET_ACTIVITY`, `CLEAR_ACTIVITY` and reconnection. Results are passed, failed, unavailable or not tested.
- **System tray**: open, show status, toggle presence and quit cleanly.
- **Start with Windows** through a reversible `HKCU\...\Run` entry.
- **Single instance**, autostart synchronization and clean shutdown.
- **Appearance**: accent color presets or any `#RRGGBB`, reduced-effects mode.
- **Language**: English and Spanish, persisted in AppData.
- **Local-first**: configuration in `%APPDATA%\ABJ\config.json`, structured logs, no telemetry and no network calls except Discord IPC.

## Stack

| Layer | Technology |
| --- | --- |
| Backend | Rust, Tauri 2, Tokio |
| Frontend | Svelte 5, TypeScript, Vite |
| Styling | Tailwind CSS 4 + custom CSS |
| Discord | Native IPC named pipes, no SDK or bot |
| Process detection | `sysinfo` (read-only) |
| Persistence | JSON in AppData |
| Installer | Native Rust installer (per user) |

## How it works

```mermaid
flowchart LR
    UI["Svelte 5 UI"] <-->|"Tauri commands / events"| ENGINE["Game Identity Engine"]
    ENGINE --> DETECT["Process detector<br/>read-only"]
    ENGINE --> SESSION["Session tracker<br/>timer, PID, state"]
    ENGINE --> DISCORD["Discord IPC client<br/>handshake, SET/CLEAR activity"]
    DISCORD --> CLIENT[("Discord desktop")]
    ENGINE --> MEDAL["Medal / capture status"]
    CONFIG[("%APPDATA%\\ABJ<br/>config.json")] <--> ENGINE
```

The Rust backend owns the state. The frontend only renders snapshots received through Tauri events, so indicators reflect real backend state instead of optimistic UI values.

## Requirements

- Windows 10 or 11 (x64)
- WebView2 Runtime (included in modern Windows)
- To build: Node.js 22+, stable Rust (MSVC) and Visual Studio Build Tools with C++ and the Windows SDK

## Installation

1. Download `ABJ-Setup-x.y.z.exe` from the Releases page.
2. Run it. It installs for the current user in `%LOCALAPPDATA%\Programs\ABJ`; no administrator rights are required.
3. Open **ABJ** from the Start Menu.

A portable `ABJ.exe` is published with every release as well.

## Configure Discord

1. Create an application in the [Discord Developer Portal](https://discord.com/developers/applications).
2. Copy its numeric **Application ID**.
3. Open ABJ → **Game Identity** or **Discord** and paste the ID.
4. Optional: upload images under *Rich Presence → Art Assets* and use the exact same keys in the image fields.
5. Keep Discord open and press **Test connection** to verify the handshake.
6. Press **Preview 15s** to display the activity on your profile, then check it disappears.
7. Set the process you want to monitor and start a session.

> The activity name shown in Discord is the application name from the Developer Portal. Buttons require an `https://` URL.

## Medal and capture

Medal's official developer documentation only exposes **auto-clipping events for games claimed in its Developer Portal**. It does not document an API to register custom games or recognize helper applications. ABJ therefore detects Medal, reports its real state, and can open Medal's documented desktop capture (`medal://library?captureSource=desktop`). It never injects into Medal, modifies its files or impersonates a game process.

## Data and logs

- Configuration: `%APPDATA%\ABJ\config.json`
- Logs: `%APPDATA%\ABJ\logs\abj-presence-YYYY-MM-DD.log`

The configuration never stores Discord tokens or passwords.

## Build from source

```powershell
npm install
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

Or build everything (checks, tests, release binary, installer and portable ZIP) with one command:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

## Project structure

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
│  │  ├─ logging.rs              # File and in-memory logs
│  │  ├─ tray.rs                 # System tray
│  │  ├─ commands.rs             # Validated Tauri commands
│  │  └─ state.rs                # Shared runtime state
│  ├─ capabilities/default.json  # Minimum window permissions
│  └─ tauri.conf.json
├─ installer/                    # Native Rust installer and uninstaller
├─ docs/                         # Banner and screenshots
├─ scripts/                      # Icon generation, release build, optional NSIS script
└─ README.md
```

## Security and privacy

- Read-only process detection; no write handles to game processes.
- No injection, no game file modification, no bots and no user tokens.
- Validated Tauri commands and a strict Content Security Policy.
- Minimal window permissions in `capabilities/default.json`.
- Per-user execution without elevation.
- No telemetry: the only IPC is the local Discord pipe.

Please report vulnerabilities according to [SECURITY.md](SECURITY.md).

## Limitations

- Windows only.
- The user must provide their own Discord Application ID and art assets.
- Discord presence requires Discord to be running and accepting the IPC handshake.
- Medal does not expose custom-game registration or a helper-app API; ABJ cannot make Medal recognize a game or verify that recording is active.
- Static UI text is translated; some dynamic backend status details and log entries remain in English.
- Builds are unsigned, so Windows SmartScreen may warn on first launch.
- Automated tests cover framing, sessions, timers, identities, persistence and activity construction. End-to-end Discord or Medal tests require those applications and are available from the Test Center.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and open an issue before large changes.

## License

MIT © 2026 ABJ. See [LICENSE](LICENSE).
