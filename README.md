<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/atlas-pereklichka/svg/atlas-horizontal-white.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/atlas-pereklichka/svg/atlas-horizontal-amber.svg" />
    <img src="assets/atlas-pereklichka/svg/atlas-horizontal-amber.svg" alt="Atlas" width="280" />
  </picture>
</p>

<p align="center">
  <strong>Native desktop &amp; mobile-ready client for Atlas, built in Rust with <a href="https://github.com/anomalyco/rune">Rune</a>.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/status-very%20early%20alpha-F59E0B?style=flat-square" alt="Very Early Alpha" />
  <img src="https://img.shields.io/badge/rust-2021-C9772E?style=flat-square&logo=rust&logoColor=white" alt="Rust 2021" />
  <img src="https://img.shields.io/badge/ui-rune--kit-1F2937?style=flat-square" alt="Rune UI" />
  <img src="https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square" alt="Forbid Unsafe Code" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20RU-3B82F6?style=flat-square" alt="EN | RU" />
</p>

> [!WARNING]
> **Very Early Alpha** — `atlas_rune` is in active, early-stage development. Expect rough edges, missing features, breaking changes, and frequent UI/protocol iterations. Not ready for production use.

---

<p align="center">
  <img src="assets/screenshots/theme-editor.png" alt="Atlas Rune — OKLCH Theme & Color Editor" width="680" />
</p>

## Highlights

| Area | Details |
| :--- | :--- |
| **Native Rust UI** | Built on `rune` &amp; `rune-kit` with `#![forbid(unsafe_code)]`, crisp architectural geometry, and Manrope typography. |
| **Realtime Messaging** | Direct messages, WebSocket sync, unread badges, presence indicators, and a subtle geometric chat backdrop. |
| **Identity &amp; Security** | 12-word recovery phrase onboarding, inline profile editor (name, status, bio, avatar), and multi-method 2FA (TOTP, Security PIN, backup codes, trusted-device approval). |
| **OKLCH Theming** | Dark/Light mode, accent presets, and a developer **OKLCH Theme &amp; Color Editor** to generate a full palette from any single hex color or override individual tokens. |
| **Localization** | Built-in English (`EN`) and Russian (`RU`) translations. |
| **Backend (`server/`)** | Rust/Axum + PostgreSQL + WebSocket server included in-repo. |

---

## Quick Start

### Client

```bash
cargo run
```

### Server

```bash
cd server
# configure DATABASE_URL in .env
cargo run
```

### Headless Snapshots

Render any named scene headlessly to PNG:

```bash
cargo run -- --scene chat --snap chat.png
cargo run -- --scene theme-editor --snap theme-editor.png
```

---

## Project Layout

```text
.
├── src/                # Rune client (screens, OKLCH theme engine, state, API/WS)
├── assets/             # Fonts, screenshots & Atlas Pereklichka brand kit
└── server/             # Rust/Axum backend & SQL migrations
```
