# Regression testing

Run the calculator regression suite from the repository root:

```sh
cargo test --manifest-path rust-engine/Cargo.toml
cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib
cd desktop && npm run check
```

The Rust weapon scenarios build cases through the SQLite-backed catalog, using the checked-in normalized data and source snapshots. This catches accidental differences between direct JSON access and the database path used by the app. Simulation assertions use fixed seeds; the same source snapshot and engine should produce the same result each time.

## Current representative weapon coverage

| Family / edge case | Regression scenario | Assertions |
| --- | --- | --- |
| Ordinary firearm | Braton | Public Export base damage, Lancer selection, normal non-beam profile, and rejection of an invalid adversary bonus. |
| Elemental status combinations | Braton with each pair of Heat, Cold, Electricity, and Toxin mods | All six pairs produce Blast, Radiation, Gas, Magnetic, Viral, or Corrosive; the source primary types are consumed. |
| Elemental slot hierarchy | Amprex with Stormbringer, Cryo Rounds, and Hellfire in that order | Innate Electricity moves to the position of its matching mod, then combines with Cold as Magnetic; Heat stays separate. |
| Combined-element status selection | Braton with Cryo Rounds + Infected Clip and forced 100% status chance | Proc log contains no separate Cold or Toxin procs once those damage types combine into Viral. |
| Weapon Arcane SQLite records | Primary Merciless, Secondary Deadhead, Melee Exposure | Slot-filtered data lookup returns indexed rank rows for all three weapon categories; search categorizes them as Arcanes. |
| Tenet, separate valence element | Tenet Flux Rifle + Toxin | Valence damage is 60% of attack base and remains a separate damage type. |
| Tenet beam, innate element combination | Tenet Glaxion + Toxin | Innate Cold and Toxin become 54.4 Viral; beam identity and 0.5 ammo cost are retained; status rolls are Viral and create no Toxin DoT. |
| Beam multishot | Tenet Glaxion + Split Chamber | The beam profile stays continuous and the installed mod changes the configured copy count. |
| Kuva adversary weapon | Kuva Karak + Cold | Valence damage is added while physical Impact, Puncture, and Slash remain. |
| Coda weapon with combined innate element | Coda Tysis + Toxin | Innate Corrosive remains separate from the added Toxin bonus. |
| Genesis Incarnon | Soma Prime, Incarnon Form | Transformed profile selection, form damage, and 8 pellets are preserved. |
| Melee family mechanic | Arca Titron, 5-charge heavy slam | Radial attack profile, Electricity damage, charge multiplier, and radius are retained. |
| Stale UI Valence value | No element selected, stale 25% remains | Tauri bridge clears the percentage; a selected element retains the entered percentage. |
| Named loadout storage | SQLite save slot | Save, case-insensitive overwrite/load, list, delete, and empty-name validation. |

These are regression checks for local implementation behavior and pinned data. They are **not** claims of full game parity. The values come from the snapshot identified in `rust-engine/data/normalized/manifest.json` and `rust-engine/data/weapon-wiki/manifest.json`; update those snapshots deliberately, then review any expected-value changes against sources or controlled game observations.

Weapon Arcane controls currently model configured active stacks for Primary/Secondary Merciless, Deadhead, and Dexterity, plus Melee Exposure and heavy-attack Melee Animosity. The configured stack count is held constant over a simulation; kill triggers, stack timers/decay, and Arcane effects outside these direct damage stats are not yet simulated. Add regression scenarios for each new Arcane effect before expanding this set.

## Adding a regression scenario

1. Name the mechanic and exact weapon/form in the test name.
2. Build through the public database-backed case API where possible; use explicit enemy, level, Steel Path setting, attack mode, Valence, mods, and duration.
3. Assert the smallest stable behavior: data profile, damage-type composition, multiplier, status event, or simulation output. Avoid asserting approximate full DPS if a direct invariant can catch the bug more clearly.
4. Use a fixed seed when testing randomized firing or status behavior. For averages, use a stated sample count and a tolerance that allows no game-version ambiguity.
5. Add the source and known limitation to `DAMAGE_MODEL.md` or `COVERAGE.md`. Keep in-game reference values separate from synthetic engine expectations.

## Next high-value coverage gaps

- Kuva Hek alternate salvo; Kuva Zarr cannon/barrage; Kuva Nukor chaining and microwave status.
- Tenet Arca Plasmor projectile behavior; beam ramp exceptions, beam target switching, chain beams, and ammo/reload boundaries.
- More Coda innate/secondary elements and weapon-specific attack profiles.
- Incarnon evolution arithmetic and stateful charge/form/ammo transitions for multiple Genesis and natural Incarnon families.
- Melee stance combos, forced procs, radial falloff, slam targeting, and heavy-attack timing.
- Status probability boundaries, status-specific DoT inheritance, shield/Overguard break behavior, and special enemy defenses.
- UI request regressions for changing from an adversary weapon to a normal weapon, retaining per-weapon configuration, and simulation-duration readouts.

Promote a mechanic from “implemented” to “verified” only after a controlled in-game reference records the game build, exact weapon configuration, target, hit location, buffs, and expected readout.
