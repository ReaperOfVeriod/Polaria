# Kuva, Tenet, and Coda weapons

## Implemented

- The 51 Kuva, Tenet, and Coda weapons already present in the database are identified as adversary variants from their database weapon records.
- Their Public Export base damage types remain intact, including innate elements such as Radiation, Corrosive, Toxin, Heat, and Blast.
- The weapon screen accepts the Valence bonus element and displayed percentage for the player's copy. The supported types are Impact, Heat, Cold, Electricity, Toxin, Magnetic, and Radiation; the bonus must be 25–60%.
- The bonus is added to weapon base damage before weapon elemental mods. It therefore contributes to the modded base used for quantization and base-damage-scaled effects.
- The builder allows adversary weapon rank 40. The user enters the element and percentage because the current value varies by copy and is not included in the Public Export.
- Kuva/Tenet identify their bonus as progenitor-based (or store-rolled for shop Tenet weapons); Coda identifies its bonus as store-rolled.

The calculator reads weapon and mod profiles from its SQLite-backed catalog. Valence configuration is attached to the selected weapon in the active builder session.

## Mechanics still missing

The generic Valence bonus is modeled; it does not mean every weapon-specific behavior is implemented. Attack modes and conditional mechanics still need per-weapon validation and modeling. Examples include:

- Kuva Bramma cluster-bomb submunitions, radial falloff, and ammo behavior.
- Kuva Zarr's cannon and barrage modes, Kuva Hek's alternate salvo, and Kuva Nukor's beam chaining and microwave effect.
- Tenet Tetra's grenade mode, Tenet Diplos' lock-on fire, Tenet Plinx's charged shot, and Tenet Ferrox' thrown spear.
- Coda Catabolyst's reload grenade, Coda Bubonico's regenerative ammo and alternate fire, Coda Motovore's physical-damage-dependent bonuses, and Dual Coda Torxica's spore spread.

Some standard innate damage types and status chances appear in the database base profile already. Unique forced statuses, mode-specific damage, chaining, delayed damage, conditional bonuses, ammo rules, and radial falloff should be treated as unsupported until they are explicitly represented and checked against in-game hits.

## Sources

- [Kuva weapons](https://wiki.warframe.com/w/Kuva_Weapons)
- [Tenet weapons](https://wiki.warframe.com/w/Tenet_Weapons)
- [Coda weapons](https://wiki.warframe.com/w/Coda)
- [Digital Extremes: Techrot Encore update 38.5](https://www.warframe.com/en/patch-notes/pc/38-5-0)
