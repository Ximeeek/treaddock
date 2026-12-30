# TreadDock

Independent Windows x64 companion for World of Tanks PC. No affiliation with Wargaming.

## Use

1. Home shows the selected client. In Settings, choose Add game if needed. Game Center or Steam handles sign-in, repair and game updates.
2. **Live WG Mods discovery is unavailable pending publisher access.** Discover supports a trusted local TreadDock JSON export and separately saved bookmarks. No catalog ships with 0.4.0. See [source checks, format and limitations](docs/catalog.md).
3. Close the game. Choose a listing and compatible variant, then Download and inspect. Installed → Install mod also accepts individual local packages and direct Mod Hub media links.
4. Check destinations, signatures, dependencies and [Fair Play rules](https://worldoftanks.eu/en/content/guide/fair-play/prohibited-mods/). Authorize external installers separately. Their changes cannot be tracked or undone. Use Installed → Install mod for manual packages.
5. Under Installed, update, remove or undo managed changes. Keep the game closed until work finishes. Use Recover after an interruption.

Saved mods searches local WG Mods bookmarks. Check legacy selections for current availability before using them. See [coverage and limitations](docs/scope.md).

## Build

Use Windows x64, MSVC Build Tools with Windows SDK, rustup stable MSVC, Node 24, npm and WebView2. For 7z/RAR install a current 64-bit 7-Zip in its default Program Files path.

```powershell
npm ci
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib
npm run tauri build
```

The installer is in `src-tauri/target/release/bundle/nsis/`. Use `npm run tauri dev` for development. Production uses system WebView2.

The manager stores SQLite bookmarks, client paths, journal and cached objects under `%LOCALAPPDATA%\app.treaddock.desktop\manager`. WebView storage holds locale, activity and cached client metadata. **Clear unused** applies the age setting to unreferenced objects. Keep inventory and objects together.

Read [performance measurements](docs/performance.md) and [release requirements](docs/releases.md) before distribution.
