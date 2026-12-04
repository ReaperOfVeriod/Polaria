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

The saved app loadout is **Excalibur Umbra · Warcry**. The 69-second in-game recording `Screencast_20261204_212823.webm` fills in the target setup and shows the Exalted Blade stat panel. The clip was reviewed across its timeline, with the combat sequence sampled at 10 fps and key setup/impact frames inspected at full resolution.

| Input | Captured value | Evidence status |
| --- | --- | --- |
| Game build | Latest live Warframe version at capture | User-confirmed; exact build label was not recorded. |
| Warframe | Excalibur Umbra, rank 30, 8 Forma; displayed Ability Strength 177%, Duration/Efficiency/Range 100%. | In-game configuration panel in the recording. |
| Abilities and Focus | Ability 3 replaced with Helminth Warcry; Naramon selected. | Configuration shown. Whether Warcry was active during any particular hit is not established by the clip. |
| Warframe mods and Arcanes | Ready Steel, Primed Sure Footed, Umbral Intensify, Umbral Vitality, Umbral Fiber, Primed Flow, Hunter Adrenaline, Eternal War, Rapid Resilience, Chromatic Blade; Arcane Persistence and Arcane Blessing. | Shown in the in-game configuration. Their effects and activation state are not all established for the observed attacks. |
| Exalted weapon | Exalted Umbra Blade, rank 10, with Exalted Blade, Dispatch Overdrive, Sacrificial Pressure, Sacrificial Steel, Virulent Scourge, Volcanic Edge, Condition Overload, Melee Elementalist, Galvanized Reflex, and Life Strike; Melee Influence equipped. | Shown in the in-game weapon configuration. The visible installed ranks are recorded below. |
| Exalted Blade readout | Attack speed 0.917; range 2.8 m; slam attack 4,813.4; slide attack 5,157.2; combo duration 5 s; follow-through 100%; critical chance 56.2%; critical damage 8×; status 112.7%; Electricity 1,093.9; Gas 1,312.7; total damage 2,406.7. | In-game weapon stat panel before the combat sequence. This is a useful stat-parity target, separate from a hit-damage claim. |
| Installed Exalted Blade mods | Exalted Blade rank 10; Dispatch Overdrive 9; Sacrificial Pressure 8; Sacrificial Steel 8; Virulent Scourge 4; Volcanic Edge 7; Condition Overload 8; Melee Elementalist 5; Galvanized Reflex 6; Life Strike 4. | Rank badges visible in the in-game configuration panel. |
| Target | One Lancer, level 220; Steel Path off; AI paused; one of 20 enemy slots used. | Simulator-spawner panel in the recording. Other spawner toggles shown are off. |
| Combat observation | Exalted Blade is active; the combo counter changes during repeated attacks. Floating damage values appear during the sequence, including overlapping hit/status numbers. | Not a controlled direct-hit observation: hit location, exact attack event, active Warcry/other buffs, target status history, and combo state at each number cannot be isolated. Do not mark damage parity verified from these numbers. |

This capture is enough to instantiate the full-build test inputs and gives us a concrete in-game Exalted Blade stat target. It is not enough to validate a single damage result because the fight combines repeated attacks, a changing combo counter, and unresolved buff/status state. The next vertical-slice step is to trace the captured weapon stats through the pinned catalog and request builder, then add a separate controlled hit assertion only for a hit whose event and active conditions are identifiable. The unmodded Braton remains the isolated core weapon/enemy baseline before combined Warframe, Helminth, Focus, set-bonus, and Exalted-weapon interactions.

## Sacrificial set-scaled card values

The user supplied an in-game card capture with both Sacrificial Pressure and Sacrificial Steel equipped. Sacrificial Pressure displays **+137.5% Melee Damage** and **×1.7 Damage to Sentients**. The Public Export strings are the unboosted mod values; Polaria must apply the active two-piece set bonus before rendering either installed card or its hover preview. The Wiki's max-rank table lists the underlying set-scaled values as +137.5% and ×1.65; the game's card rounds the multiplier to one decimal place ([Warframe Wiki: Sacrificial Pressure](https://wiki.warframe.com/w/Sacrificial_Pressure)). This is a card-stat reference, not an in-game damage-parity case.

## Umbral set-scaled mod values

Umbral's set scaling already fed the Warframe stat readout, but the mod cards and hover previews were still reading the raw Public Export values. Polaria now renders the active set-scaled value for equipped Umbral mods and projects the value a library card would have after equipping it. For example, with all three pieces equipped, max-rank Umbral Intensify displays **+77% Ability Strength** and **+19.25% Tau Resistance**; with two pieces, max-rank Umbral Fiber displays **+130% Armor** and **+14.3% Tau Resistance**. These values follow the Wiki's per-member scaling tables ([Warframe Wiki: Umbra Mods](https://wiki.warframe.com/w/Umbra_Mods), [Set Mods](https://wiki.warframe.com/w/Set_Mods)). Automated tests cover the two- and three-piece thresholds and the preview display. No separate in-game damage-parity case has been recorded for this set.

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
3. Verified modded Braton status case: preserve the recorded 83/133 body-hit result after 13 Corrosive stacks and 98% armor strip as a regression reference.
4. Full loadout: trace the recorded Excalibur Umbra / Warcry / Naramon / Exalted Umbra Blade weapon-stat readout through catalog, request, and simulator. Use a distinct controlled hit for damage parity; the level-220 Lancer capture establishes the scenario but its mixed attack sequence is not a single-hit reference.
5. Stateful effects: kills, timed stacks, reloads, ability casts, companion precepts, and other triggers.
