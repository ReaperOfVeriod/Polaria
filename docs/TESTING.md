# Regression testing

Run the calculator regression suite from the repository root:

```sh
cargo test --manifest-path rust-engine/Cargo.toml
cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib
cd desktop
npm run check
npm run build
npm run test:arcanes
npm run test:loadout
npx playwright install firefox # once per machine
npm run test:e2e
```

The Rust weapon scenarios build cases through the SQLite-backed catalog. The Braton reference regression uses the pinned release artifact and fixed seed; other scenarios may use indexed checked-in source snapshots. Simulation assertions use fixed seeds; the same source snapshot and engine should produce the same result each time.

## Current representative weapon coverage

Status-mechanic scenarios build cases through the SQLite-backed catalog, then run the deterministic simulation API. They cover Viral health amplification, Tau's rising proc rate, an Emerald-extended 14-stack Corrosive full-strip scenario, and the five damage-over-time proc families alongside non-DoT statuses. `npm run test:loadout` checks that normal and Tauforged Emerald UI selections map to +2/+3 stack-cap inputs and that disabling shard effects removes them. The Tauri command-path test builds a Braton case from a JSON-shaped request, confirms two shard bonuses reach that case as +5, and invokes the simulator; it does not assert the damage result. The separate Corrosive regression uses a synthetic +4 stack-cap input and asserts a damage increase at 14 procs. Rifle, pistol, and shotgun Galvanized Multishot mods each have a configured repeated-target scenario that checks the mod's stack cap and timed decay.

Playwright runs the actual Svelte page in Firefox with a stub only at the Tauri IPC boundary. It covers every top-level screen, mod equip, drag between slots, right-click removal, calculation request construction/readout, Warframe stats, Warcry/Naramon state, and Phoenix Talons unlock/rank mapping. The Warcry scenario asserts the requested melee-speed bonus is constructed; it does not run the real simulator. The Tauri command-path integration tests deserialize request shapes, build cases through the checked-in SQLite catalog, apply supported bonuses, and invoke the production simulator. Rust damage scenarios assert deterministic engine behavior. This is a CI smoke/regression layer, not a substitute for controlled in-game capture validation or exhaustive permutation testing. The Braton/Lancer paired Focus result is user-confirmed in [`REFERENCE-CASES.md`](REFERENCE-CASES.md); the game build remains unrecorded.

| Family / edge case | Regression scenario | Assertions |
| --- | --- | --- |
| Ordinary firearm | Unmodded Braton, Lancer level 50, normal path | UI E2E asserts the no-mod request defaults; pinned-data Rust regression asserts base weapon stats, scaled enemy health/armor, 30-run mean DPS, and the fixed-seed first hit. A forced non-critical case protects the 17/27 no-Focus display pair. |
| Corrosive build-up and armor strip | Modded standard Braton, Lancer level 220, Tauforged Emerald +3 Corrosive cap | Tauri regression protects the exact loadout inputs and pre-proc 15/23 preview; Rust regression forces Corrosive buildup to 13 stacks and protects post-strip body-hit rounding of 83/133 against the in-game recording. |
| Madurai Phoenix Talons | Braton, Lancer level 50; Madurai off vs Phoenix Talons Rank 4 | Focus UI E2E asserts the unlock/rank becomes a +30% Phoenix Talons request bonus. Rust tests verify physical-weight allocation and the full database-backed Braton hit pair (about 21.8/34.9, displayed 22/35); the no-Focus case displays 17/27. |
| Elemental status combinations | Braton with each pair of Heat, Cold, Electricity, and Toxin mods | All six pairs produce Blast, Radiation, Gas, Magnetic, Viral, or Corrosive; the source primary types are consumed. |
| Elemental slot hierarchy | Amprex with Stormbringer, Cryo Rounds, and Hellfire in that order | Innate Electricity moves to the position of its matching mod, then combines with Cold as Magnetic; Heat stays separate. |
| Combined-element status selection | Braton with Cryo Rounds + Infected Clip and forced 100% status chance | Proc log contains no separate Cold or Toxin procs once those damage types combine into Viral. |
| Conditional Multishot mods | Braton/Galvanized Chamber, Lato/Galvanized Diffusion, and Strun/Galvanized Hell against consecutive identical targets | Stacks increase after kills to their respective cap (5/4/4), apply the rank-specific bonus, and decay after 20 seconds. |
| Weapon Arcane SQLite records and compatibility | Primary Merciless, Secondary Deadhead, Melee Exposure, Cascadia Flare, Conjunction Voltage, Longbow Sharpshot, Shotgun Vendetta | The slot lookup returns all 15 Primary, 17 Secondary, and 12 Melee Arcanes with rank rows and bow/shotgun subtype metadata. Weapon profiles expose Bow/Shotgun class metadata for UI filtering. |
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

Weapon Arcane damage snapshots currently cover Primary/Secondary Merciless, Deadhead, and Dexterity; Primary Frostbite, Blight, and Crux; Cascadia Flare, Accuracy, and Overcharge; Secondary Shiver; and Melee Exposure, Animosity, Retaliation, Careen, and Assimilation. `npm run test:arcanes` checks the rank-text-to-effect parsing for these newer stat families and ensures unknown effects are not guessed. Values and rank tables come from SQLite. Active stacks or conditions are held constant over a simulation; kill/status/ability triggers, stack timers/decay, and additional utility lines are not fully simulated. The complete inventory and remaining model gaps are tracked in [WEAPON_ARCANES.md](WEAPON_ARCANES.md). Add damage regression scenarios with each Arcane mechanic, rather than relying on the inventory test alone.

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

Promote a mechanic from “implemented” to “verified” only after a controlled in-game reference records the exact weapon configuration, target, hit location, buffs, and expected readout. Record the game build when visible; a user-confirmed latest-live-version note is sufficient when the exact build label is unavailable.
