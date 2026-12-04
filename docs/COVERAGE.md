# Simulation coverage and completion plan

This document describes what the current project actually calculates. A name or option appearing in the interface does not mean its effects are simulated. The aim is correct, evidence-backed coverage—not a broad parity claim.

Representative, seeded regression scenarios and the exact local commands to run them are maintained in [`TESTING.md`](TESTING.md). A passing regression proves the coded rule stays stable against the pinned local data; it does not by itself prove in-game parity.

## Current coverage

| System | Current behavior | Main gaps |
| --- | --- | --- |
| Weapons | Weapon records and attack profiles are read from the pinned Digital Extremes Public Export. Wiki compatibility tags identify continuous beams. For continuous weapons, same-target multishot copies merge into one tick with summed damage, one crit roll, and summed status chance. The common 20% to 100% damage ramp over 0.6 seconds is modeled, with known initial-ramp exceptions for Convectrix, Phage, Embolist, and Glaxion Vandal; Wiki ammo cost per attack is used. Kuva/Tenet/Coda progenitor Valence damage combines with innate primary elements in HCET order; Tenet Glaxion's Cold + Toxin → Viral case has a regression scenario. | Beam damage decay after stopping or switching targets, chain beams, beam area explosions/falloff, target-specific beam splitting, and exact firing cadence remain incomplete. Other alternate fire/Incarnon modes, weapon-specific mechanics, projectile behavior, explosions, innate statuses, and many attack timings are incomplete or absent. Soma Prime's Incarnon charging, transitions, Hata-Satya, punch-through, and kill rewards remain unsupported. |
| Weapon mods | Public Export mods are listed and compatible weapon choices are filtered. The eight standard mod slots display as a row-major 4×2 grid; Exilus is a separate ninth slot to the right, and mod order passed to the engine follows the same left-to-right/top-to-bottom sequence. The six primary elemental pairs are combined in installed order, then remaining innate/Valence elements follow HCET. A limited set of ranked damage, critical, status, multishot, fire-rate, and elemental stats changes calculations. Galvanized Chamber, Galvanized Diffusion, and Galvanized Hell gain their cataloged kill-triggered Multishot stacks (up to 5/4/4) across a configured repeated-target sequence, with the 20-second decay included. | Most unique, conditional, faction, punch-through, ammo, and weapon-specific mod effects; unsupported Exilus effects; Riven elemental placement; complete slot compatibility; duplicate/exclusive rules; and complete capacity/polarity rules. Galvanized kill sequences use a repeated-target scenario control, not a mission spawn/targeting model. |
| Warframes and mods | Frame base stats and four ability records are loaded from the pinned game-data database. Ability tooltips evaluate imported Wiki scaling expressions against the current Strength, Duration, Range, and Efficiency readouts. Warframe Health, Shields, Armor, Energy, Sprint Speed, and ability stats are adjusted by a limited set of supported mods/shards. Explicit combat effects include Nova's Molecular Prime target condition and a small set of modeled ability presets. | Ability scaling display is not ability-effect simulation: most abilities do not change damage or combat state. Most passives, ability casts/uptime, armor strip, ability-specific vulnerability ordering, many Warframe mods/shards/Arcanes, and special rank/strength/duration/range behavior are incomplete. Focus/Parazon/Arcane conditions are mostly user-configured snapshots rather than trigger simulations. |
| Companions and companion weapons | Companion and companion-weapon mod builds are editable separately. Health, Shield, Armor, and Recovery Time display from companion profile data and a limited set of direct/link mods. Robotic companions can select a Sentinel weapon; claw companions use a separate claws build. Vulpaphyla mutagen/antigen settings and some explicit conditional bonuses are represented. | Companion stat calculations and mod effects are partial. Most precepts, attack profiles, status/damage, passives, survivability triggers, bond prerequisites, and interactions with the Warframe/weapon are not comprehensively simulated. The database contains Panzer-related companion/weapon records, but the claw profile and its actual modded combat behavior still need a reference comparison; a catalog record alone does not establish support. |
| Enemies | Wiki-derived base health, shield, armor, faction, and selected scaling data are loaded. The simulator applies enemy armor reduction, overguard/shield/health pools, current faction vulnerability/resistance tables, Toxin shield bypass, and the per-type armored-health minimum. Steel Path applies the supported level/health/shield changes; it does not add an armor multiplier. | Complete enemy exceptions and mission modifiers; bosses and attenuation; weak spots/body parts; crowd-control behavior under Overguard; Eximus-specific rules; and complete Steel Path mission exceptions. |
| Hit and status simulation | Seeded direct-hit sampling includes 1/32 damage quantization, display rounding, supported criticals/hit zones, faction modifiers, the armored-health minimum, Toxin shield bypass, status-weighted proc rolls above 100%, Tau's status-chance vulnerability, Cold stacks and their critical-damage/freeze effects, Viral and Corrosive stacks (including Emerald Shard extensions), Magnetic Shield/Overguard amplification and break damage, timed Heat armor strip, and basic Slash/Heat/Toxin/Electricity/Gas DoT. DoTs use unquantized seeds, matching elemental and status-damage bonuses, the second faction multiplier, the Wiki coefficients and tick timing, Heat consolidation, same-pulse Electricity/Gas consolidation, and the 10-stack Gas cap. Beam ticks use one crit roll and combined per-beam status chance; damaging DoT seeds scale with merged beam damage. | Heat source inheritance, binary32 intermediate precision, Hydroid's Corrosive exception, Magnetic shield regeneration suppression and source-specific break scaling, Electric/Gas chaining and area damage, full status-duration and boss/Overguard exceptions, ability-specific vulnerability ordering, critical edge cases, radial/multi-target falloff, and exact HUD grouping/formatting. |
| Other loadout systems | The SQLite-backed weapon Arcane picker lists all 44 Primary (15), Secondary (17), and Melee (12) Arcanes; Bow-only Longbow Sharpshot and Shotgun-only Shotgun Vendetta are restricted by weapon class. Fifteen weapon Arcanes have partial damage effects, and two Warframe Arcanes have explicit bonuses. Focus schools/nodes are loaded from the v4 game-data schema; Madurai Sling Strength is manually configurable. Parazon mods can be equipped, with Power Drain's next-cast Strength bonus configurable. Aura effects include selected melee, combo, Ability Strength, and armor-reduction effects. | The remaining 26 weapon Arcanes are indexed but not modeled. Supported Arcane effects use configured stacks/conditions rather than a trigger/timer simulation. Most Focus nodes, Warframe Arcanes, Aura effects, shard upgrades, and Parazon mods do not affect calculations. Even where an effect is applied, casts, duration, stacking, and state transitions are generally not simulated. See [WEAPON_ARCANES.md](WEAPON_ARCANES.md) and [LOADOUTS.md](LOADOUTS.md). |

## Incarnon gap register

The catalog is broader than the simulation. The pinned snapshot is dated 2026-12-01; its exact per-file hashes, source URLs, and counts are in [`rust-engine/data/weapon-wiki/manifest.json`](../rust-engine/data/weapon-wiki/manifest.json). It contains 97 weapon-variant profiles across Genesis and natural Incarnon families, 111 alternate-mode records, and 905 evolution-option records. A profile can have evolution choices without containing a transformed attack profile. Variant records can also share the same family page, so their presence does not prove that the variant-specific mechanics have been checked.

### Concrete examples

| Example | What the app currently has | What remains missing |
| --- | --- | --- |
| Anku Incarnon | Evolution descriptions and choices, including the +50 base-damage perks. | The pinned melee weapon module has no transformed Anku attack profile, so transformed-form hit damage is unavailable. The form's slide-attack-triggered forced Slash state, temporary range, and duration are not simulated. |
| Soma Prime · Fresh Havoc | The perk is cataloged; its reload-from-empty condition and up-to-two stack count can be configured. | No magazine/reload event loop builds those stacks in combat. The chosen stack count is an explicit scenario input, not a result earned by a simulated reload sequence. |
| Phenmor · Devouring Attrition | The 50% non-critical hit proc for +2000% damage is implemented as a seeded random hit proc. | Weakpoint charge generation, transformation, form duration, Incarnon magazine/ammo, and switching between forms are not simulated. |
| Felarx · Devastating Attrition | Its non-critical damage proc is implemented as a seeded random hit proc. | Transformation, magazine/ammo transitions, and the rest of the form's special combat loop are not modeled. |
| Fatal Affliction | The app accepts selected target status types and applies its direct-damage-per-status bonus where the catalog recognizes it. | Statuses are scenario inputs, not statuses built up by simulating prior hits. It does not infer a target's actual proc stack history. |
| Melee Genesis families such as Anku, Bo, Destreza, Dual Ichor, Furax, Magistar, Nami Solo, Obex, Skana, and Sibear | The app lists their Genesis and evolution choices where a weapon variant is present in the data. | The source module has no separate transformed attack profile for these entries. The app marks this state and does not offer a transformed damage calculation from missing stats. |

### Cataloged effects not yet translated

The evolution pages preserve effect descriptions even when the numeric parser does not recognize the mechanic. Such effects are displayed as **Cataloged only**; they do not change the calculation. Examples include movement and parkour bonuses, recoil/accuracy, combo timer behavior, heavy attack efficiency or wind-up, melee range/slide windows, ammo efficiency, kill- or headshot-triggered buffs, energy/overshield requirements, and perks that require a specific weapon state. Conditional effects that do translate numerically still require the user to set the condition on the simulation screen; selecting the perk does not simulate how its condition was achieved.

### Data and validation limits

- The effect translator is heuristic and not a reviewed, hand-authored effect definition for each weapon variant. Descriptions remain the reference when a translated number seems questionable.
- Attack-mode data comes from the saved Wiki weapon modules. A listed mode may be a component attack (for example a radial child hit), not a full transformation or multi-step firing sequence.
- Current first-hit simulation does not reproduce charge acquisition, form-switch timing, transformation duration, separate Incarnon ammo pools, conversions between normal and transformed ammunition, kill rewards, or mission-wide uptime.
- Incarnon outputs have not been comprehensively compared with controlled in-game readings. Compiling successfully and having source data are not parity evidence.

### Suggested completion order

1. Fill missing transformed melee profiles from weapon-specific Wiki data or controlled in-game observations; keep direct, projectile, radial, and forced-proc components separate.
2. Replace heuristic effect translation with explicit, source-linked definitions and an unsupported-effect reason for every evolution option.
3. Implement stateful transformation, charge, reload, ammo, and trigger mechanics in the simulator.
4. Add one reproducible reference scenario per supported weapon family/mechanic, then compare against controlled game results before upgrading a label from cataloged to verified.

## What “complete” means for a mechanic

Before a mechanic is marked supported, it needs a traceable source and normalized data where applicable, a documented formula and ordering, a simulator implementation, an explanation in the calculation breakdown, and a verified example against an authoritative reference or controlled in-game result. If it is conditional, its state and trigger must be represented explicitly. Unknown behavior stays labeled unsupported instead of being guessed.

## Evidence labels

- **Cataloged:** source data and provenance are bundled; no claim is made that the app applies it.
- **Displayed:** a UI readout can show the value; this does not imply the value affects combat simulation.
- **Calculated:** the engine applies the stated mechanic under explicit inputs; a regression protects the implementation.
- **Verified:** a controlled in-game observation with recorded build/version and conditions matches the calculation within a stated tolerance.

Use these labels in UI notes, docs, and release notes. The initial reference protocol is tracked in [REFERENCE-CASES.md](REFERENCE-CASES.md).

## Implementation sequence

1. **Damage foundation:** validate the implemented faction, armor, quantization, shield-bypass, and minimum-damage rules against controlled game reads; then fill the remaining status, critical, body-part, damage-reduction, and exception behavior. Preserve component-level calculation traces.
2. **Weapons and attacks:** normalize firing modes and projectile/beam/explosion behavior; add weapon-family mechanics and melee stance/combo/finisher/slam behavior; model ammo, reload, and timing.
3. **Mods:** replace label-only interpretation with structured effects; implement rank scaling, slot compatibility, polarity/capacity, elemental combination order, unique/conditional effects, and explicit unsupported reporting.
4. **Warframes:** build a data-backed ability/effect registry with rank, strength, duration, range, casts, uptime, subsume rules, passive rules, and weapon interaction semantics.
5. **Companions:** model companion and companion-weapon mod/precept effects, combat simulation, and explicit conditional interactions with player weapons.
6. **Remaining loadout:** implement shards, arcanes, aura, Focus, Parazon, and other modifiers with source-backed conditions and stacking rules.
7. **Parity and release gates:** maintain reproducible reference scenarios for each mechanic, record game version and conditions, compare outputs, and report known deviations before describing a subsystem as verified.

This is a dependency order, not a claim that one phase can be completed in one change. The data snapshot must remain versioned alongside formulas and reference cases so results do not silently combine different game versions.
