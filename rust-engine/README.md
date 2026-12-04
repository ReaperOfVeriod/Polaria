# Polaria simulation engine

Independent Rust implementation. It consumes normalized Public Export data, prepares weapon cases with a supported subset of ranked mods, and runs a deliberately incomplete event simulation. It has no dependency on a website calculator runtime.

## Run

From the repository root:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- update-data
cargo run --manifest-path rust-engine/Cargo.toml -- list-attacks Skana
cargo run --manifest-path rust-engine/Cargo.toml -- make-case 'Arca Titron' --enemy Lancer --level 50 --attack heavy_slam_radial --slam-charges 0 --combo-multiplier 1 --output work/titron-unmodded.json
cargo run --manifest-path rust-engine/Cargo.toml -- make-case Braton --enemy Lancer --level 1 --output work/braton-vs-lancer.json
cargo run --manifest-path rust-engine/Cargo.toml -- make-case Braton --enemy Lancer --level 50 --mod 'Serration=10' --mod 'Stormbringer=5' --output work/braton-modded.json
cargo run --manifest-path rust-engine/Cargo.toml -- work/braton-vs-lancer.json 3 20261130
```

Optional fourth CLI argument writes JSON to a file. Input can be a generated case or a simulation input object.

## Current coverage

Basic firing cadence, simple magazine reloads, multishot sampling, supported ranked weapon mod stats, Punch Through tracking, critical hits, direct damage into overguard/shields/health, current basic armor reduction, weapon damage quantization, the documented faction modifier table, Toxin shield bypass, per-type armored-health minimum damage, weighted status rolls including multiple procs above 100%, Viral health amplification, Corrosive armor reduction, Magnetic damage amplification against Shields and Overguard, timed Heat armor stripping, status-duration scaling for modeled status effects, and basic Slash/Heat/Toxin DoT. This is not a feature-complete Warframe simulator and makes no broad parity claim. It omits combined elemental mod ordering, enemy-specific damage exceptions, forced procs outside explicit weapon support, many status interactions and control-immunity cases, exact DoT element/seed edge cases, Heat inheritance, detailed buffs/conditionals, AoE, weapon-specific logic, and exact reload/ammo rules. Punch Through is reported as a weapon stat but does not change single-target damage. Headshot chance defaults to zero unless explicitly provided as a fraction in `simulationParams.headshotChance` or `enemyConfig.headshotAccuracy`. `limitations` is included in each output. See [`docs/DAMAGE_MODEL.md`](../docs/DAMAGE_MODEL.md) for rule order, sources, scenario evidence, and the open damage gaps.

Repeat `--mod 'Name=Rank'` for each installed mod; rank zero is unranked. The max rank and displayed effects are read from the pinned Public Export snapshot. Supported effects include base damage, critical chance, critical damage, status chance and duration, multishot, fire rate, Punch Through, and elemental damage types. Combined elements, conditional/unique mechanics, capacity/polarity validation, and several specialized bonuses are not implemented. Unsupported mod stats fail explicitly.

## Data ingestion

A pinned Digital Extremes Public Export snapshot is in `data/public-export/`. WARFRAME Wiki enemy stat modules and their parsed records are in `data/enemy-wiki/`; normalized enemy data is in `data/normalized/enemies.json`.

Refresh both source snapshots, record file hashes and wiki revision IDs, and regenerate both normalized catalogs with the Rust executable:

The source files can also be loaded into a local SQLite FTS5 index for broad lookup. Run `cargo run --manifest-path rust-engine/Cargo.toml -- db-index` to create or refresh it, then use `db-search <terms...>`. The SQLite index is derived and ignored by Git; the JSON/XML/Wiki snapshots and manifests remain the pinned source of truth. See [`docs/DATABASE.md`](../docs/DATABASE.md).

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- update-data
```

List available named enemies, then create and run a weapon case against one (omit `--mod` for an unmodded case):

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- list-weapons
cargo run --manifest-path rust-engine/Cargo.toml -- list-enemies
cargo run --manifest-path rust-engine/Cargo.toml -- make-case Braton --enemy Lancer --level 1 --seconds 10 --output work/braton-vs-lancer.json
cargo run --manifest-path rust-engine/Cargo.toml -- work/braton-vs-lancer.json 20 20261130
```

`--level` is the enemy's displayed in-game level. `--steel-path` applies the standard 2.5× health/shield modifiers without adding 100 to the entered level; Steel Path no longer increases enemy armor. Wiki base armor values below 200 are raised to the current 200 minimum after level scaling, and scaled armor is capped at 2,700. The generated case embeds the enemy's source base stats, scaled stats, wiki module, and source manifest.

The enemy modules preserve base health, shields, armor, overguard, faction, base level, and available Eximus/Steel Path fields. Special boss damage attenuation, mission-specific modifiers, Eximus variants, and health-type damage rules are not all implemented yet. Do not treat every generated case as a complete description of every in-game variant. Keep raw snapshots and normalized catalogs together using their manifests.

The weapon catalog includes Public Export melee combo-hit, slide, slam direct/radial, heavy attack, and heavy slam direct/radial damage, plus listed radius, range, follow-through, combo duration, and wind-up values. `list-attacks <weapon>` displays those available attack modes. `make-case` accepts `--attack <mode>`; mode names can be copied from `list-attacks`. For Arca Titron slam modes, `--slam-charges 0..5` models the +250% damage and +2 m radial range per charge, the charge consumption on a slam, and its forced Electricity proc. `--combo-multiplier 1..12` models the heavy-attack combo tier (set 2 for a 2× combo tier, such as 24 Initial Combo). Electricity's instant tick and five subsequent one-second ticks are simulated against one target. The desktop app offers these same inputs. Stance-specific combo attacks, status chaining to nearby enemies, full radial multi-target/falloff, and exact attack timing remain limitations.

Soma Prime's Incarnon form is a separately sourced mode in `data/weapon-wiki/incarnon-profiles.json`; `list-attacks 'Soma Prime'` shows it as `incarnon_form`. The Desktop builder offers its form, the supported damage-relevant Evolution II/IV choices, Rapid Reinforcement reload speed, and target status selections for Fatal Affliction. See `data/weapon-wiki/README.md` for source and snapshot details. Other weapons' Incarnon profiles are not present yet.

The mod catalog preserves rank display strings and compatibility metadata. The current supported subset converts base damage, critical chance/damage, status chance, multishot, fire rate, melee attack speed/damage, and one elemental damage type into stat changes. It does not convert arbitrary mod effects.

Project data tooling and simulator are implemented in Rust. `update-data` retrieves current upstream snapshots, so use the committed raw files and manifests when you need the exact already-pinned versions rather than refreshing to the newest ones.

Enemy data is derived from WARFRAME Wiki modules. Its licensing page says Module/MediaWiki code contributions are CC BY-SA 3.0 unless otherwise stated, while its site footer identifies CC BY-NC-SA 3.0 for site content. Preserve attribution and review [the Wiki licensing terms](https://wiki.warframe.com/w/WARFRAME_Wiki:Licensing) before redistribution.
