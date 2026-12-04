# Damage calculation coverage

This document tracks the rules used by the local first-hit and short combat simulations. A rule is only called verified when a controlled in-game reference has been compared with the calculator; compiling or matching an isolated arithmetic example is not full game parity.

## First-hit order currently modeled

1. Build each attack's per-type damage from its selected attack profile, weapon bonuses, mods, and supported loadout effects. Primary elemental mods follow installed slot order (left-to-right, then top-to-bottom); the Weapon Exilus mod is appended after the eight standard slots. Repeated copies of an element keep their first slot position and add their damage there. Remaining innate primary elements are appended in Heat → Cold → Electricity → Toxin order; matching innate damage joins the matching mod's earlier position.
2. Quantize each nonnegative damage type to the nearest 1/32 of modded base damage.
3. Apply supported attack multipliers, including critical tier, headshot, and loadout multipliers.
4. Apply the target faction's current damage-type modifier: vulnerable types ×1.5, resistant types ×0.5.
5. Spend damage on Overguard first. Toxin skips Shields; other types damage Shields before Health.
6. For damage reaching Health, apply active Viral vulnerability and then armor reduction after active Corrosive stacks and timed Heat stripping. Against armored Health, each damage type has a 1 damage minimum.
7. Round the combined hit to the nearest displayed integer.

For ordinary projectiles, status chance is rolled per projectile. Each proc type is drawn independently using the damage-type weighting; chance above 100% grants guaranteed rolls plus a fractional roll. Newly applied statuses affect subsequent damage instances, not the hit that applied them, so the first-hit readout starts with an unprimed target while the combat timeline applies statuses as they proc. Modded Status Duration scales the modeled status-stack lifetimes and DoT timelines. Tau stacks make later incoming status rolls more likely: +10% status chance per stack, up to 10 stacks, each lasting 8 seconds. Cold stacks add critical damage, and 10 stacks freeze a regular target for 3 seconds with a +1.0x critical-damage bonus before leaving 3 stacks; Overguard limits Cold stacks to 4. The simulator also tracks Viral and Magnetic stacks, and Corrosive stacks; Emerald Shards increase the Corrosive cap by 2, or 3 when Tauforged, per selected shard. Corrosive armor strip follows 26% on the first stack and +6% per additional stack, reaching 100% with 14 stacks. Heat armor stripping ramps to 50%, then recovers after the Heat effect ends. Magnetic amplifies damage to active Shields and Overguard and queues its shield/Overguard-break Electricity damage. Weapon-generated Slash, Heat, Toxin, Electricity, and Gas DoT uses unquantized damage seeds, matching elemental bonuses, status-damage bonuses, and the second faction-bonus application. Heat stacks share one accumulating tick; Electricity and Gas contributions landing on the same pulse share the Wiki's fixed `+1`; Slash and Toxin instances retain independent ticks and their own `+1`. Gas is capped at 10 active DoT instances. Electricity and Gas currently resolve against the selected target only; their chaining/cloud area behavior is not simulated. Enemy Overguard does not block damaging status effects; other control-effect exceptions are outside this model.

For weapon DoTs, the engine uses `(sum of full-precision damage seeds + 1) × status coefficient × applicable elemental, faction, status-damage, and other hit multipliers`. Elemental mods only boost the DoT for the same resulting status type; component elements are not inferred as bonuses for a combined status. Ordinary direct hits do not receive status-damage bonuses. The calculation follows the [Wiki's DoT calculation](https://wiki.warframe.com/w/Damage/Calculation#Damage_Over_Time), [Slash](https://wiki.warframe.com/w/Damage/Slash_Damage), [Heat](https://wiki.warframe.com/w/Damage/Heat_Damage), [Toxin](https://wiki.warframe.com/w/Damage/Toxin_Damage), [Electricity](https://wiki.warframe.com/w/Damage/Electricity_Damage), and [Gas](https://wiki.warframe.com/w/Damage/Gas_Damage) pages. The Wiki documents binary32 intermediate precision; this implementation currently uses Rust `f64`, so exact single-tick results may differ by small floating-point amounts.

For weapons tagged as continuous beams in the pinned Wiki weapon modules, multishot copies that hit the same target are merged into one tick. The tick's direct damage and DoT seed scale by the realized copy count; it rolls critical chance once; and its status chance is multiplied by that count. Fractional multishot chooses the copy count per tick. Continuous beams also ramp from their weapon-specific starting damage to full damage over 0.6 seconds; the common start is 20%, with known exceptions configured for Convectrix, Phage, Embolist, and Glaxion Vandal. Weapon Wiki ammo cost is applied per tick. These rules follow the [Wiki's multishot description](https://wiki.warframe.com/w/Multishot) and [continuous weapon mechanics](https://wiki.warframe.com/w/Continuous_Weapon). Ramp decay after stopping or switching targets, beam chaining, and area damage are not yet simulated, so those scenarios can differ from the game.

For adversary weapons, the progenitor Valence element is added as an innate element and combined with innate weapon elements in Heat → Cold → Electricity → Toxin order. Thus an unmodded Tenet Glaxion with 60% Toxin Valence has 34 Cold + 20.4 Toxin before combination, which becomes 54.4 Viral damage per tick. The simulation consequently weights status rolls as Viral only: no separate Cold or Toxin proc/DoT is produced. This follows the [Tenet Glaxion page](https://wiki.warframe.com/w/Tenet_Glaxion) and its [innate/progenitor combination rules](https://wiki.warframe.com/w/Adversary_System/Progenitor). For ordinary elemental mods, the engine preserves slot order and implements all six primary-element pairs; the [Damage page's modding hierarchy](https://wiki.warframe.com/w/Damage#Modding) describes left-to-right, top-to-bottom placement and the innate-element exception. Riven elemental bonuses, some ability infusions, and unusual multi-element weapon profiles still need ordering-specific work.

Weapon Arcane rank data comes from the SQLite-indexed Public Export. The dropdown uses the complete indexed weapon-slot inventory and marks damage effects that are still unsupported. Supported direct damage portions include Merciless, Deadhead, Dexterity, Frostbite, Blight, Crux, Cascadia Flare, Cascadia Accuracy, Cascadia Overcharge, Secondary Shiver, Melee Exposure, Animosity, Retaliation, Careen, and Assimilation. They require the user to enter active stack counts or mark an active condition; that state is held constant for the simulation. The calculator does not simulate their kill/proc triggers, timers, or decay, and it does not apply all non-damage rank effects. See [WEAPON_ARCANES.md](WEAPON_ARCANES.md) for all 44 slot-compatible Arcanes and the remaining gaps, plus [WARFRAME Wiki Arcane Enhancement](https://wiki.warframe.com/w/Arcane_Enhancement) for slot and trigger behavior.

For Magnetic, one stack doubles damage to Shields/Overguard and each additional stack adds 0.25×, up to 4.25× at 10 stacks. When a Magnetic target loses its Shield or Overguard pool, the simulator adds six Electricity ticks totaling 3% of that pool's starting value per active Magnetic stack, capped at 10 stacks. For Heat, armor strip steps to 15%, 30%, 40%, then 50% at 0.5-second intervals; after the Heat duration ends, armor recovers in 1.5-second steps over 6 seconds. Status duration changes and source inheritance are not configurable yet.

The engine and UI calculation breakdown share these rules for supported direct hits. The composition trace shows faction scaling, Toxin shield bypass, and the armor minimum when they apply.

## Current faction modifiers

| Target faction | ×1.5 damage | ×0.5 damage | Source |
| --- | --- | --- | --- |
| Grineer | Impact, Corrosive | — | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Kuva Grineer | Impact, Corrosive | Heat | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Corpus | Puncture, Magnetic | — | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Corpus Amalgam | Electricity, Magnetic | Blast | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Infested | Slash, Heat | — | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Infested Deimos | Blast, Gas | Viral | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Orokin | Puncture, Viral | Radiation | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Sentient | Cold, Radiation | Corrosive | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Narmer | Slash, Toxin | Magnetic | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Zariman | Void | — | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| The Murmur | Electricity, Radiation | Viral | [Update 36](https://www.warframe.com/en/patch-notes/pc/36-0-0) |
| Scaldra | Impact, Corrosive | Gas | [Update 38](https://www.warframe.com/en/patch-notes/pc/38-0-0) |
| Techrot | Gas, Magnetic | Cold | [Update 38](https://www.warframe.com/en/patch-notes/pc/38-0-0) |
| Anarchs | Impact, Electricity | Radiation | [Update 41](https://www.warframe.com/en/patch-notes/pc/41-0-0) |

Faction damage overrides from the enemy catalog are used for damage matching when the override is an explicit faction name. Internal paths are kept as source metadata and do not replace the base faction.

## Coverage and open work

| Rule group | State | Remaining work |
| --- | --- | --- |
| Weapon per-type damage and mod composition | Partial | The six primary-element pairs and left-to-right/top-to-bottom mod hierarchy are implemented and covered by regressions. Riven elemental placement, some innate multi-element edge cases, and numerous mod-specific and conditional effects remain unsupported. |
| 1/32 damage quantization | Implemented | Validate weapon families and edge cases, including fractional and zeroed damage components and binary32 intermediate precision. |
| Display rounding | Implemented for first hit | Confirm special damage-number grouping, projectile grouping, and large-number formatting against the HUD. |
| Enemy level scaling and armor reduction | Partial | Verify all factions, Steel Path, Eximus and special modes against current scaling and in-game enemy profiles. |
| One-damage-per-type armored-health floor | Implemented | Validate the precise behavior with additional controlled targets and bypass effects. |
| Faction vulnerabilities/resistances | Implemented for listed factions | Some enemy-specific exceptions and immunity/resistance sources are not represented. The wiki table is community-maintained; official patch notes are preferred where available. |
| Toxin bypassing Shields | Implemented | Special shield/Overguard exceptions and damage-number grouping need verification. |
| Critical chance and critical multiplier | Partial | Verify crit tier rolls above 100%, critical multiplier encoding/quantization, headshot crit behavior, and special body parts. |
| Head/body/weakpoint multipliers | Partial | Generic headshot multiplier exists; weapon/enemy-specific body part profiles and weakpoints remain missing. |
| Shields, Overguard, Health | Partial | Pool order, Magnetic amplification of Shields/Overguard, and the Magnetic break proc are modeled. Shield regeneration, damage-type exceptions, pool overflow edge cases, and some enemy-specific rules remain. |
| Damage vulnerability and damage reduction | Partial | Generic configured vulnerability is supported. Ability-specific scope/order, type-restricted vulnerability, stacking exceptions, and damage attenuation are incomplete. |
| Status effects | Partial | Status weighting uses the final combined damage types, so a Cold + Toxin build rolls Viral rather than separate Cold/Toxin procs. Per-projectile weighted rolls, multiple rolls above 100%, Tau's 10% per stack Status Chance vulnerability, Viral health amplification, Corrosive armor reduction and Emerald Shard stack extensions, Magnetic Shield/Overguard amplification and break damage, timed Heat armor strip, and basic Slash/Heat/Toxin/Electricity/Gas DoT with same-type elemental/status/faction scaling are implemented. Binary32 precision, Hydroid's Corrosive exception, Heat source inheritance, Magnetic shield-regeneration and source-specific break scaling, Gas/Electricity chaining and area damage, full stack/tick edge cases, duration modifiers, and crowd-control exceptions remain incomplete. |
| Attack shapes and repeated damage | Partial | First-hit single-target paths are strongest. Projectile travel, radial hits/falloff, beam ticks, punch-through, multi-target effects, and weapon-specific hit grouping are incomplete. |

## Evidence from the current regression scenario

For an unmodded Tenet Flux Rifle with a 60% Toxin Valence bonus against a level 220 Steel Path Lancer, the pinned data produces 35.2 modded base damage and 1/32-scale type values of approximately 4.4 Puncture, 17.6 Slash, and 13.2 Toxin. At the scenario's armor value, the pre-floor health portions total about 5.47; the armored-health minimum makes them about 5.79, which displays as 6. With a 1.8× critical hit, the result is about 9.84 and displays as 10. Additional deterministic smoke scenarios confirm Viral amplification, Corrosive armor reduction, multiple proc rolls above 100%, Magnetic amplification against Overguard and its break tick, and Heat armor reduction at its timed ramp stages. These synthetic checks validate the implemented mechanics, not complete in-game parity.

In synthetic follow-up scenarios, a single Magnetic stack changes a 100-damage hit to 200 against Shield or Overguard. Breaking a 150-point Overguard pool with one active Magnetic stack schedules 4.5 total Electricity damage across six ticks before target defenses. Against a 1,000-armor target, a 50.5 Heat tick deals 27.36 after one second (30% strip) and 30.94 after two seconds (50% strip); a later shot after the effect ends also reflects the timed armor recovery. These outputs verify the implemented sequencing and timers, not game-wide parity or every Magnetic proc modifier.

This numerical match validates that scenario's armor floor and display rounding only. It does not establish full parity for the damage system.

## Source caveats

- The [Damage/Calculation page](https://wiki.warframe.com/w/Damage/Calculation) documents 1/32 quantization and display rounding, but states that the page is actively being researched.
- [Status chance](https://wiki.warframe.com/w/Status_chance), [Tau](https://wiki.warframe.com/w/Damage/Tau_Damage), [Viral](https://wiki.warframe.com/w/Damage/Viral_Damage), [Corrosive](https://wiki.warframe.com/w/Damage/Corrosive_Damage), [Archon Shards](https://wiki.warframe.com/w/Archon_Shard), [Magnetic](https://wiki.warframe.com/w/Damage/Magnetic_Damage), [Heat](https://wiki.warframe.com/w/Damage/Heat_Damage), [Overguard](https://wiki.warframe.com/w/Overguard), and [Damage over Time](https://wiki.warframe.com/w/Damage_over_Time) describe the proc weighting, stack, duration, armor strip, and tick rules used for this partial implementation. These Wiki pages are community-maintained and can contain unresolved details.
- Faction multipliers above follow the official Update 36, 38 and 41 patch notes linked in the table.
- Armor behavior follows the current [Armor page](https://wiki.warframe.com/w/Armor); exceptional enemies may use other reduction rules.
- Each newly supported rule needs a formula/order note, a calculation trace, and a controlled in-game comparison before it is labeled verified.
