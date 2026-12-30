# TreadDock

Independent Windows x64 companion for World of Tanks PC. Private 0.1.0 preview. No affiliation with Wargaming.

## Use

1. Check the detected client, realm, version and build in Settings. Use **Add game** for missing installations. Game Center or Steam handles sign-in, repair and game updates.
2. Choose **Discover → Open Mod Hub**. Check the live listing, dependencies, installation instructions and [Fair Play rules](https://worldoftanks.eu/en/content/guide/fair-play/prohibited-mods/). Save the listing as a bookmark if desired.
3. Close the game. Choose **Install mod**, paste the numeric listing URL, enter its title and select a local package. Provide the game version and upstream SHA-256 if known. Direct HTTPS archives under wgmods.net/media/ can also be requested. Other links, redirects and installer downloads stay in the browser.
4. Review all destinations. Only confirm for a currently listed, permitted package you trust. External installers require separate consent. An exit code cannot establish what changed.
5. Under Installed, select a replacement package to update, remove selected mods or undo the last managed change. Keep the game closed until work finishes. Use **Recover** after an interruption.

The live catalog stays in the browser. The app searches your local bookmarks and cannot attest publisher approval or compatibility. See [coverage and roadmap](docs/scope.md).

## Build

Use Windows x64, MSVC Build Tools with Windows SDK, rustup stable MSVC, Node 24, npm and WebView2. For 7z/RAR install a current 64-bit 7-Zip in its default Program Files path.

```powershell
npm ci
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib
npm run tauri build
```

The installer is in `src-tauri/target/release/bundle/nsis/`. Use `npm run tauri dev` for development. Production uses system WebView2. No account, telemetry or local web server is required.

The manager stores SQLite bookmarks, client paths, journal and cached objects under `%LOCALAPPDATA%\app.treaddock.desktop\manager`. WebView storage holds locale, activity and cached client metadata. **Clear unused** applies the age setting to unreferenced objects. Keep inventory and objects together.

Read [performance measurements](docs/performance.md) and [release requirements](docs/releases.md) before distribution.
