# Warframe Damage Lab desktop app

## Run in development

From this directory:

```sh
npm install
npm run tauri dev
```

The desktop app calls the local Rust engine directly. Its bundled catalog snapshot is read from `../rust-engine/data/normalized/` during development.

## Build a desktop package

```sh
npm run tauri build
```

Tauri packages the normalized weapon/mod catalog, enemy catalog, and their manifest from `../rust-engine/data/normalized/` into the app resources. The packaged app uses those files without needing the source checkout.

## Current screen

- Pick a weapon and enemy, enemy level, Steel Path, body/head hit, and normal, forced non-critical, or forced critical hit behavior.
- Equip up to eight supported weapon mods and choose their ranks.
- Set each slot polarity, weapon rank, mastery rank, and Orokin Catalyst state for a capacity preview.
- For melee weapons, choose combo hit, slide attack, radial slam, heavy attack, or radial heavy slam when present in Public Export; radial range and heavy wind-up are shown.
- For Arca Titron slams, set 0–5 Slam Capacitor charges and the heavy attack combo tier. Each charge adds 250% slam damage and 2 m radial range; the guaranteed Electricity proc is displayed separately.
- Calculate a seeded first-hit result with the Rust engine and inspect its model limitations.

The capacity preview is approximate. Mod compatibility, duplicate restrictions, and special capacity rules are not enforced. Melee attack damage uses each exported attack total and damage-type composition. Arca Titron slams deal Electricity damage, and Slam Capacitor is additive with base-damage mods. Heavy attacks use the selected combo multiplier; at 0 combo this is 1×, while Ready Steel's +24 initial combo starts at 2×. Stance combo-specific multipliers, radial multi-target/falloff behavior, and accurate heavy attack timing are not modeled. Arca Titron Electricity ticks are simulated against one target; proc chaining is not modeled. The simulator still omits several game mechanics; its limitation list is included with every result. A headshot uses the editable multiplier shown in the screen, not an enemy-specific head hitbox profile.

## Refresh data

Use the existing Rust data updater from the repository root:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- update-data
```

To regenerate normalized catalogs from the already saved raw snapshot without downloading anything, run:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- normalize-cached
```

Rebuild the desktop package after refreshing data to include the new snapshot.
