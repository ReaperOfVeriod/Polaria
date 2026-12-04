# Reference cases and in-game parity

This is the evidence notebook for comparisons against the live game. Synthetic regressions verify that the engine follows its own documented rules; only a controlled game observation can promote a mechanic to **Verified**. See [coverage evidence labels](COVERAGE.md#evidence-labels).

## Verified reference: unmodded Braton with Madurai on and off

This paired reference isolates an unmodded standard Braton against a level-50 Lancer using Inaros. The user confirmed both in-game body-hit pairs: 22 non-critical / 35 critical with Madurai's Phoenix Talons at Rank 4, and 17 / 27 with Madurai removed. Inaros rules out a Warframe-specific damage passive as the source of the difference.

| Input | Confirmed value | Record status |
| --- | --- | --- |
| Warframe | Inaros | Used to rule out Styanax's shield-based passive as the damage source |
| Focus on case | Madurai, Phoenix Talons Rank 4 (+30%), unlocked | User-confirmed reference setting |
| Focus off case | Madurai removed | User-confirmed reference setting |
| Weapon | Standard Braton, not MK1/Prime/another variant | Confirmed by the selected simulator profile; rank does not affect damage |
| Weapon mods / buffs | No weapon mods; no other damage buffs reported | Arcane, Riven, shard, companion and target-debuff states were not reported as active |
| Target | Lancer, level 50, normal path | Wiki armor value 553; Polaria scales it to 553.7463 |
| Hit | Body, direct hit | Both in-game hit pairs are user-confirmed |
| Game build | Latest live Warframe version at capture | User-confirmed; exact build label was not recorded |
| Polaria version | Commit `538034e`; Polaria-data `v0.4.0`, engine schema 4 | Historical artifact used when this case was recorded |

The user confirmed both pairs as **Verified**. The client build number remains unrecorded metadata. Damage values below are raw simulator values; the in-game display rounds them to integers. Keep normal and critical hit tiers separate from average DPS and status ticks.

### Paired Polaria output

The request was traced through the UI, Tauri `build_result` command, pinned schema-4 SQLite catalog, and production simulator. The Rust regression asserts the no-mod Braton hit pair with Phoenix Talons rank 4:

| Focus state | In-game body hit (normal / crit) | Polaria raw damage (normal / crit) | Match |
| --- | ---: | ---: | --- |
| Madurai off | 17 / 27 | 17.11 / 27.37 | Yes, rounds to 17 / 27 |
| Phoenix Talons Rank 4 on | 22 / 35 | 21.8 / 34.9 | Yes, rounds to 22 / 35 |

| Reference stat | Polaria value |
| --- | ---: |
| Braton base damage | 24.0: Impact 7.92, Puncture 7.92, Slash 8.16 |
| Critical chance / multiplier | 12% / 1.6× |
| Level-50 Lancer armor | 553.7463 (Wiki display: 553) |

Phoenix Talons is a passive physical-damage increase, not a Warframe damage buff, so the Inaros comparison is consistent. Its Wiki formula allocates the bonus across the weapon's physical types by their weighting ([Madurai · Phoenix Talons](https://wiki.warframe.com/w/Focus/Madurai)).

This confirms the direct-hit path for this setup. It does not by itself verify status procs, average DPS, other weapons, other Focus ranks, weapon mods, or all enemy defenses.

## Verified reference: modded Braton with Tauforged Emerald

This case records the user's level-220 Lancer setup. The first shot is against the unstripped target; later shots are compared after Corrosive procs accumulate. The 36-second recording `Screencast_20261204_075150.webm` shows the standard Braton, Ember Prime, Lancer level 220, the target's 13 Corrosive stacks, and body-hit numbers of 83 (non-critical) and 133 (critical).

| Input | Captured value | Evidence status |
| --- | --- | --- |
| Warframe | Ember Prime | User-selected to avoid repeatedly changing shards |
| Shard | One Tauforged Emerald, +3 maximum Corrosive stacks | User confirmed the in-game enemy status icon indicates about 98% armor stripped |
| Weapon | Unranked standard Braton | In-game configuration screenshot; not MK1/Prime |
| Mods | Stormbringer rank 5; Infected Clip rank 5; Rifle Aptitude rank 5; Primed Shred rank 10; Hunter Track rank 5; Continuous Misery rank 0 | Captured from the supplied in-game screenshots |
| Target | Lancer, level 220, normal path | Captured setup; scaled armor is 2,377.16 |
| Hit | Body, direct hit | In-game recording shows 15 before buildup, then 83 non-critical / 133 critical at 13 Corrosive stacks (98% armor strip). Polaria's pre-proc preview rounds to 15 / 23. |
| Data versions | Polaria commit `5fe8c01`; Polaria-data `v0.5.0`, engine schema 5 | Current pinned app and game-data release |

The production Tauri request path has a regression for the configuration: 11.4% status chance, 2.15× status duration, 13.5625/s fire rate, 2.2 m punch-through, the Emerald's +3 stack-cap input, and rounded pre-proc damage of 15/23. Rust regressions cover the 13-stack/98%-strip state and, with Corrosive procs forced to reach that state deterministically, the modded Braton's post-strip body hits rounding to 83/133. Those match the in-game recording. The user confirmed the recording uses the latest live game version; its exact build label is not needed for this reference.

## Full-build candidate: Excalibur Umbra and Exalted Umbra Blade

The user supplied an in-game build to use after the Braton baseline. The corresponding app loadout was saved as **Excalibur Umbra · Warcry**. The screenshots establish these inputs, but they do not yet provide a target or a damage observation suitable for a parity claim:

| Input | Captured from the supplied build | Still needed for a reference comparison |
| --- | --- | --- |
| Warframe | Excalibur Umbra, rank 30, 8 Forma; displayed Ability Strength 177%, Duration/Efficiency/Range 100%. | Confirm active loadout values after the app's catalog/data version is recorded. |
| Abilities and Focus | Ability 3 is replaced with Helminth Warcry; Naramon is selected. | Confirm Warcry active state and any combo/trigger conditions for the observation. |
| Warframe mods and Arcanes | The supplied screenshot shows Ready Steel, Primed Sure Footed, Umbral Intensify/Vitality/Fiber, Primed Flow, Hunter Adrenaline, Eternal War, Rapid Resilience, Chromatic Blade; Arcane Persistence and Arcane Blessing. | Capture exact ranks/settings in a structured record; screenshot rank labels are not a complete effect trace. |
| Exalted weapon | Exalted Umbra Blade with Exalted Blade, Dispatch Overdrive, Sacrificial Pressure/Steel, Virulent Scourge, Volcanic Edge, Condition Overload, Melee Elementalist, Galvanized Reflex, and Life Strike visible. | Capture exact mod ranks, weapon attack mode, combo multiplier, and damage readout. |
| Target and game build | Not specified in the supplied screenshots. | Record enemy, level, faction, Steel Path, body part, game update/build, and controlled hit conditions. |

Use this as the full-loadout vertical slice after the modded Braton status case is completed. The unmodded Braton remains the isolated core weapon/enemy baseline before combined Warframe, Helminth, Focus, set-bonus, and Exalted-weapon interactions.

## Capture template for each mechanic

```text
Case ID:
Game build:
Polaria commit and Polaria-data release:
Warframe / rank / mods / Arcanes / shards / Focus:
Weapon / variant / rank / attack mode / mods / Arcane / Riven:
Companion / weapon or claws / mods:
Target / faction / level / Steel Path / body part:
Buffs, debuffs, active stacks, and timing:
Observed in-game values (include units and rounding):
Expected Polaria values and tolerance:
Evidence file:
Known differences / unresolved source questions:
```

Keep one case focused on one mechanic where possible. Add the paired engine/UI regression first, then attach the observed game values and mark the coverage row **Verified** only after the comparison passes.

## Planned progression

1. Unmodded Braton baseline: base profile, hit path, target scaling, crit and status rolls.
2. One variable at a time: elemental composition, multishot, criticals, armor, shields, and status effects.
3. Finish the modded Braton case: capture an in-game body-hit value after the Tauforged Emerald reaches 13 Corrosive stacks, then compare the hit against Polaria with the same target state.
4. Full loadout: use the captured Excalibur Umbra / Warcry / Naramon / Exalted Umbra Blade build after the Braton status case; fill its missing target, game-build, and damage-observation fields first.
5. Stateful effects: kills, timed stacks, reloads, ability casts, companion precepts, and other triggers.
