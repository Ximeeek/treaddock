# Windows performance gate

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
