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

For ordinary projectiles, status chance is rolled per projectile. Each proc type is drawn independently using the damage-type weighting; chance above 100% grants guaranteed rolls plus a fractional roll. Newly applied statuses affect subsequent damage instances, not the hit that applied them. Cold stacks add critical damage, and 10 stacks freeze a regular target for 3 seconds with a +1.0x critical-damage bonus before leaving 3 stacks; Overguard limits Cold stacks to 4. The simulator also tracks Viral, Corrosive, and Magnetic stacks; Heat armor stripping ramps to 50%, then recovers after the Heat effect ends. Magnetic amplifies damage to active Shields and Overguard and queues its shield/Overguard-break Electricity damage. Basic Slash, Heat, and Toxin DoT is simulated. Enemy Overguard does not block damaging status effects; other control-effect exceptions are outside this model.

For weapons tagged as continuous beams in the pinned Wiki weapon modules, multishot copies that hit the same target are merged into one tick. The tick's direct damage and DoT seed scale by the realized copy count; it rolls critical chance once; and its status chance is multiplied by that count. Fractional multishot chooses the copy count per tick. Continuous beams also ramp from their weapon-specific starting damage to full damage over 0.6 seconds; the common start is 20%, with known exceptions configured for Convectrix, Phage, Embolist, and Glaxion Vandal. Weapon Wiki ammo cost is applied per tick. These rules follow the [Wiki's multishot description](https://wiki.warframe.com/w/Multishot) and [continuous weapon mechanics](https://wiki.warframe.com/w/Continuous_Weapon). Ramp decay after stopping or switching targets, beam chaining, and area damage are not yet simulated, so those scenarios can differ from the game.

For adversary weapons, the progenitor Valence element is added as an innate element and combined with innate weapon elements in Heat → Cold → Electricity → Toxin order. Thus an unmodded Tenet Glaxion with 60% Toxin Valence has 34 Cold + 20.4 Toxin before combination, which becomes 54.4 Viral damage per tick. The simulation consequently weights status rolls as Viral only: no separate Cold or Toxin proc/DoT is produced. This follows the [Tenet Glaxion page](https://wiki.warframe.com/w/Tenet_Glaxion) and its [innate/progenitor combination rules](https://wiki.warframe.com/w/Adversary_System/Progenitor). For ordinary elemental mods, the engine preserves slot order and implements all six primary-element pairs; the [Damage page's modding hierarchy](https://wiki.warframe.com/w/Damage#Modding) describes left-to-right, top-to-bottom placement and the innate-element exception. Riven elemental bonuses, some ability infusions, and unusual multi-element weapon profiles still need ordering-specific work.

Weapon Arcane controls expose a small set of direct damage effects. Rank text is read from the indexed Public Export Arcane records; effect type, trigger semantics, and caps follow the linked mechanic references. Configured rank and active stack counts are scenario snapshots, not proc simulations: for example, the app can calculate 12 already-active Primary Merciless stacks, but it does not produce or decay those stacks as kills occur during a run. At max rank, Primary/Secondary Merciless adds 30% damage per stack up to 12 and has a passive 30% reload-speed bonus; Primary/Secondary Deadhead adds 120% per stack up to 3 plus 30% headshot multiplier; Primary/Secondary Dexterity adds 60% per stack up to 6. Melee Exposure adds Corrosive damage per configured ability-cast stack, and Melee Animosity adds critical chance only to configured heavy attacks. See the [Merciless](https://wiki.warframe.com/w/Primary_Merciless), [Deadhead](https://wiki.warframe.com/w/Primary_Deadhead), [Dexterity](https://wiki.warframe.com/w/Primary_Dexterity), [Melee Exposure](https://wiki.warframe.com/w/Melee_Exposure), and [Melee Animosity](https://wiki.warframe.com/w/Melee_Animosity) pages.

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
| Status effects | Partial | Status weighting uses the final combined damage types, so a Cold + Toxin build rolls Viral rather than separate Cold/Toxin procs. Per-projectile weighted rolls, multiple rolls above 100%, Viral health amplification, Corrosive armor reduction, Magnetic Shield/Overguard amplification and break damage, timed Heat armor strip, and basic Slash/Heat/Toxin DoT are implemented. DoT elemental bonus/seed edge cases, Heat source inheritance, Magnetic shield-regeneration and source-specific break scaling, Gas/Electricity chaining, full stack/tick edge cases, duration modifiers, and crowd-control exceptions remain incomplete. |
| Attack shapes and repeated damage | Partial | First-hit single-target paths are strongest. Projectile travel, radial hits/falloff, beam ticks, punch-through, multi-target effects, and weapon-specific hit grouping are incomplete. |

## Evidence from the current regression scenario

For an unmodded Tenet Flux Rifle with a 60% Toxin Valence bonus against a level 220 Steel Path Lancer, the pinned data produces 35.2 modded base damage and 1/32-scale type values of approximately 4.4 Puncture, 17.6 Slash, and 13.2 Toxin. At the scenario's armor value, the pre-floor health portions total about 5.47; the armored-health minimum makes them about 5.79, which displays as 6. With a 1.8× critical hit, the result is about 9.84 and displays as 10. Additional deterministic smoke scenarios confirm Viral amplification, Corrosive armor reduction, multiple proc rolls above 100%, Magnetic amplification against Overguard and its break tick, and Heat armor reduction at its timed ramp stages. These synthetic checks validate the implemented mechanics, not complete in-game parity.

In synthetic follow-up scenarios, a single Magnetic stack changes a 100-damage hit to 200 against Shield or Overguard. Breaking a 150-point Overguard pool with one active Magnetic stack schedules 4.5 total Electricity damage across six ticks before target defenses. Against a 1,000-armor target, a 50.5 Heat tick deals 27.36 after one second (30% strip) and 30.94 after two seconds (50% strip); a later shot after the effect ends also reflects the timed armor recovery. These outputs verify the implemented sequencing and timers, not game-wide parity or every Magnetic proc modifier.

This numerical match validates that scenario's armor floor and display rounding only. It does not establish full parity for the damage system.

## Source caveats

- The [Damage/Calculation page](https://wiki.warframe.com/w/Damage/Calculation) documents 1/32 quantization and display rounding, but states that the page is actively being researched.
- [Status chance](https://wiki.warframe.com/w/Status_chance), [Viral](https://wiki.warframe.com/w/Damage/Viral_Damage), [Corrosive](https://wiki.warframe.com/w/Damage/Corrosive_Damage), [Magnetic](https://wiki.warframe.com/w/Damage/Magnetic_Damage), [Heat](https://wiki.warframe.com/w/Damage/Heat_Damage), [Overguard](https://wiki.warframe.com/w/Overguard), and [Damage over Time](https://wiki.warframe.com/w/Damage_over_Time) describe the proc weighting, stack, duration, armor strip, and tick rules used for this partial implementation. These Wiki pages are community-maintained and can contain unresolved details.
- Faction multipliers above follow the official Update 36, 38 and 41 patch notes linked in the table.
- Armor behavior follows the current [Armor page](https://wiki.warframe.com/w/Armor); exceptional enemies may use other reduction rules.
- Each newly supported rule needs a formula/order note, a calculation trace, and a controlled in-game comparison before it is labeled verified.
