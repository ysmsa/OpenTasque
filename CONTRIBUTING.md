# Contributing to OpenTasque

Thank you for your interest in contributing to OpenTasque.

## Development Setup

- Node.js 22+ and `pnpm` 10+
- Rust (stable, edition 2024)
- Windows: Visual Studio C++ Build Tools + WebView2 Runtime
- Linux (Fedora): `webkit2gtk4.1-devel`, `gtk3-devel`, `libayatana-appindicator-gtk3-devel`, `librsvg2-devel`, `openssl-devel`

```bash
pnpm install
pnpm tauri dev
```

## Pull Request Guidelines

1. Keep changes focused and modular.
2. Ensure `pnpm typecheck`, `pnpm test`, `pnpm build`, and `cargo test` pass before opening a PR.
3. All user-facing strings must be added to both `src/i18n/locales/en.ts` and `src/i18n/locales/tr.ts`.
4. Do not submit unverified or auto-generated PRs without understanding and testing the changes locally.
