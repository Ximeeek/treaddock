# Evidence and scope, 2026-12-30

## Catalog decision

The [Mod Hub](https://wgmods.net/) returned HTML metadata, preloaded state and a JavaScript bundle. Its [robots file](https://wgmods.net/robots.txt) allows public pages and media, excludes /api/ and restricts the modder section. [Wargaming's EULA](https://legal.wargaming.net/en/user-documents/eula/end-user-license-agreement) includes restrictions on scraping and unauthorized automation. No publisher authorization was supplied. The [developer guide](https://developers.wargaming.net/documentation/guide/getting-started/) and [vehicle module reference](https://developers.wargaming.net/reference/all/wot/encyclopedia/modules/?language=en) did not establish a supported Mod Hub catalog API. The latter covers vehicle components.

## Discover in 0.4.0

See [catalog status](catalog.md) for the publisher blocker, search observations, local format and limits. Discover contains no embedded website or built-in release index.

## Manager boundaries

- Detection reads Game Center registrations, Steam libraries and manual roots with WorldOfTanks.exe and version.xml. Game Center opens directly. Steam uses [app 1407200](https://store.steampowered.com/app/1407200/World_of_Tanks). Game Center does not automatically select a particular client.
- One active operation per manager directory. Downloads stream to temporary storage. Mod redirects fail closed. Cancellation is cooperative between reads and files. Network reads or archive subprocesses can delay it. No persistent queue or pause/resume.
- Up to 512 MiB input and 512 MiB cumulative extracted payload including nested WOTMOD contents. ZIP up to 2,048 entries, 7z and RAR up to 128 listing records. 7-Zip runs with a single worker and outputs to a pipe. Its internal decoder memory is not sandboxed. The limits cannot protect against every parser defect or a hostile local process racing filesystem operations.
- Standalone WOTMOD and top-level WOTMODs in packs map to the detected version. Explicit mods/version WOTMOD and selected res_mods/version data formats are accepted. WOTMOD requires a ZIP containing res/. Ambiguous layouts, arbitrary nested archives, encrypted entries and loose scripts are unsupported. No dependency solver or manual mapping editor. Never import untrusted scripts or use a removed listing. User confirmation cannot independently establish publisher approval.
- Files use SHA-256, staged copies, no-clobber creation, an atomic inventory snapshot and a pending journal. A changed owned file blocks the transaction. Existing unmanaged paths are conflicts. Empty directories can remain. Recovery may require restoring the matching client version. One global undo is retained. Each item in a batch commits separately.
- EXE and MSI detection checks MZ and compound-file headers respectively plus extensions. It does not fully parse PE or MSI. The original local file retains Windows protection. PowerShell inspects Authenticode and launches only on explicit consent with a matching hash and a Valid or NotSigned result. Unsigned means unknown publisher. Windows and the installer determine elevation and destination. No silent switches. No arbitrary installer was run in tests.
- English and Polish UI text, with native errors, operation codes and publisher strings occasionally in English. Native game protection checks process state at operation boundaries. Do not start the game mid-operation.

## Roadmap

1. Obtain written catalog and package-use permission or a supported feed. Validate listing IDs, withdrawals, dependency manifests, true game-folder versions and current variants against the publisher. A [player report about version confusion](https://www.reddit.com/r/WorldofTanks/comments/1rioroc) illustrates why the game folder, patch and build need distinct labels.
2. Add profile snapshots, backup export and patch migration previews after manifest validation. Prioritize a reversible dry run over copying old files into a new patch.
3. Add update-health diagnostics and a link to official bandwidth settings. [Wargaming's Game Center FAQ](https://www.wargaming.net/support/en/products/wgc/article/22909/) discusses slowdowns during updates. [Community reports](https://www.reddit.com/r/WorldofTanks/comments/1yav8fk/terribly_slow_update/) also describe update delays. These reports do not establish prevalence or a single cause.
4. Evaluate news and additional launch options only with supported mechanisms. The [Garage interface overview](https://worldoftanks.eu/en/news/general-news/update-2-0-garage-ux/) and [Game Center guide](https://worldoftanks.eu/en/content/guide/account-and-game-settings/wgc/) informed compact navigation and client-first actions. The mark and tank banner are original.
