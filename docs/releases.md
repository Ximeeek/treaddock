# Release controls

This preview has no pinned key or distribution endpoint. The updater returns a disabled result and makes no network request. A signed production release and real upgrade validation remain blocked.

The [Tauri updater](https://v2.tauri.app/plugin/updater/) runs in Rust. TreadDock schedules a delayed startup check and subsequent six-hour checks with bounded failure backoff. Hidden windows defer checks. A manual check is available in Settings. Downloads stage on disk and verify through the plugin, then reverify before installation. The updater processes a bounded installer of at most 32 MiB in memory during verification. The channel expects direct HTTPS URLs from the feed origin, stable numeric versions, the windows-x86_64 manifest key, a matching versioned filename and mandatory signed version binding. Keep a distinct signing key for this Windows channel. Mod work, installer waits and restart use the same operation lock. The user must confirm restart. The staged update and notification are session-local.

## Before signing

- Arrange an approved, reachable HTTPS feed ending in /latest.json. Serve versioned installers beside it without redirects. Private GitHub assets require authentication. Do not put repository tokens in the client or make the source public.
- Protect the stable GitHub environment and version tags. Configure TREADDOCK_PUBLIC_KEY and TREADDOCK_FEED as environment variables. Store TAURI_SIGNING_PRIVATE_KEY and TAURI_SIGNING_PRIVATE_KEY_PASSWORD as protected secrets. Keep an encrypted, access-controlled offline backup outside Git. Authenticode is separate and is not configured.
- Match Cargo, npm and Tauri versions. Tagged builds run tests, build signed NSIS, require version metadata, prepare checksums and latest.json, then assemble a draft before publishing a private release. The workflow does not deploy to an unspecified external feed. On the approved host stage the verified installer first, then atomically replace latest.json after availability checks.
- In an isolated Windows VM install the previous signed version, seed a disposable client and inventory, then test wrong signature, interrupted transfer, replayed version, platform mismatch, deferred restart, busy mod work and failure recovery. Complete a successful update and verify relaunch, locale, journal, bookmarks and client files. None of these live upgrade gates has passed yet.

## Offline updater fixture

The mock Tauri application accepts a valid version-bound signature for a 27-byte text fixture. It rejects truncation, invalid signature, an inflated manifest version and a different platform, and ignores a downgrade. The disposable signing key was discarded. Only its test public key, signature and inert message are tracked. This exercises the plugin directly without installing software or contacting an endpoint.
