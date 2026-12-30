# Windows releases

The public key in `src-tauri/stable.pub` is compiled into the updater. The pinned [latest manifest](https://github.com/Ximeeek/treaddock/releases/latest/download/latest.json) can redirect through the repository’s versioned release path to GitHub's HTTPS release asset host. The manifest must name a matching numeric version and the exact x64 NSIS asset in this repository. Downloads are capped at 32 MiB. The plugin checks the signed version and installer signature before staging is accepted and again before installation. The feed itself is unsigned. Release notes are informational. Authenticode is separate.

The Windows workflow verifies a tag build, passes the NSIS artifact to the stable environment and signs that exact file with the version in the trusted comment. It publishes the installer, detached signature, manifest and checksums from a draft. The stable environment accepts v* tags. Keep the encrypted signing key and recovery credentials outside Git. Only authorized maintainers should control version tags. Restrict key access independently of the public repository.

After publishing, verify with the following command.

```powershell
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib published_release -- --ignored --nocapture
```

The test simulates a 0.1.0 client with today's trust configuration. It downloads the public artifact, verifies it, prints SHA-256 and rejects a changed byte. Run the installed upgrade smoke workflow after verifying the public artifact. It installs only the hash-pinned previous stable on a disposable Windows runner. Windows UI Automation drives the installed window, checks automatic detection, dismissal and manual rediscovery, and clicks the real download and restart controls. It requires the updated process to reappear on its own and checks the executable version, Settings page, cache preference, inventory and client paths. Evidence screenshots are workflow artifacts.

## Offline updater fixture

The mock Tauri application accepts a valid version-bound signature for a 27-byte text fixture. It rejects truncation, invalid signature, an inflated manifest version and a different platform, and ignores a downgrade. The disposable signing key was discarded. Only its test public key, signature and inert message are tracked. This exercises the plugin directly without installing software or contacting an endpoint.

## Verified upgrade on 30 December 2026

[Windows tag workflow](https://github.com/Ximeeek/treaddock/actions/runs/52756994376) published 0.4.0 from f500171. All public SHA256SUMS entries matched. The signature in latest.json and the standalone signature were identical. The updater verified the downloaded NSIS executable and rejected a modified copy. Its SHA-256 was 0745b48c03366a31aa36a05a3b5606672ad12588fabe7adab7c5d0debf1575d9.

[Installed upgrade smoke](https://github.com/Ximeeek/treaddock/actions/runs/52760330569) used test revision e01c5f2. Only 0.3.0 was installed by the harness. PID 8160 detected 0.4.0 on startup, accepted Dismiss, checked manually, downloaded, and displayed the Install and restart prompt. After Confirm, PID 7704 appeared automatically and Settings and executable metadata both reported 0.4.0. The inventory, client paths and 90-day retention preference matched. The test workflow uses a disposable GitHub Windows runner. The first CDP attempts could not connect. An early UI Automation attempt observed Busy on the old client's download. The passing test allowed time for the old client's focus refresh before clicking and can retry a transient Busy response.

The receiving version was 0.4.0. Its own six-hour timer and staging guard are exercised separately in scripts/update_ui.py using synthetic IPC and a controlled clock. This does not claim a subsequent public upgrade from 0.4.0.
