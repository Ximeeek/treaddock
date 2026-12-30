# TreadDock 0.4.0 visual review

## Design direction

The 0.3.0 catalog placed every title in a single blue list with a category glyph. A translucent full-window tank competed with text. Region, version and navigation labels repeated across surfaces. The 0.4.0 shell uses a 46 px title strip, persistent launch controls and a dark rail. The original tread mark and the primary launch action share amber. Bright tank art appears only on Home. Bahnschrift headings and Segoe UI controls use fixed sizes. Content has a four-pixel spacing scale. Reduced motion suppresses transitions and dialog entrance motion.

Two initial renders used the owner's WG Mods reference image as local test material. Direction A put equal-sized covers beside a navigation rail. Direction B placed navigation across the top and gave the first result a double-width feature. B magnified a small thumbnail and implied an editorial endorsement. A showed six covers without giving one listing that advantage. An independent reviewer also selected A.

The first packaged pass had too much vertical space above the grid. Combining search, title and filters moved the first row up from y=236 to y=168 at 1155 × 763. Trimming title and footer spacing brought the second row's names and authors into view. Installation actions align along the bottom of each row. Installed IDs for the current client now show Update. The source and count are separated, and the long path is kept in Settings instead of crossing the illuminated tank. A narrow Polish navigation label overflowed by eight pixels. Smaller gaps and inset padding resolved it. The fresh Discover state has a single Saved mods tab and an explicit file import action.

## Evidence and limits

The five main views were captured from packaged WebView2 using a local debugging port and isolated web storage at 1155 × 763, 1532 × 862 and 1920 × 1080 logical pixels, with 1 and 1.5 device scale factors. Captures used the compositor at native pixel density. The latter PNGs are 1733 × 1145, 2298 × 1293 and 2880 × 1620. This emulates DPI in WebView2, not a physical multi-monitor test. The grid fit three, four and five columns. The shortest viewport scrolls to the second row's actions. English and Polish layout tests also covered 900 × 620. No Impeccable executable, hooks, telemetry or extra design runtime were installed.

The populated catalog screenshots use six test records, with artwork cropped from the supplied image. Some lettering at the edges of those low-resolution test crops is cut off. The release includes none of this test data. Synthetic inventory and activity were used. A separate capture shows what Discover actually displays on a clean profile. There is no live WG Mods result parity. See [source observations](catalog.md).

## References consulted

* [OpenAI frontend guidance](https://developers.openai.com/api/docs/guides/frontend-prompt) informed the task-first hierarchy and control choices.
* [Anthropic frontend design](https://github.com/anthropics/skills/blob/main/skills/frontend-design/SKILL.md) informed the subject-specific imagery and two-pass visual critique.
* [Impeccable](https://github.com/pbakaus/impeccable) informed the product, layout, contrast, audit and polish review.
* The [Game Center design update](https://worldoftanks.eu/en/news/general-news/wgc-update-march-2026/) informed persistent launching and scrollable content.
* [WG Mods](https://wgmods.net/) informed thumbnail priority, filter taxonomy, ratings, version clarity and explicit loading of more results.
