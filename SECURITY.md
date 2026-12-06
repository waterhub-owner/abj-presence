# Security Policy

## Supported versions

The latest released version of ABJ receives security fixes.

## Reporting a vulnerability

Please do **not** open a public issue for security problems.

Use GitHub's private vulnerability reporting on the repository's **Security** tab ("Report a vulnerability"). Include:

- A description of the issue and its impact.
- Steps to reproduce or a proof of concept.
- The ABJ version, Windows version and any relevant configuration.

You can expect an acknowledgement as soon as possible, an assessment, and a fix or mitigation plan. Credit will be given in the release notes unless you prefer to stay anonymous.

## Scope

In scope:

- The ABJ desktop application and its Rust backend.
- The Discord IPC implementation.
- The installer and uninstaller.
- Configuration and log handling.

Out of scope:

- Vulnerabilities in Discord, Medal, Windows or Tauri itself (report them upstream).
- Issues that require an already compromised machine or administrator rights.
- Social engineering.

## Design principles

ABJ reads the process list, never writes to game processes, never injects code, never stores Discord user tokens, and runs without elevation. Changes that break these principles will not be accepted.
