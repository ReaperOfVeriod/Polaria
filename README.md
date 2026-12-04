# Polaria - THIS IS HEAVILY WIP.

An independent Warframe data pipeline and damage simulation engine written in Rust, with a Svelte and Tauri desktop interface. The simulator is an early MVP and does not claim exact in-game parity.

## Requirements

- Rust toolchain compatible with the crate's edition and dependencies
- Network access only when refreshing source snapshots or fetching the pinned Polaria-data artifact

## Quick start

Run these commands from the repository root:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- update-data
cargo run --manifest-path rust-engine/Cargo.toml -- list-weapons
cargo run --manifest-path rust-engine/Cargo.toml -- list-enemies
cargo run --manifest-path rust-engine/Cargo.toml -- db-index
cargo run --manifest-path rust-engine/Cargo.toml -- db-search 'Fresh Havoc'
cargo run --manifest-path rust-engine/Cargo.toml -- list-attacks Skana
cargo run --manifest-path rust-engine/Cargo.toml -- make-case 'Arca Titron' --enemy Lancer --level 50 --attack heavy_slam_radial --slam-charges 0 --combo-multiplier 1 --output work/titron-unmodded.json
cargo run --manifest-path rust-engine/Cargo.toml -- make-case Braton --enemy Lancer --level 1 --seconds 10 --output work/braton-vs-lancer.json
cargo run --manifest-path rust-engine/Cargo.toml -- make-case Braton --enemy Lancer --level 50 --mod 'Serration=10' --mod 'Stormbringer=5' --output work/braton-modded.json
cargo run --manifest-path rust-engine/Cargo.toml -- work/braton-vs-lancer.json 20 20261130 results/braton-vs-lancer.json
```

The desktop consumes the immutable Polaria-data artifact pinned in `polaria-data.lock.json`; it does not rebuild or refresh that catalog at startup. `python3 scripts/fetch_data_artifact.py` downloads and verifies the pinned artifact for a local desktop build. The Rust CLI's legacy `update-data` flow still refreshes local Public Export/Wiki snapshots for CLI workflows; it is separate from the Polaria-data release pipeline. Source revisions and hashes are recorded in the associated manifests.

`list-enemies` shows named targets from the local enemy catalog. `make-case` creates a weapon scenario against a named enemy; omit `--mod` for an unmodded case. `--level` is the enemy's displayed in-game level; `--steel-path` applies the 2.5× health/shield modifiers without adding 100 to the entered level. Steel Path no longer increases enemy armor. The case records source base stats and calculated level stats. Enemies with special mission rules, boss attenuation, or exceptional Steel Path health bonuses may need additional scenario rules.

The local SQLite index makes the pinned weapons, mods, frames, abilities, enemies, companions, Incarnon perks, and other included exports searchable from the app header or with `db-search`. See [the database guide](docs/DATABASE.md) for indexed categories, locations, and limitations. Kuva, Tenet, and Coda copies also accept a 25–60% Valence element and can be set to rank 40; their innate Public Export damage remains part of the weapon profile. See [adversary weapon coverage](docs/ADVERSARY_WEAPONS.md) for implemented behavior and remaining weapon-specific quirks.

Weapon builds can include a configurable Riven. Enter the trait values shown on your equipped Riven; supported damage effects feed into the SQLite-backed first-hit simulation. Current disposition and unsupported-stat limits are documented in the database guide.

Repeat `--mod 'Name=Rank'` to add ranked mods; rank zero is unranked, and the rank ceiling comes from Public Export. The implementation supports base damage, critical chance/damage, status chance, multishot, fire rate, melee attack speed/damage, and one elemental damage type. Where same-name Beginner/Intermediate/Expert records exist, it prefers the standard mod record. Combined elements, conditional/unique mechanics, capacity/polarity validation, and several specialized bonuses are not implemented; unsupported mod stats fail with an error instead of being silently ignored.

## Current simulator scope

The strongest coverage is direct weapon damage and common status behavior, including elemental combinations, critical hits, faction modifiers, shields/Overguard, Viral, Tau, Corrosive, Heat, Magnetic, and several damage-over-time effects. Galvanized Chamber now simulates kill-triggered Multishot stacks over a configured sequence of targets. Melee, Incarnon, Arcanes, Warframe effects, companions, and other loadout systems range from profile data and editable configuration to specific modeled effects; availability in the UI is not a claim that the effect is calculated. For the authoritative subsystem-by-subsystem account, see [simulation coverage](docs/COVERAGE.md), [damage model](docs/DAMAGE_MODEL.md), and [testing/reference cases](docs/TESTING.md) and [docs/REFERENCE-CASES.md](docs/REFERENCE-CASES.md).

For a subsystem-by-subsystem account of implemented behavior, gaps, and the order for closing them, see [docs/COVERAGE.md](docs/COVERAGE.md). Run the representative regression scenarios using [docs/TESTING.md](docs/TESTING.md), and follow [CONTRIBUTING.md](CONTRIBUTING.md) for branch, verification, staging, and commit conventions.

## Desktop loadout editor

From `desktop/`, install the JavaScript dependencies once with `npm install`, then launch the local Tauri app with `npm run tauri dev`. The left loadout rail opens separate Warframe, primary, secondary, melee, companion, Focus, Parazon, Damage Simulation, and Saved Loadouts screens. Damage Simulation selects which equipped weapon to calculate and exposes enemy, level, Steel Path, body/head, critical-hit, and effect-inclusion controls. Weapon and Warframe mod rows include rank, slot polarity, and capacity previews. Named loadouts save the full build to the local SQLite database and persist between app sessions; see [docs/LOADOUTS.md](docs/LOADOUTS.md).

The Warframe screen displays the four exported abilities and evaluates imported Wiki ability-scaling expressions for tooltips. A small subset of abilities and loadout bonuses affects combat calculations; most abilities and loadout effects remain data/display-only or require a manually configured state. Check [loadout coverage](docs/COVERAGE.md) and [loadout notes](docs/LOADOUTS.md) for exact support. Treat outputs as the current model's estimate until a matching controlled reference case is recorded and verified.

## Smoke result

`results/braton-public-smoke.json` is a reproducible 3-seed Braton smoke run created from `work/braton-public.json` using seed `20261130`. It validates the current Rust data-to-simulation pipeline only; it is not a parity or build-optimization result.

## Data terms

Weapon and mod catalogs are derived from Digital Extremes' Public Export. Enemy base stats are sourced from WARFRAME Wiki modules. The Wiki licensing page says Module/MediaWiki code contributions are CC BY-SA 3.0 unless otherwise stated, while its site footer identifies CC BY-NC-SA 3.0 for site content; keep attribution and review [the Wiki licensing terms](https://wiki.warframe.com/w/WARFRAME_Wiki:Licensing) before redistribution.

## License

Polaria's original software code is licensed under the GNU Affero General Public License, version 3 only; see [LICENSE](LICENSE). Third-party dependencies and bundled assets keep their own licenses. In particular, `desktop/static/mod-assets/LICENSE` covers the WFCD assets in that directory, while the Warframe Maker card layers and Warframe game artwork/data have separate provenance and terms documented in [the asset notes](desktop/static/mod-assets/README.md). The AGPL license for Polaria's code does not relicense those materials.
