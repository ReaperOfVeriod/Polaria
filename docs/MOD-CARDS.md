# Mod cards and Arsenal layout

## Sources and construction

The full card face is assembled from separate layers, as documented by the [WARFRAME Wiki Mod Assets page](https://wiki.warframe.com/w/Mod/Assets): rarity background and frame, exported mod artwork, polarity/drain backer, rank indicators, side lights, and compatibility tab. The Wiki notes that full card images are composed from those pieces rather than delivered as one finished image.

Polaria keeps the reusable frame components under `desktop/static/mod-assets/`. They are pinned to WFCD/genesis-assets commit `b1a88bfc13ede3779ce6d7a44ed8e85105009cc9`; source and license information are in that directory. Individual mod images and localized rank stats come from the pinned Public Export snapshot and normalized database records. The app needs network access to show mod artwork; selection, build state, and calculations continue to use local data.

## Current presentation

- Equipped weapon and Warframe mods use compact framed cards in the slot grid. Hovering or keyboard-focusing a card opens a larger composed card with its configured rank, polarity, drain, compatibility, artwork, and rank effect.
- The searchable mod collection uses a bounded two-row horizontal inventory grid of portrait cards, matching the in-game card orientation. The collection scrolls independently: mouse-wheel or trackpad vertical scrolling over it moves the cards left and right, while the rest of the page keeps its normal vertical scroll. Cards can be dragged onto compatible slots or selected with a click; installed cards are marked and cannot be duplicated within the same item.
- Standard weapon slots keep the game's left-to-right, top-to-bottom order in a four-column grid at desktop widths. The Arcane and Exilus slots stay in the adjacent special-slot column; the layout only stacks on narrow windows.
- Weapon Exilus, Warframe Aura, standard, and Exilus slots use the same card presentation. Utility mods can be placed in Exilus slots when the adapter is installed.
- Common, Uncommon, Rare, Legendary, Galvanized, and Amalgam families have their corresponding bundled visual layers. Unsupported or newer families currently fall back to their exported rarity tier.

## Keeping it current

When a Public Export refresh changes a mod's image, rank values, rarity, polarity, or compatibility, regenerate the normalized catalog from that same pinned snapshot. When a card family or layer changes, update the local asset bundle, record its source revision and license, and add a visual/data regression check for a representative mod in that family.
