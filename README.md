# OpenTasque

Local-first, offline-first personal productivity desktop application built with **Tauri 2 (Rust)**, **React 19**, **TypeScript**, and **SQLite**.

All user data stays on your machine in a single SQLite database (`opentasque.db`) with optional AES-256-GCM encrypted backups.

## Features

- **Tasks & Calendar:** List, drag-and-drop Kanban, Eisenhower Priority Matrix, Timeline, Monthly/Weekly/Daily Calendar, subtasks, categories, tags, and recurrence rules.
- **Working Schedule:** Weekly timetable (`Mon–Sun`) with subject/topic blocks, categories, and direct task/note creation.
- **Knowledge Base (Notes):** Markdown editor with live preview, nested folders, daily notes, templates, `[[wiki-links]]` backlinks, bidirectional task links, and SQLite FTS5 full-text search.
- **Habits:** Daily/weekly habit tracking, current & best streak calculation, and 28-day activity grid.
- **Learn (FSRS):** Spaced repetition flashcards using FSRS-4.5 with configurable retention targets (`80%–95%`) and Markdown note-to-card import.
- **Automation & Notifications:** Local `Trigger -> Condition -> Action` rules (time-of-day, Windows idle detection, app start) and background desktop/sound/modal notifications with System Tray support.
- **Data Portability & Security:** Automatic startup backups, password-protected AES-256-GCM `.otbak` backup/restore, and JSON / CSV / Markdown export.
- **Customization & i18n:** Light / Dark / System theme, custom accent color, Dashboard widget toggles, sidebar module toggles, Turkish and English translations.

## Installation (Windows)

Download `OpenTasque_0.3.0_x64-setup.exe` or portable `opentasque.exe` from [Releases](https://github.com/ysmsa/OpenTasque/releases).

> **Windows SmartScreen Note:** Releases are currently unsigned. If Windows SmartScreen displays *"Windows protected your PC"*, click **More info** -> **Run anyway**.

## Development

### Prerequisites

- Node.js 22+ and `pnpm` 10+
- Rust (stable, edition 2024)
- **Windows:** Visual Studio C++ Build Tools + WebView2 Runtime
- **Linux (Fedora):** `webkit2gtk4.1-devel`, `gtk3-devel`, `libayatana-appindicator-gtk3-devel`, `librsvg2-devel`, `openssl-devel`

```bash
pnpm install
pnpm tauri dev      # Launch in development mode
pnpm tauri build    # Build production binary and installer
```

### Verification

```bash
pnpm typecheck
pnpm test
pnpm build
cd src-tauri && cargo test
```

## License

MIT — see [LICENSE](LICENSE).
