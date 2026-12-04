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
| Expected app data | Polaria-data `v0.4.0`, schema 4 | The app lockfile pins this release; update only by an intentional data refresh |

This is a proposed reproducible setup, not an in-game-verified result. Do not compare one random hit against an average or a critical hit. Record several clean body hits or use a deterministic game-side condition; separate direct-hit, critical, and status-tick observations. Store the screenshot/video and exact conditions alongside the expected values before changing the engine.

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
3. Full loadout: use the user's selected Nova/Panzer build after the baseline and its exact configuration are captured.
4. Stateful effects: kills, timed stacks, reloads, ability casts, companion precepts, and other triggers.
