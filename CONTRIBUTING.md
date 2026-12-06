# Contributing to ABJ

Thanks for taking the time to improve ABJ. This project is a Windows desktop app built with Rust, Tauri 2, Svelte 5 and TypeScript.

## Before you start

- Search existing issues to avoid duplicates.
- For significant changes, open an issue first so the approach can be discussed.
- Keep the privacy and safety principles: no injection, no game file modification, no Discord user tokens, no fake status indicators.

## Development setup

Requirements:

- Windows 10/11 x64
- Node.js 22+
- Stable Rust with the MSVC toolchain
- Visual Studio Build Tools with the C++ workload and Windows SDK

```powershell
npm install
npm run tauri dev
```

## Checks before opening a pull request

```powershell
npm run check
npm run build
cd src-tauri
cargo fmt --check
cargo test
cargo clippy --all-targets
```

If you touch the installer:

```powershell
cd installer
cargo build --release
```

## Code style

- Rust: `cargo fmt`, idioms and explicit error handling. Avoid `unwrap()` outside tests.
- TypeScript/Svelte: strict typing, Svelte 5 runes (`$state`, `$derived`, `$effect`), no unused code.
- UI text: add new strings to `src/lib/i18n.svelte.ts` for both English and Spanish.
- Keep the visual language of the app (dark synthwave glass, accent variables, compact panels).

## Commits and pull requests

- Write clear commit messages in the imperative mood.
- Keep pull requests focused; describe the problem, the solution and how you tested it.
- Include screenshots for UI changes when possible.
- Update documentation when behaviour or configuration changes.

## Testing notes

Unit tests cover Discord IPC framing, activity construction, configuration validation and persistence, game identity, session tracking and timers. Discord and Medal integration tests require those applications and are exposed through the Test Center in the running app.

By contributing you agree that your work is released under the project's MIT license.
