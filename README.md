<p align="center">
  <img src="assets/atlas-pereklichka/svg/atlas-horizontal-amber.svg" alt="Atlas" width="260" />
</p>

<p align="center">
  <strong>Native desktop &amp; mobile-ready client for Atlas, built in Rust with <a href="https://github.com/anomalyco/rune">Rune</a>.</strong>
</p>

> [!WARNING]
> **Very Early Alpha** — `atlas_rune` is in active, early-stage development. Expect rough edges, missing features, breaking changes, and frequent UI/protocol iterations. Not ready for production use.

---

## What's in Here

- **Native Rust UI (`src/`)** — Powered by `rune` & `rune-kit` with `#![forbid(unsafe_code)]`, crisp architectural geometry, and Manrope typography.
- **Messaging & Realtime** — Direct messages, live WebSocket sync, unread badges, presence indicators, and a subtle geometric chat backdrop.
- **Identity & Profile** — 12-word recovery phrase onboarding, inline profile editing (display name, status, bio, avatar), and multi-method 2FA (TOTP, Security PIN, backup codes, trusted-device approval).
- **Theming** — Dark/Light mode, accent presets, and a developer **OKLCH Theme & Color Editor** (generate a full palette from any single hex color or override individual tokens).
- **Localization** — English (`EN`) and Russian (`RU`).
- **Backend (`server/`)** — Axum + PostgreSQL + WebSocket server.

## Quick Start

### Run the Client

```bash
cargo run
```

### Run the Server

```bash
cd server
cp .env.example .env # configure DATABASE_URL
cargo run
```

### Headless Snapshots

Rune supports rendering named scenes headlessly to PNG:

```bash
cargo run -- --scene chat --snap chat.png
cargo run -- --scene theme-editor --snap theme-editor.png
```

## Project Layout

```text
.
├── src/                # Rune client (screens, theme, state, API/WS)
├── assets/             # Fonts & Atlas Pereklichka brand kit
└── server/             # Rust/Axum backend & SQL migrations
```
