# Windows performance gate

## 0.4.0 local NSIS build, 30 December 2026

Windows x64, release build extracted from the NSIS installer. A byte comparison with the Cargo output found only the three-byte bundle marker change from UNK to NSS. Tests used a dedicated WebView2 profile and the isolated benchmark manager. No real client files were modified.

| Measurement | Result |
|---|---|
| Start to interactive, three runs | 338, 351, 331 ms. Median 338 ms |
| Process tree at rest | 7 processes, summed working set 371.81 → 381.08 MiB, private bytes 208.84 → 207.24 MiB |
| Idle CPU, Home | 0.0052% of the machine over 60 s after 8 s settling |
| Scroll interval p95 | 3.3 ms over 120 animation frames with 48 cards loaded |
| Search to next painted result p95 | 221.9 ms for 20 queries, including 210 ms debounce |
| Thumbnail cache cost | Six 237 × 133 PNGs, 363,239 payload bytes and 380,928 bytes on disk |
| Thumbnail memory comparison | +6.02 MiB working set and +8.09 MiB private bytes between medians |

Startup and idle used scripts/measure.ps1 with the extracted executable and no remote debugger. Startup is an IPC marker after initial status and two animation frames. Working sets can count shared pages more than once. Very low idle measurements are sensitive to timer quantization. Compare with the 0.3.0 results cautiously because the start view and fixture differ.

For scrolling and search, the packaged WebView2 ran at 1155 × 763 using a local CDP connection. The test loaded two pages of a 500-entry synthetic export reusing six already cached images. It moved the scroll position on animation frames, then entered unique numeric search terms and waited for the matching title plus one frame. These timings exclude the publisher network. The frame interval is not a GPU frame-time benchmark. Working set reached 581.41 MiB after repeated high-DPI screenshot capture, pagination and search in that instrumented process tree.

For the thumbnail comparison, six separate runs at default size displayed the same six listings, alternating the presence of cached image URLs in the order off, on, on, off, off, on. Measurements followed a 2.5 s settling period. The median working set rose from 383.77 to 389.79 MiB and private bytes from 223.71 to 231.80 MiB. This small sample does not predict the cost of a long session with large unique images.

An isolated packaged session exercised the public [Replay Manager listing](https://wgmods.net/22/) through a local test export. Version 3.9.2 for WoT 2.4.2.2 came directly from the listing's media link. The app rejected a deliberately mismatched SHA-256, canceled a retry, and inspected five WOTMOD files. The observed ZIP digest was cd76642209ffbc4d501a9e44f4c88b4c6bf1f3788ac9e9072db3f5c931faeb5b. This is a measurement, not an author signature. A subsequent preview with the digest pinned installed all five into a disposable client. The inventory survived reopening. Undo removed all five files. No third-party installer or mod code ran.

See the [design review](design-review.md) and [catalog limits](catalog.md).

## 0.3.0 local NSIS build, 30 December 2026

The extracted executable ran three times with a dedicated WebView2 profile. The interactive marker arrived in 310, 310 and 316 ms. The third launch ran the opt-in fixture after the marker. With the window open after that workload, a 60-second idle sample across TreadDock and its six child processes used 0.184% of machine CPU. Summed working set went from 355.35 to 361.89 MiB and private bytes from 193.68 to 218.89 MiB. Shared pages may count more than once. Another copy of 0.2.0 was open outside the measured process tree. The measurement script's unrelated-process guard was omitted in a temporary copy. These numbers describe one shared machine and include WebView2.

The 50,000-entry SQLite benchmark reported 7.472 ms p95 query time. Synthetic Saved mods in Chrome measured 128.3 ms p95 input to result and 3.2 ms p95 scroll frame interval. These measure the paged library, not the 11-title Discover index. In the packaged interface, search, filters, variant selection, cancellation, retry and real download preview were exercised. WebView2 forced scaling at 125% and 150% reduced the effective viewport to 928 × 608 and 774 × 507. At the latter size the sidebar scrolls vertically. Separate English and Polish Chrome layout checks covered 1024 × 768 through 1920 × 1080.

Run python scripts/discover.py after npm run build to replay the isolated UI test. The old GitHub release fixture was retired with the snapshot in 0.4.0.

## Earlier measurements

Machine-specific preview baseline, 30 December 2026. Windows 11 Home 10.0.26200, Core i5-14600KF with 20 logical processors, 31.84 GiB usable RAM, x64 WebView2 159.0.4402.78, release build with thin LTO. This was a shared desktop with other applications active. No reboot, cache purge or game launch.

The measured executable came from the x64 NSIS installer via 7-Zip. Byte comparison against the Cargo output found exactly the three-byte Tauri bundle marker change from UNK to NSS. The installer itself was not executed. The marker matters for updater selection.

|Metric|Observation|Provisional budget on this host|
|---|---|---|
|First app launch with a new profile, prior build|568 ms|1,500 ms|
|Warm process starts, final build|416, 431, 445, 447, 561 ms|1,000 ms median|
|Earlier build idle, 60 seconds|0.009% machine CPU, 375 MiB summed working set, 205 MiB private commit at end|0.1% steady CPU, 400 MiB working set, 240 MiB private commit|
|Final clean idle, 90 seconds|0.0078% CPU, 364.29 MiB working set and 198.29 MiB private commit at end|Same|
|Final minimized, 90 seconds|0.057% CPU, 142 MiB working set and 200 MiB private commit at end|0.1% CPU and 200 MiB working set after settling|
|50,000 synthetic bookmarks, 30 local substring queries|8.10 ms p95 without IPC or rendering|25 ms p95|
|Six 128 MiB stored ZIP inspections including hashing, staging and cleanup|176.6 MiB/s|100 MiB/s minimum|
|Sampled peak across fixture including generation and queries|361.73 MiB working set, 204.71 MiB private commit, 5.18% CPU|450 MiB working set, 260 MiB private commit, 10% CPU|
|Disk|3,588,564 B NSIS, 10,423,296 B executable, about 6 MiB app data after tests|5 MiB NSIS, 15 MiB executable|

The app requests [low memory mode](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2memoryusagetargetlevel) on inactive WebViews. Seven processes were observed. Working set includes shared pages counted in multiple processes. Private commit is not resident RAM. Working set varied substantially. A first 60-second minimized window used 0.648% CPU and fell from 306 to 86 MiB working set. The post-fixture 60-second window used 0.276% CPU and fell from 360 to 124 MiB. Both exceeded the steady CPU target. The cause was not isolated. Treat the gate as open until variability, actual network transfer, UI latency, reboot-cold launch and a real WoT session have been measured. No universal resource claim.

## Repeat

Extract the built NSIS into a fresh folder and supply the extracted executable to scripts/measure.ps1 using -Exe. Run once with -Runs 3 -Seconds 90, once with -Minimized -Runs 1 -Seconds 90 and once with -Fixture -Runs 1. Close other TreadDock instances first. Benchmarks use the normal WebView profile. The offline fixture creates its own temporary catalog, package and staging area. It never writes to the game.

Startup uses Windows process start to a file marker after the initial client-status request and two animation frames. It is an interactive proxy, not a click measurement. The script follows parent IDs across TreadDock and WebView2 processes. Idle CPU is summed process CPU delta divided by elapsed time and logical processor count. The workload samples about every 120 ms plus process query time, so brief peaks may be missed. Budgets are review thresholds, not automated CI release approval.

## 0.2.0 local NSIS build

The local installer was 3,617,888 bytes. The release executable started the shell in 740, 619 and 549 ms. The marker covers the Tauri shell and client status, excluding completion of the network page. After eight seconds of settling, the 60-second run with Mod Hub loaded averaged 0.013% machine CPU. Nine processes went from 631.95 to 541.90 MiB summed working set and 431.38 to 398.77 MiB private commit. Live browsing **exceeded the previous memory budget**. WebView2 content and shared-page double counting contribute to this result.

An isolated synthetic run suppressed the live page. For 50,000 saved entries and 30 substring queries the SQLite p95 was 7.532 ms. ZIP inspection throughput measured 460.4 MiB/s. Peak sampled working set was 340.57 MiB during the fixture. The benchmark excludes publisher network latency and rendered scrolling.

The optional Python Playwright check in `scripts/layout.py` runs after `npm run build` with local Chrome. It uses a synthetic IPC fixture, visits all five shell pages at four viewport sizes in Polish and English, and checks horizontal overflow and button height. Chromium device scale factors of 1.25 and 1.5 simulate density only. Windows system DPI was unchanged. Packaged native client-area captures of live search were inspected at 1024×768, 1155×763, 1440×900 and 1920×1080.

For a separate frontend check, `scripts/catalog_fixture.py` injected 50,000 synthetic entries into a local build in headless Chrome. It asserted 24 visible rows and the first result on the second page. Across 120 scripted scroll frames the p95 animation frame interval was 3.2 ms. The p95 from input to the frame after the matching result appeared was 128.2 ms for 20 queries including the 120 ms debounce. This is a headless browser measurement with a JavaScript array replacing IPC and SQLite. It is not a GPU presentation rate or a live server response time.
