# Weapon Arcane compatibility and damage coverage

This register is checked against the pinned Public Export rank tables and the WARFRAME Wiki Arcane Enhancement category as of the local source snapshot. It separates “fits this slot” from “the current damage model applies its effect.” The UI keeps unsupported choices visible and names the gap; it does not silently pretend the effect was calculated.

## Slot compatibility

The indexed weapon Arcane inventory has 44 records:

| Slot | Records | Additional compatibility |
| --- | ---: | --- |
| Primary | 15 | Longbow Sharpshot is Bow-only; Shotgun Vendetta is Shotgun-only. |
| Secondary | 17 | Includes Cascadia Arcanes and Conjunction Voltage. |
| Melee | 12 | Melee Arcanes only; Zaw Exodia Arcanes are separate. |

The app gets rank values from `ExportRelicArcane_en.json` through SQLite. The slot/type exceptions are explicit in `database::weapon_arcane_compatibility`; bow and shotgun restrictions use weapon-class metadata from the normalized weapon catalog.

## Damage effects currently represented

The calculator applies these damage-relevant effects when the user supplies a current stack/condition snapshot:

- Primary and Secondary Merciless, Deadhead, and Dexterity: configured damage stacks; Merciless reload speed and Deadhead headshot multiplier are also included. Kill triggers, timers, decay, recoil and other utility stats are outside the current model.
- Primary Frostbite and Blight: configured Critical Damage and Multishot stacks.
- Primary Crux: configured Status Chance stacks; ammo efficiency is not modeled.
- Cascadia Flare: configured damage stacks.
- Cascadia Overcharge: critical chance while its overshield condition is marked active.
- Cascadia Accuracy: weak-point critical chance while its roll buff is marked active.
- Secondary Shiver: configured target Cold stacks as the Arcane's damage-vulnerability bonus.
- Melee Exposure: configured Corrosive damage stacks.
- Melee Animosity: configured critical chance on Heavy Attacks.
- Melee Retaliation: configured 200-current-Shield steps as melee damage; overshield halving is not inferred.
- Melee Careen: configured frozen-target damage multiplier.
- Melee Assimilation: configured active shield-break damage bonus on Heavy Attacks.

These are scenario snapshots, not full trigger simulations. Effects whose state is configured manually are held constant during the combat simulation. The rank data can include utility lines beyond these damage stats; the UI and notes must not imply that every line on an Arcane is simulated.

## Indexed, but damage effect not yet modeled

| Slot | Arcane | Main missing behavior |
| --- | --- | --- |
| Primary | Primary Bulwark | Player armor input and armor-to-damage formula. |
| Primary | Primary Compression | Aim state, explosion-radius reduction and its per-meter damage scaling. |
| Primary | Primary Debilitate | Splitting a combined proc after the target reaches ten stacks. |
| Primary | Primary Exhilarate | Impact-proc energy restoration (no direct hit damage). |
| Primary | Primary Obstruct | Magnetic-proc weapon jam (no direct hit damage). |
| Primary | Primary Overcharge | Energy-based Multishot and energy threshold. |
| Primary | Primary Plated Round | Reload-state ammunition calculation and timed damage bonus. |
| Primary | Longbow Sharpshot | Bow-only weak-point trigger and next-shot consumption. |
| Primary | Shotgun Vendetta | Shotgun-only close-kill trigger, timed Multishot and reload speed. |
| Secondary | Cascadia Empowered | Additional damage for each status proc. |
| Secondary | Conjunction Voltage | Electricity-proc stacks, Multishot and reload-speed duration. |
| Secondary | Secondary Cryogenic | Puncture-proc Cold stacks on nearby targets. |
| Secondary | Secondary Encumber | Random extra status-proc event. |
| Secondary | Secondary Enervate | Hit-based critical chance stacks and reset on Super Critical Hits. |
| Secondary | Secondary Fortifier | Extra damage specifically against Overguard and Overguard gain. |
| Secondary | Secondary Irradiate | Area damage when a target has ten Radiation stacks. |
| Secondary | Secondary Kinship | Critical chance from ally buffs. |
| Secondary | Secondary Outburst | Combo consumption into Critical Chance and Critical Damage. |
| Secondary | Secondary Surge | Current-Energy scaling and next-shot consumption. |
| Melee | Melee Afflictions | Extra status stacks after knockdown, Lifted, or ragdoll. |
| Melee | Melee Crescendo | Finisher-kill accumulation of permanent initial combo. |
| Melee | Melee Duplicate | Duplicate-hit behavior on base critical hits. |
| Melee | Melee Doughty | Critical multiplier based on modded Puncture damage share and Status Chance. |
| Melee | Melee Fortification | Player armor gained on melee kills (no direct hit damage). |
| Melee | Melee Influence | Elemental status spread to nearby enemies. |
| Melee | Melee Vortex | Pulling nearby enemies after Magnetic kills (no direct hit damage). |

## Regression coverage

`weapon_arcane_records_and_rank_stats_are_loaded_from_sqlite` checks the slot inventories, rank records, and special Primary subtype labels. `weapon_profiles_include_category_metadata_for_subtype_arcane_compatibility` checks Bow and Shotgun class metadata, including Tenet Arca Plasmor.

Add a damage regression for each Arcane mechanic as it is implemented. An inventory test only proves that an Arcane appears in the right slot; it does not prove that its combat behavior matches the game.

## Sources

- [WARFRAME Wiki: Arcane Enhancement](https://wiki.warframe.com/w/Arcane_Enhancement) — weapon slot rules and Arcane conditions.
- [WARFRAME Wiki: Module Arcane data](https://wiki.warframe.com/w/Module%3AArcane/data) — Arcane type and category definitions.
- [WARFRAME Wiki: Primary Compression](https://wiki.warframe.com/w/Primary_Compression), [Secondary Surge](https://wiki.warframe.com/w/Secondary_Surge), [Primary Plated Round](https://wiki.warframe.com/w/Primary_Plated_Round), and [Melee Doughty](https://wiki.warframe.com/w/Melee_Doughty) — representative mechanic details and edge cases.
- Digital Extremes Public Export `ExportRelicArcane_en.json` — rank-specific in-game stat strings included in the repository snapshot and indexed in SQLite.
