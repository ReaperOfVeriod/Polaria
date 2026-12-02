# Local game-data database

The app loads the project's pinned snapshots into a local SQLite database at startup. The snapshots remain the rebuildable source and provenance record; SQLite is the app's runtime catalog for weapon, mod, Warframe, companion, enemy, and Incarnon lookups, as well as damage-case preparation. No external service or network connection is needed for lookups or calculations after indexing. Mod-card artwork is loaded from the Public Export CDN when available.

## What is indexed

The global search covers normalized weapons, mods, Warframes and abilities, companions, Wiki enemy records, Incarnon profiles and evolution perks, exported companion items, all rank-stat Arcane records (including Primary, Secondary, and Melee Arcanes), relics, Focus upgrades, regions, Railjack weapons, mod sets, avionics, and the raw Warframe export entries. Payloads are retained as JSON so the full source-backed fields can be inspected from a result. Weapon Arcane choices load their rank stats from this SQLite index. Mod records also retain rarity and Public Export artwork URLs, allowing the desktop card view to show exported artwork with rank-specific stats from SQLite. Artwork loads from the Public Export CDN; the card text and loadout controls remain available if the images cannot be reached. Slot compatibility is assigned by the app from the Arcane collection/type: Primary (15 records, including Bow-only and Shotgun-only entries), Secondary (17, including Cascadia and Conjunction entries), and Melee (12). The December 1, 2026 snapshot builds 9,721 searchable records before the indexer reclassifies the rank-stat Arcane records that were previously counted as relics.

## Where it lives

- Desktop app: Tauri's OS-specific application data directory, as `polaria.sqlite3` (migrated from the former `warframe-damage-lab.sqlite3` filename on first launch after the rename).
- CLI index: `rust-engine/data/local-index.sqlite3` by default. This generated file is ignored by Git and can be rebuilt from the checked-in snapshots.

The Tauri application identifier remains `com.reaper.warframedamagelab` so existing OS-specific user data stays in the same directory. New desktop installs use the Polaria product name and database filename.

On app startup the indexer compares the source-manifest hashes and its own indexer version. It rebuilds the searchable tables only when either changes. The Arcane classification fix increments that version so an existing local database is refreshed on next startup. User-specific app data is kept outside the repository; the CLI database is a reproducible local convenience.

## Commands

From the repository root:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- db-index
cargo run --manifest-path rust-engine/Cargo.toml -- db-index /tmp/warframe-index.sqlite3
cargo run --manifest-path rust-engine/Cargo.toml -- db-search 'fresh havoc'
cargo run --manifest-path rust-engine/Cargo.toml -- db-search 'Nova Molecular Prime'
```

The desktop header has a global search field with category filtering. Selecting a result opens its indexed JSON record and source snapshot label. The Tauri calculator reads indexed SQLite records for its loadout pickers, compatible mod lists, weapon attack profiles, Incarnon data, and first-hit case construction. The standalone CLI still reads the pinned files directly when generating cases; both paths use the same Rust calculation code and snapshot data. Arbitrary search results are not converted into editable builds.

## Current database tables

- `entities` stores the indexed records and source category.
- `entity_search` is the SQLite FTS5 index used for prefix search.
- `sources` stores the source manifests and hashes attached to the indexed data.
- `saved_builds`, `reference_scenarios`, and `damage_observations` establish the schema for persistent builds and comparison evidence; these workflows are not connected to the UI yet.
- `app_meta` stores schema/indexer versions and the source fingerprint.

## Limits

This indexes fields that are present in the pinned data; it does not create missing formulas or mechanics. Descriptions and translated effects still need review, and a record being searchable does not mean the simulator models it. The source set currently lacks complete companion combat data, full ability behavior, and some weapon alternate-mode details. See [coverage and known gaps](COVERAGE.md). The app's current loadout editor still keeps build edits in memory; durable build saving is a follow-up feature.

## Riven support

The Riven attribute catalog is stored in `data/weapon-wiki/riven-stats.json`, pinned by the weapon Wiki manifest, indexed as `riven_stat`, and served to the desktop UI from SQLite. The user enters the values displayed on their own Riven; no random roll or weapon-specific disposition is inferred. This matches the current game update: official Update 44.1.3 removed weapon-specific Riven dispositions and normalized all Riven value ranges to the former 1.2 multiplier. The catalog currently applies base damage, critical chance, critical damage, multishot, status chance, fire rate, reload speed, headshot damage, elemental and physical damage, and faction damage. Other catalogued attributes are marked as not calculated and do not affect the damage result.

Riven configuration is per weapon for the current app session. It occupies the eighth weapon slot, has an editable rank and polarity for the capacity preview, and its supported traits are passed into the same SQLite-backed damage calculation as the rest of the build. Riven loadout persistence across app restarts is not implemented yet.
