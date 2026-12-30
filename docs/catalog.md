# Catalog boundaries in 0.4.0

Live discovery is blocked. The public [home](https://wgmods.net/) and [search](https://wgmods.net/search/?title=Aslain) HTML supplied language, tags, account and footer state, without result records. Numeric listing pages have limited preview metadata. A sitemap supplies addresses, not matching results, versioned packages or sorting. The website itself renders a populated list and a Show more control. The [robots file](https://wgmods.net/robots.txt) excludes /api/. The [portal terms](https://wgmods.net/pages/terms_of_use_portal_en/) cover hosting, moderation and downloads. The [Mod Rules](https://wgmods.net/pages/terms_of_use_en/) allow certain free mod uses and provide rights to Wargaming. I found no grant for a third-party catalog or media mirror and no supported feed. No excluded interface was called by TreadDock. [Permission request](permission.md) is unsent.

## Browser reference, 30 December 2026

These are observations from the normal WG Mods UI. They are not the application dataset. TreadDock has zero live coverage for all rows, so parity is unverified.

| Search or filter | WG Mods result |
|---|---|
| Aslain, current | 3 matches, IDs 46, 1321, 7338 |
| Battle Hits, current | 1 match, ID 5912 |
| Replay Manager, current | 1 match, ID 22 |
| Tomato.gg, current | 1 match, ID 6391 |
| Tomato.gg, 2.4.2.1 | 1 match, ID 6391. Its displayed version was still 2.4.2.2 |
| Modpacks, current, English | 9 loaded, then 18 after Show more. Second batch began with 7533 |
| Stats, current, English | 9 loaded, beginning with 5912, 6391, 4322 and 7456 |

Current was 2.4.2.2. The website's search used all description languages. Do not infer package compatibility from a search result alone.

## Local export

Discover → Import catalog accepts a trusted **TreadDock JSON file** supplied with rights to use its contents and media. This is our interchange format. WG Mods does not provide this export as far as we know. Import replaces the previous local catalog, leaves library.db untouched and can trigger requests for visible images. The file provides no proof of approval or authenticity. Verify the source, dependencies, target version and Fair Play status before confirming. No packages, listing data or thumbnails are bundled.

* UTF-8 object with items in popularity order and versions as an array of game-folder version strings. Maximum 4 MiB, 2,000 unique listings. No partial exports.
* Each listing needs a positive numeric WG Mods id below one billion, title, author, categories (string array) and variants (array). Optional rating from 0 to 5, thumbnail URL, screenshots array, plain description and changelog, published and updated as Unix seconds. Missing dates sort last. Use category names as on the English site.
* Each variant needs release (string), version (exact four-component game folder), link (direct HTTPS Mod Hub media URL), and optional expected (SHA-256 hex). No redirects. Multiple variants may target the same version. Missing hashes mean unknown authenticity.
* Only authorized HTTPS artwork under /media/ at wgmods.net or modp.wgcdn.co, JPEG, PNG or WebP up to 4 MiB each. Supply resized thumbnails. Images have a one-day TTL. The SQLite cache caps payloads at 32 MiB and 384 entries. Cached media can fall back to stale bytes on errors. Cache files live alongside inventory, separate from bookmarks.
* The disabled adapter in publisher.rs describes a proposed GET contract with search, category, version, order and zero-based page. Responses add a more flag. It serializes requests, reuses cached pages for ten minutes and backs off on errors. Stale pages cannot initiate a package preview. Validate the actual publisher contract, withdrawals, media permissions, rate and freshness requirements before enabling anything. No runtime override exists.

The 0.3.0 author snapshot has been removed. Older author-only inventory IDs retain removal and rollback. No guessed WG Mods IDs are assigned to them.
