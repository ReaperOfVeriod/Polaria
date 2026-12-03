# Polaria - THIS IS HEAVILY WIP.

An independent Warframe data pipeline and damage simulation engine written in Rust, with a Svelte and Tauri desktop interface. The simulator is an early MVP and does not claim exact in-game parity.

## Requirements

- Rust toolchain compatible with the crate's edition and dependencies
- Network access only when refreshing the Public Export and enemy wiki snapshots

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

`update-data` downloads the current Digital Extremes Public Export files and WARFRAME Wiki enemy stat modules, records revision identifiers and SHA-256 hashes, and regenerates the normalized catalogs. The exact downloaded snapshots are stored in `rust-engine/data/`; their manifests identify source versions and hashes. Refreshing replaces those snapshots, so preserve or copy them first when you need to retain a historical data version.

`list-enemies` shows named targets from the local enemy catalog. `make-case` creates a weapon scenario against a named enemy; omit `--mod` for an unmodded case. `--level` is the enemy's displayed in-game level; `--steel-path` applies the 2.5× health/shield modifiers without adding 100 to the entered level. Steel Path no longer increases enemy armor. The case records source base stats and calculated level stats. Enemies with special mission rules, boss attenuation, or exceptional Steel Path health bonuses may need additional scenario rules.

The local SQLite index makes the pinned weapons, mods, frames, abilities, enemies, companions, Incarnon perks, and other included exports searchable from the app header or with `db-search`. See [the database guide](docs/DATABASE.md) for indexed categories, locations, and limitations. Kuva, Tenet, and Coda copies also accept a 25–60% Valence element and can be set to rank 40; their innate Public Export damage remains part of the weapon profile. See [adversary weapon coverage](docs/ADVERSARY_WEAPONS.md) for implemented behavior and remaining weapon-specific quirks.

Weapon builds can include a configurable Riven. Enter the trait values shown on your equipped Riven; supported damage effects feed into the SQLite-backed first-hit simulation. Current disposition and unsupported-stat limits are documented in the database guide.

Repeat `--mod 'Name=Rank'` to add ranked mods; rank zero is unranked, and the rank ceiling comes from Public Export. The implementation supports base damage, critical chance/damage, status chance, multishot, fire rate, melee attack speed/damage, and one elemental damage type. Where same-name Beginner/Intermediate/Expert records exist, it prefers the standard mod record. Combined elements, conditional/unique mechanics, capacity/polarity validation, and several specialized bonuses are not implemented; unsupported mod stats fail with an error instead of being silently ignored.

## Current simulator scope

The engine models basic firing cadence, simple magazine reloads, multishot sampling, supported ranked weapon mod stats, critical hits, direct damage into overguard/shields/health, basic armor reduction and weapon damage quantization, selected faction damage modifiers, weighted status selection, and simplified Slash/Heat/Electricity damage over time. Melee weapons expose Public Export combo/slide/radial slam/heavy attack totals, radius, and heavy wind-up via `list-attacks` and the desktop attack selector. Aerial slam options are radial only. Arca Titron slam modes use their Electricity damage profile and expose a 0–5 Slam Capacitor charge count plus a heavy attack combo multiplier; each charge adds +250% damage and +2 m radial range, stacks additively with base-damage mods, is consumed by a slam, and applies the guaranteed Electricity proc. Electricity ticks against one target are included. Stance combo details, chained Electricity damage to nearby enemies, radial falloff/multi-target results, and exact attack timing are not modeled.

Soma Prime Incarnon Form is available as a separate fire mode when its adapter is enabled in the weapon screen. The form uses the locally pinned Wiki weapon-module profile: 18 damage per pellet, eight pellets per shot, 10% critical chance, 3.4× critical multiplier, 3% status chance per pellet, and 7 fire rate. Its Evolution II and IV damage-related choices and Evolution III Rapid Reinforcement are configurable; Fatal Affliction accepts explicit target status types. Hata-Satya, punch-through, shield rewards, Incarnon charge/magazine transitions, transformation timing, base-form spool-up, and non-damage handling/accuracy effects remain unsupported. The Wiki profile has a separate manifest from the Public Export; see [weapon-wiki data notes](rust-engine/data/weapon-wiki/README.md).

It does not yet model all elemental and faction matchups, most forced procs, status interactions and stacking, armor stripping, mod effects, detailed buffs and conditionals, radial multi-target/falloff behavior, stance-specific melee combo multipliers, exact heavy attack timing, exact ammo/reload rules, or all firing modes. See [rust-engine/README.md](rust-engine/README.md) for details.

For a subsystem-by-subsystem account of implemented behavior, gaps, and the order for closing them, see [docs/COVERAGE.md](docs/COVERAGE.md). Run the representative regression scenarios using [docs/TESTING.md](docs/TESTING.md), and follow [CONTRIBUTING.md](CONTRIBUTING.md) for branch, verification, staging, and commit conventions.

## Desktop loadout editor

From `desktop/`, install the JavaScript dependencies once with `npm install`, then launch the local Tauri app with `npm run tauri dev`. The left loadout rail opens separate Warframe, primary, secondary, melee, companion, Focus, Parazon, Damage Simulation, and Saved Loadouts screens. Damage Simulation selects which equipped weapon to calculate and exposes enemy, level, Steel Path, body/head, critical-hit, and effect-inclusion controls. Weapon and Warframe mod rows include rank, slot polarity, and capacity previews. Named loadouts save the full build to the local SQLite database and persist between app sessions; see [docs/LOADOUTS.md](docs/LOADOUTS.md).

The Warframe screen displays its four base ability names from Public Export. Each slot can keep that ability or replace one slot with a currently modeled Helminth choice: Roar, Eclipse, Nourish, or Xata's Whisper. The editor applies the game's damage-buff slot restrictions for Roar, Eclipse, and Xata's Whisper. Nova's passive is shown. When Nova still has Molecular Prime, its primed-target condition appears on the Damage Simulation screen; enabling it applies +100% damage vulnerability (2× damage), and switching Warframes or replacing Molecular Prime clears it. The passive's Health/Energy Orb drops and Molecular Prime's death explosions are not simulated. Active supported effects also include native Vex Armor Fury, selected weapon-infusion augments, Growing Power, Steel Charge, Ready Steel, Corrosive Projection, Arcane Fury, Arcane Avenger, Tenacious Bond, and manually entered buffs. Ability presets use maximum ability-rank values and user-selected active states. Other abilities can be shown as the Warframe's base ability, but their effects are not simulated yet. Other Warframe mods, shards, arcanes, companion effects, Focus passives, and Parazon effects are not inferred automatically. Treat outputs as the current model's estimate and inspect its calculation breakdown and limitations before comparing with in-game numbers.

## Smoke result

`results/braton-public-smoke.json` is a reproducible 3-seed Braton smoke run created from `work/braton-public.json` using seed `20261130`. It validates the current Rust data-to-simulation pipeline only; it is not a parity or build-optimization result.

## Data terms

Weapon and mod catalogs are derived from Digital Extremes' Public Export. Enemy base stats are sourced from WARFRAME Wiki modules. The Wiki licensing page says Module/MediaWiki code contributions are CC BY-SA 3.0 unless otherwise stated, while its site footer identifies CC BY-NC-SA 3.0 for site content; keep attribution and review [the Wiki licensing terms](https://wiki.warframe.com/w/WARFRAME_Wiki:Licensing) before redistribution.

## License

Polaria's original software code is licensed under the GNU Affero General Public License, version 3 only; see [LICENSE](LICENSE). Third-party dependencies and bundled assets keep their own licenses. In particular, `desktop/static/mod-assets/LICENSE` covers the WFCD assets in that directory, while the Warframe Maker card layers and Warframe game artwork/data have separate provenance and terms documented in [the asset notes](desktop/static/mod-assets/README.md). The AGPL license for Polaria's code does not relicense those materials.
