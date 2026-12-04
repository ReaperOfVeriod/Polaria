# Local game-data database

The app reads a versioned, immutable SQLite game-data artifact built by [Polaria-data](https://github.com/ReaperOfVeriod/Polaria-data). This separates reviewed upstream snapshots and their provenance from the app and from user-owned data. The currently pinned release is recorded in `polaria-data.lock.json` (Polaria-data `v0.4.0`, engine schema 4). The desktop opens the bundled catalog read-only and requires no indexing at startup; older v1 local indexes are a compatibility path for the legacy CLI, not the desktop's source of truth.

## What is indexed

The global search covers normalized weapons, mods, Warframes and abilities, companions, Wiki enemy records, Incarnon profiles and evolution perks, exported companion items, all rank-stat Arcane records (including Primary, Secondary, and Melee Arcanes), relics, Focus upgrades, regions, Railjack weapons, mod sets, avionics, and the raw Warframe export entries. Payloads are retained as JSON so the full source-backed fields can be inspected from a result. Weapon Arcane choices load their rank stats from this SQLite index. Mod records also retain rarity and Public Export artwork URLs, allowing the desktop card view to show exported artwork with rank-specific stats from SQLite. Artwork loads from the Public Export CDN; the card text and loadout controls remain available if the images cannot be reached. Slot compatibility is assigned by the app from the Arcane collection/type: Primary (15 records, including Bow-only and Shotgun-only entries), Secondary (17, including Cascadia and Conjunction entries), and Melee (12). The December 1, 2026 snapshot builds 9,721 searchable records before the indexer reclassifies the rank-stat Arcane records that were previously counted as relics.

## Where it lives

- Game data: the bundled `engine-data/polaria-data.sqlite3` when present. For development, run `python3 scripts/fetch_data_artifact.py` to download and verify the release pinned in `polaria-data.lock.json` into `rust-engine/data/release/`. Runtime selection order is explicit `POLARIA_DATA_DB`, explicit `POLARIA_DATA_DIR`, the development pinned release, the bundled release, then legacy indexes. The old `data/ability-scaling.sqlite3` is fallback-only; it must not shadow the schema-v4 release. Set `POLARIA_DATA_DB` to a custom artifact or `POLARIA_DATA_DIR` to a Polaria-data checkout to override it.
- User data: Tauri's OS-specific application data directory as `polaria-user.sqlite3`. Saved loadouts and future user-owned records live here, separate from the read-only game catalog.
- Legacy CLI index: `rust-engine/data/local-index.sqlite3` remains available for the existing indexing CLI and compatibility fallback.

The Tauri application identifier remains `com.reaper.warframedamagelab`, preserving the existing OS-specific user-data directory. On first launch with the split storage, saved builds and related user tables are copied idempotently from the previous combined database; the original file is left in place.

Warframe base stats are currently read from the bundled/development Digital Extremes Public Export JSON, while abilities, Wiki scaling, and Focus catalogs come from the selected SQLite artifact. This is a known source-coherence gap: these inputs need to move into the same versioned Polaria-data database so one selected release fully determines the game catalog.

For local development with the pinned private release, authenticate with `gh auth login`, then fetch the artifact and start the app:

```sh
python3 scripts/fetch_data_artifact.py
cd desktop
npm run tauri dev
```

Run the same fetch step before `npm run tauri build`; Tauri includes that verified database as a resource. The release is private. Public artifact releases remain disabled pending the data repository's source and redistribution review.

## Commands

From the repository root:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- db-index
cargo run --manifest-path rust-engine/Cargo.toml -- db-index /tmp/warframe-index.sqlite3
cargo run --manifest-path rust-engine/Cargo.toml -- db-search 'fresh havoc'
cargo run --manifest-path rust-engine/Cargo.toml -- db-search 'Nova Molecular Prime'
POLARIA_DATA_DB=/path/to/polaria-data.sqlite3 cargo run --manifest-path rust-engine/Cargo.toml -- db-search 'Nova Molecular Prime'
```

The desktop header has a global search field with category filtering. Selecting a result opens its indexed JSON record and source snapshot label. The Tauri calculator reads indexed SQLite records for its loadout pickers, compatible mod lists, weapon attack profiles, Incarnon data, and first-hit case construction. The standalone CLI still reads the pinned files directly when generating cases; both paths use the same Rust calculation code and snapshot data. Arbitrary search results are not converted into editable builds.

## Database boundaries

The current game-data artifact uses typed tables such as `weapons`, `mods`, `warframes`, `warframe_stats`, `abilities`, `ability_scalings`, `enemies`, `arcanes`, `focus_schools`, `focus_nodes`, and `search_documents`, plus source manifests. The engine supports schemas v1–v5. Schema v5 places Warframe base stats in the same versioned database as the Warframe and ability records; the app retains a Public Export fallback for older pinned artifacts. The old v1 `entities` and `entity_search` schema remains readable for compatibility and powers the legacy index CLI.

The separate user database owns `saved_builds`, `reference_scenarios`, and `damage_observations`; it does not contain game catalogs or source manifests.

## Limits

This indexes fields that are present in the pinned data; it does not create missing formulas or mechanics. Descriptions and translated effects still need review, and a record being searchable does not mean the simulator models it. The source set currently lacks complete companion combat data, full ability behavior, and some weapon alternate-mode details. See [coverage and known gaps](COVERAGE.md). Loadout edits are held in app state until the user saves them as a named build; named-build persistence is implemented in the separate user database and described in [LOADOUTS.md](LOADOUTS.md).

## Riven support

The Riven attribute catalog is stored in `data/weapon-wiki/riven-stats.json`, pinned by the weapon Wiki manifest, indexed as `riven_stat`, and served to the desktop UI from SQLite. The user enters the values displayed on their own Riven; no random roll or weapon-specific disposition is inferred. This matches the current game update: official Update 44.1.3 removed weapon-specific Riven dispositions and normalized all Riven value ranges to the former 1.2 multiplier. The catalog currently applies base damage, critical chance, critical damage, multishot, status chance, fire rate, reload speed, headshot damage, elemental and physical damage, and faction damage. Other catalogued attributes are marked as not calculated and do not affect the damage result.

Riven configuration is per weapon for the current app session. It occupies the eighth weapon slot, has an editable rank and polarity for the capacity preview, and its supported traits are passed into the same SQLite-backed damage calculation as the rest of the build. Riven loadout persistence across app restarts is not implemented yet.
