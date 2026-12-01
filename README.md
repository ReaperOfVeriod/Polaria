# Warframe Damage Lab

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
cargo run --manifest-path rust-engine/Cargo.toml -- list-attacks Skana
cargo run --manifest-path rust-engine/Cargo.toml -- make-case 'Arca Titron' --enemy Lancer --level 50 --attack heavy_slam_radial --slam-charges 0 --combo-multiplier 1 --output work/titron-unmodded.json
cargo run --manifest-path rust-engine/Cargo.toml -- make-case Braton --enemy Lancer --level 1 --seconds 10 --output work/braton-vs-lancer.json
cargo run --manifest-path rust-engine/Cargo.toml -- make-case Braton --enemy Lancer --level 50 --mod 'Serration=10' --mod 'Stormbringer=5' --output work/braton-modded.json
cargo run --manifest-path rust-engine/Cargo.toml -- work/braton-vs-lancer.json 20 20261130 results/braton-vs-lancer.json
```

`update-data` downloads the current Digital Extremes Public Export files and WARFRAME Wiki enemy stat modules, records revision identifiers and SHA-256 hashes, and regenerates the normalized catalogs. The exact downloaded snapshots are stored in `rust-engine/data/`; their manifests identify source versions and hashes. Refreshing replaces those snapshots, so preserve or copy them first when you need to retain a historical data version.

`list-enemies` shows named targets from the local enemy catalog. `make-case` creates a weapon scenario against a named enemy; omit `--mod` for an unmodded case. `--level` is the normal-path mission level; `--steel-path` adds the usual 100 enemy levels and 2.5× health/shield modifiers. The case records source base stats and calculated level stats. Enemies with special mission rules, boss attenuation, or exceptional Steel Path health bonuses may need additional scenario rules.

Repeat `--mod 'Name=Rank'` to add ranked mods; rank zero is unranked, and the rank ceiling comes from Public Export. The implementation supports base damage, critical chance/damage, status chance, multishot, fire rate, melee attack speed/damage, and one elemental damage type. Where same-name Beginner/Intermediate/Expert records exist, it prefers the standard mod record. Combined elements, conditional/unique mechanics, capacity/polarity validation, and several specialized bonuses are not implemented; unsupported mod stats fail with an error instead of being silently ignored.

## Current simulator scope

The engine models basic firing cadence, simple magazine reloads, multishot sampling, supported ranked weapon mod stats, critical hits, direct damage into overguard/shields/health, basic armor reduction and weapon damage quantization, selected faction damage modifiers, weighted status selection, and simplified Slash/Heat/Electricity damage over time. Melee weapons expose Public Export combo/slide/radial slam/heavy attack totals, radius, and heavy wind-up via `list-attacks` and the desktop attack selector. Aerial slam options are radial only. Arca Titron slam modes use their Electricity damage profile and expose a 0–5 Slam Capacitor charge count plus a heavy attack combo multiplier; each charge adds +250% damage and +2 m radial range, stacks additively with base-damage mods, is consumed by a slam, and applies the guaranteed Electricity proc. Electricity ticks against one target are included. Stance combo details, chained Electricity damage to nearby enemies, radial falloff/multi-target results, and exact attack timing are not modeled.

It does not yet model all elemental and faction matchups, most forced procs, status interactions and stacking, armor stripping, mod effects, detailed buffs and conditionals, radial multi-target/falloff behavior, stance-specific melee combo multipliers, exact heavy attack timing, exact ammo/reload rules, or all firing modes. See [rust-engine/README.md](rust-engine/README.md) for details.

## Smoke result

`results/braton-public-smoke.json` is a reproducible 3-seed Braton smoke run created from `work/braton-public.json` using seed `20261130`. It validates the current Rust data-to-simulation pipeline only; it is not a parity or build-optimization result.

## Data terms

Weapon and mod catalogs are derived from Digital Extremes' Public Export. Enemy base stats are sourced from WARFRAME Wiki modules. The Wiki licensing page says Module/MediaWiki code contributions are CC BY-SA 3.0 unless otherwise stated, while its site footer identifies CC BY-NC-SA 3.0 for site content; keep attribution and review [the Wiki licensing terms](https://wiki.warframe.com/w/WARFRAME_Wiki:Licensing) before redistribution.
