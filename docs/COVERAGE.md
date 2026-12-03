# Simulation coverage and completion plan

This document describes what the current project actually calculates. A name or option appearing in the interface does not mean its effects are simulated. The aim is correct, evidence-backed coverage—not a broad parity claim.

Representative, seeded regression scenarios and the exact local commands to run them are maintained in [`TESTING.md`](TESTING.md). A passing regression proves the coded rule stays stable against the pinned local data; it does not by itself prove in-game parity.

## Current coverage

| System | Current behavior | Main gaps |
| --- | --- | --- |
| Weapons | Weapon records and attack profiles are read from the pinned Digital Extremes Public Export. Wiki compatibility tags identify continuous beams. For continuous weapons, same-target multishot copies merge into one tick with summed damage, one crit roll, and summed status chance. The common 20% to 100% damage ramp over 0.6 seconds is modeled, with known initial-ramp exceptions for Convectrix, Phage, Embolist, and Glaxion Vandal; Wiki ammo cost per attack is used. Kuva/Tenet/Coda progenitor Valence damage combines with innate primary elements in HCET order; Tenet Glaxion's Cold + Toxin → Viral case has a regression scenario. | Beam damage decay after stopping or switching targets, chain beams, beam area explosions/falloff, target-specific beam splitting, and exact firing cadence remain incomplete. Other alternate fire/Incarnon modes, weapon-specific mechanics, projectile behavior, explosions, innate statuses, and many attack timings are incomplete or absent. Soma Prime's Incarnon charging, transitions, Hata-Satya, punch-through, and kill rewards remain unsupported. |
| Weapon mods | Public Export mods are listed and compatible weapon choices are filtered. The eight standard mod slots display as a row-major 4×2 grid; Exilus is a separate ninth slot to the right, and mod order passed to the engine follows the same left-to-right/top-to-bottom sequence. The six primary elemental pairs are combined in installed order, then remaining innate/Valence elements follow HCET. A limited set of ranked damage, critical, status, multishot, fire-rate, and elemental stats changes calculations. | Most unique, conditional, faction, punch-through, ammo, and weapon-specific mod effects; unsupported Exilus effects; Riven elemental placement; complete slot compatibility; duplicate/exclusive rules; and complete capacity/polarity rules. |
| Warframes and mods | Frame names, four exported ability names, mod slots, selected manual bonuses, and a few explicit ability presets are available. Nova's Molecular Prime target priming is a per-simulation condition that applies +100% damage vulnerability. | Most Warframe mod stats and interactions, all ability implementations outside the explicit supported presets, ability rank/strength/duration/range behavior, casts and uptime, passive effects beyond display, armor strip, and many exceptions. |
| Companions and companion weapons | Companion and companion-weapon mod builds are editable separately. Robotic companions can select a Sentinel weapon and load its weapon profile/mod compatibility; claw companions use a separate claws build. Tenacious Bond is represented as an explicit conditional bonus. | Companion mods, precepts, attack profiles, damage/status, companion-specific passives, conditional state, and interactions such as Bond prerequisites are not comprehensively simulated. Panzer Claws currently lack a dedicated exported weapon profile. |
| Enemies | Wiki-derived base health, shield, armor, faction, and selected scaling data are loaded. The simulator applies enemy armor reduction, overguard/shield/health pools, current faction vulnerability/resistance tables, Toxin shield bypass, and the per-type armored-health minimum. | Complete enemy exceptions and mission modifiers; bosses and attenuation; weak spots/body parts; crowd-control behavior under Overguard; and full Steel Path/Eximus behavior. |
| Hit and status simulation | Seeded direct-hit sampling includes 1/32 damage quantization, display rounding, supported criticals/hit zones, faction modifiers, the armored-health minimum, Toxin shield bypass, status-weighted proc rolls above 100%, Tau's status-chance vulnerability, Cold stacks and their critical-damage/freeze effects, Viral and Corrosive stacks (including Emerald Shard extensions), Magnetic Shield/Overguard amplification and break damage, timed Heat armor strip, and basic Slash/Heat/Toxin/Electricity/Gas DoT. DoTs use unquantized seeds, matching elemental and status-damage bonuses, the second faction multiplier, the Wiki coefficients and tick timing, Heat consolidation, same-pulse Electricity/Gas consolidation, and the 10-stack Gas cap. Beam ticks use one crit roll and combined per-beam status chance; damaging DoT seeds scale with merged beam damage. | Heat source inheritance, binary32 intermediate precision, Hydroid's Corrosive exception, Magnetic shield regeneration suppression and source-specific break scaling, Electric/Gas chaining and area damage, full status-duration and boss/Overguard exceptions, ability-specific vulnerability ordering, critical edge cases, radial/multi-target falloff, and exact HUD grouping/formatting. |
| Other loadout systems | The SQLite-backed weapon Arcane picker lists all 44 Primary (15), Secondary (17), and Melee (12) Arcanes; Bow-only Longbow Sharpshot and Shotgun-only Shotgun Vendetta are restricted by weapon class. Damage snapshots are modeled for Merciless, Deadhead, Dexterity, Frostbite, Blight, Crux, Cascadia Flare, Cascadia Accuracy, Cascadia Overcharge, Secondary Shiver, Melee Exposure, Animosity, Retaliation, Careen, and Assimilation. Supported Warframe Arcanes remain Arcane Fury and Arcane Avenger. | The 26 remaining weapon Arcanes are indexed but explicitly marked as not modeled. Even supported damage Arcanes use manually supplied active stacks/conditions held constant for the run; their triggers, timers, decay, and non-damage rank effects are not comprehensively simulated. Complete Warframe Arcane data and the remaining loadout systems' triggers, rank rules, stacking, and interactions are also gaps. See [WEAPON_ARCANES.md](WEAPON_ARCANES.md). |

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

## Implementation sequence

1. **Damage foundation:** validate the implemented faction, armor, quantization, shield-bypass, and minimum-damage rules against controlled game reads; then fill the remaining status, critical, body-part, damage-reduction, and exception behavior. Preserve component-level calculation traces.
2. **Weapons and attacks:** normalize firing modes and projectile/beam/explosion behavior; add weapon-family mechanics and melee stance/combo/finisher/slam behavior; model ammo, reload, and timing.
3. **Mods:** replace label-only interpretation with structured effects; implement rank scaling, slot compatibility, polarity/capacity, elemental combination order, unique/conditional effects, and explicit unsupported reporting.
4. **Warframes:** build a data-backed ability/effect registry with rank, strength, duration, range, casts, uptime, subsume rules, passive rules, and weapon interaction semantics.
5. **Companions:** model companion and companion-weapon mod/precept effects, combat simulation, and explicit conditional interactions with player weapons.
6. **Remaining loadout:** implement shards, arcanes, aura, Focus, Parazon, and other modifiers with source-backed conditions and stacking rules.
7. **Parity and release gates:** maintain reproducible reference scenarios for each mechanic, record game version and conditions, compare outputs, and report known deviations before describing a subsystem as verified.

This is a dependency order, not a claim that one phase can be completed in one change. The data snapshot must remain versioned alongside formulas and reference cases so results do not silently combine different game versions.
