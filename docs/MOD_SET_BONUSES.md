# Mod set effects

## The important distinction

Most set bonuses are **extra effects shared by the equipped pieces**. They do not multiply every stat printed on each member card. The calculator must model those as loadout effects with the correct piece count, equipment scope, trigger, duration, and stacking behavior.

Only two sets in the currently audited scope directly scale the member mods' printed stat lines:

| Set | Rule | Polaria status |
| --- | --- | --- |
| Umbral | Two pieces increase Intensify by 25% and Vitality/Fiber by 30%; three increase Intensify by 75% and Vitality/Fiber by 80%. | Frame stat calculation already applies the multiplier. Equipped and library card text now reflects the active or projected set count. |
| Sacrificial | Both pieces increase each member's effects by 25%. | Card previews and supported weapon effects apply the two-piece bonus. |

The displayed Umbral values at max rank are therefore +55% / +77% Ability Strength for Intensify and +130% / +180% Armor for Fiber at two / three pieces; its +11% Tau Resistance line becomes +14.3% / +19.8% on Fiber. These are source-table-derived values and are not recorded as an in-game damage-parity result. See the [Umbra Mods](https://wiki.warframe.com/w/Umbra_Mods) and [Set Mods](https://wiki.warframe.com/w/Set_Mods) references.

## Other set bonuses still missing from combat calculation

This is a representative implementation register, not a claim that every set in the game has been exhaustively implemented. Cataloged members remain usable in builds, but these shared effects must not be presented as calculated until each one has a source-backed rule and regression coverage.

| Set / mechanic | What must be represented | Priority / dependency |
| --- | --- | --- |
| Augur | A portion of ability energy spent becomes shields/overshields; depends on energy spent, frame shield eligibility, and shield cap. | High for ability builds; needs an ability-cast/energy event model. |
| Gladiator | Adds melee critical chance per combo multiplier based on equipped pieces; requires combo state and rules for Warframe versus melee-slot pieces. | High for melee/exalted parity; needs melee combo events. |
| Vigilante | Chance for a primary critical hit to be upgraded by one critical tier; separate from ordinary critical chance. | High for primary weapons; needs critical-tier event simulation. |
| Hunter | Companion damage bonus against Slash-affected enemies; requires companion attacks and target Slash state. | High for companion builds; needs companion combat. |
| Boreal | Damage reduction while airborne, stacking by equipped pieces. | Medium; needs player movement/airborne state and incoming damage. |
| Carnis | Heavy-attack kill grants evasion and status immunity for a duration. | Medium; needs melee kill triggers and defensive state. |
| Aero / Motus / Proton | Aim-glide, landing, air-time, wall-latch and parkour triggered effects, including sleep or projectile/defensive effects. | Later; needs movement and event state. |
| Amar / Nira | Teleport, slam, and ability-driven set effects with weapon/target interactions. | Later; requires the corresponding movement/ability events. |
| Jugulus / Saxum | Slam-triggered attacks and lifted-enemy death explosions. | Later; requires slam, crowd-control, and area-hit simulation. |
| Mecha | Companion marking, status spread, and marked-target kill interaction. | Later; requires companion targeting and multi-target status events. |

The Wiki describes set effects as distinct shared bonuses that grow with the number of set pieces. Its tables also document examples such as Augur shield conversion, Gladiator combo-scaled melee critical chance, Vigilante primary critical-tier enhancement, and conditional Hunter/Boreal/Carnis effects. See [Set Mods](https://wiki.warframe.com/w/Set_Mods), [Augur Set](https://wiki.warframe.com/w/Augur_Set), [Gladiator Set](https://wiki.warframe.com/w/Gladiator_Set), and [Mods](https://wiki.warframe.com/w/Mods).

## Implementation rule

Represent each shared bonus separately from member `rankStats`, with its set identity, count rules, accepted equipment slots, trigger/state requirements, stacking scope, and calculation category. Keep unsupported effects explicitly unsupported until the simulator has the necessary state. Never fake support by multiplying unrelated card stats.
