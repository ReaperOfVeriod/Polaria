# Reference cases and in-game parity

This is the evidence notebook for comparisons against the live game. Synthetic regressions verify that the engine follows its own documented rules; only a controlled game observation can promote a mechanic to **Verified**. See [coverage evidence labels](COVERAGE.md#evidence-labels).

## First reference: unmodded Braton

The first baseline is an unmodded standard Braton. It isolates weapon base stats, enemy scaling/armor, hit damage, criticals, and status before introducing loadout interactions.

| Input | Initial value | Capture/confirmation needed |
| --- | --- | --- |
| Weapon | Braton (standard, not a variant) | Confirm rank and exact variant in Arsenal |
| Weapon mods | None | Verify no installed mods, Arcane, Riven, or adapter effect |
| Weapon level | Rank 30 | Capture Arsenal base damage, critical chance/multiplier, status chance, fire rate, magazine, reload |
| Target | Lancer, level 50, normal path | Confirm exact Codex/Simulacrum enemy and displayed level |
| Hit | Body, direct hit | Record damage numbers and whether a critical/status proc occurred |
| External effects | None | Disable Warframe buffs, Focus, shards, companion effects, and target debuffs |
| Game build | Pending | Record the current client build/update |
| Expected app data | Polaria-data `v0.4.0`, engine schema 4 | This is the app's pinned artifact. Schema 5 is supported by code but is not the pinned release; record an explicit data override if a case uses it. |

This is a proposed reproducible setup, not an in-game-verified result. Do not compare one random hit against an average or a critical hit. Record several clean body hits or use a deterministic game-side condition; separate direct-hit, critical, and status-tick observations. Store the screenshot/video and exact conditions alongside the expected values before changing the engine.

### Current Polaria output (not an in-game observation)

The selected UI defaults were traced through `makeBuildRequest`, the Tauri `build_result` command, the pinned schema-4 SQLite catalog, and the production simulator. The calculation regression now asserts this result using the pinned data and a fixed seed (`20261130`):

| Output | Polaria result |
| --- | ---: |
| Braton base damage | 24.0: Impact 7.92, Puncture 7.92, Slash 8.16 |
| Critical chance / multiplier | 12% / 1.6× |
| Status chance | 6% |
| Fire rate / magazine / reload | 8.75/s / 45 / 2.0s |
| Level-50 Lancer base stats | 100 Health / 100 Armor / 0 Shields |
| Level-50 Lancer scaled stats (normal path) | 5,845.2207 Health / 553.7463 Armor / 0 Shields |
| 30-run, 10-second mean simulated damage | 133.7325 DPS (sample standard deviation 7.000) |

The first simulated projectile in the fixed-seed batch is a tier-1 critical and displays 27.4031 damage. That seeded hit is a regression anchor only; it is not the expected value of a normal non-critical hit and must not be compared to one arbitrary in-game number. A controlled in-game capture is still needed to establish whether the game agrees with the catalog values, enemy scaling, critical/status behavior, and average damage.

### Styanax gameplay capture: useful observation, not a clean Braton baseline

The 2026-12-04 capture shows Styanax Prime at 1,025 shields, a level-50 Lancer, and Braton hit numbers of 22 (normal) and 35 (critical). The paired Polaria screenshot uses a Braton with 24 base damage, no listed mods, and `+0.0%` weapon/loadout damage bonus; its modeled body hits are 17.11 / 27.37 (displayed 17 / 27). The capture does not show Braton mods, weapon Arcane stacks, or target debuffs, so it cannot yet be treated as the same build.

The Lancer armor scaling and body multiplier match the current Wiki: 100 base armor scales to 553.746 at level 50, and the Lancer body multiplier is 1× ([Enemy Level Scaling](https://wiki.warframe.com/w/Enemy_Level_Scaling), [Lancer](https://wiki.warframe.com/w/Lancer)). Under Polaria's current armor curve this gives a 0.5924 health-damage factor. Styanax's Hoplite passive contributes about +25.6 percentage points of weapon critical chance at 1,025 shields ([Styanax passive](https://wiki.warframe.com/w/Passives)); it changes critical frequency, not the damage values of fixed normal/critical tiers. The `both` readout previously forced the displayed critical chance to 0%; the UI now keeps natural critical chance for the combat simulation and reports the separate forced-hit comparison.

The observed 22/35 pair implies roughly 28% more base damage than the no-bonus Polaria case. One active max-rank Primary Merciless stack is a plausible contributor (+30% damage; [Primary Merciless](https://wiki.warframe.com/w/Primary_Merciless)), but the clip does not establish that it was equipped or active; do not assume it as a verified cause. Capture the Braton mod/Arcane screen and any active target debuff state before changing the no-bonus baseline.

## Full-build candidate: Excalibur Umbra and Exalted Umbra Blade

The user supplied an in-game build to use after the Braton baseline. The corresponding app loadout was saved as **Excalibur Umbra · Warcry**. The screenshots establish these inputs, but they do not yet provide a target or a damage observation suitable for a parity claim:

| Input | Captured from the supplied build | Still needed for a reference comparison |
| --- | --- | --- |
| Warframe | Excalibur Umbra, rank 30, 8 Forma; displayed Ability Strength 177%, Duration/Efficiency/Range 100%. | Confirm active loadout values after the app's catalog/data version is recorded. |
| Abilities and Focus | Ability 3 is replaced with Helminth Warcry; Naramon is selected. | Confirm Warcry active state and any combo/trigger conditions for the observation. |
| Warframe mods and Arcanes | The supplied screenshot shows Ready Steel, Primed Sure Footed, Umbral Intensify/Vitality/Fiber, Primed Flow, Hunter Adrenaline, Eternal War, Rapid Resilience, Chromatic Blade; Arcane Persistence and Arcane Blessing. | Capture exact ranks/settings in a structured record; screenshot rank labels are not a complete effect trace. |
| Exalted weapon | Exalted Umbra Blade with Exalted Blade, Dispatch Overdrive, Sacrificial Pressure/Steel, Virulent Scourge, Volcanic Edge, Condition Overload, Melee Elementalist, Galvanized Reflex, and Life Strike visible. | Capture exact mod ranks, weapon attack mode, combo multiplier, and damage readout. |
| Target and game build | Not specified in the supplied screenshots. | Record enemy, level, faction, Steel Path, body part, game update/build, and controlled hit conditions. |

Use this as the full-loadout vertical slice once the baseline is recorded. Keep the unmodded Braton as the simpler first case: it isolates the core weapon/enemy path before the combined Warframe, Helminth, Focus, set-bonus, and Exalted-weapon interactions.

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
3. Full loadout: use the captured Excalibur Umbra / Warcry / Naramon / Exalted Umbra Blade build after the Braton baseline; fill its missing target, game-build, and damage-observation fields first.
4. Stateful effects: kills, timed stacks, reloads, ability casts, companion precepts, and other triggers.
