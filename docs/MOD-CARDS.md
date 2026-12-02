# Mod cards and Arsenal layout

## Sources and construction

The full card face is assembled from separate layers, as documented by the [WARFRAME Wiki Mod Assets page](https://wiki.warframe.com/w/Mod/Assets): rarity background and frame, exported mod artwork, polarity/drain backer, rank indicators, side lights, and compatibility tab. The Wiki notes that full card images are composed from those pieces rather than delivered as one finished image.

Polaria keeps reusable frame components under `desktop/static/mod-assets/`. The legacy flat set is pinned to WFCD/genesis-assets commit `b1a88bfc13ede3779ce6d7a44ed8e85105009cc9`. The portrait card maker layers are copied from [Warframe Maker](https://warframemaker.com/) and kept in `desktop/static/mod-assets/warframemaker/`; see that directory's README for provenance and license caveat. Individual mod images and localized rank stats come from the pinned Public Export snapshot and normalized database records. The app needs network access to show mod artwork; selection, build state, and calculations continue to use local data.

## Current presentation

- The weapon editor follows the visible in-game upgrade layout: a weapon-stat rail on the left, eight standard slots in a four-column by two-row grid, and the Arcane and Exilus slots in a special column. Narrow windows reflow this arrangement instead of overflowing.
- Equipped weapon and Warframe mods use wide framed cards. Hovering or keyboard-focusing a card expands it from its tray position into a portrait card rendered by `desktop/src/lib/ModCardFace.svelte`. The portrait preview follows Warframe Maker's source layer proportions and family assets. It measures the text block to clip the centered artwork above the copy and applies a lower-edge fade; the radial rarity tint is omitted because it darkened the artwork in Polaria's preview. Card text and values still come from Polaria's normalized mod records. The browser top layer keeps the animation above the scrolling inventory.
- The weapon mod collection is a short dock with two horizontal rows of wide cards. Search, polarity filters, and name/drain sorting narrow the collection; vertical wheel input over the tray moves it left and right. Cards can be dragged onto slots or selected with a click; installed cards are marked and cannot be duplicated within the same item. During a drag, matching slot polarity receives green feedback, a mismatch receives red feedback, and unpolarized slots use the accent highlight.
- Selecting a weapon Arcane opens a dedicated picker with compatible Arcanes on the left and rank effects on the right. Arcane adapter and Exilus adapter requirements remain on the weapon editor.
- Weapon Exilus, Warframe Aura, standard, and Exilus slots use the same card presentation. Utility mods can be placed in Exilus slots when the adapter is installed.
- Common, Uncommon, Rare, Legendary, Galvanized, Amalgam, and Riven families use the Warframe Maker asset set and proportions. Unsupported or newer families fall back to their exported rarity tier.
- The portrait face composes the family's background, compatibility tab, mod artwork, side lights, drain backer, top frame, text, and active rank pips. A `ResizeObserver` keeps the artwork cutoff aligned to the actual text block as fonts and card dimensions change. The source layout reference is [Warframe Maker](https://warframemaker.com/); the compositing reference is the [WARFRAME Wiki Mod Assets page](https://wiki.warframe.com/w/Mod/Assets).
- The Warframe stats rail contains a two-by-two ability tile grid below the passive. Each tile retains its ability replacement and modeled buff controls, and displays the selected ability's white in-game icon. The supplied Nova icons are bundled under `desktop/static/ability-icons/`; other ability IDs use the Wiki's `Icon(xWhite).png` thumbnail naming convention and hide the image if that file is unavailable. The bundled 50 px thumbnails come from the Wiki's Null Star, Antimatter Drop, Wormhole, and Molecular Prime image files.

## Card attributes and source data

The card presentation follows the attributes documented by the [Warframe Wiki Mod page](https://wiki.warframe.com/w/Mod#Attributes): name and rank effect, item compatibility, special family/indicator, drain and polarity, rank, and rarity. Polaria currently gets effect text, compatibility, drain, polarity, rank range, rarity, and artwork from its local public-export catalog. Newlines in exported rank effects must be preserved so multi-part effects (for example, Galvanized Scope's weak-point hit and kill effects) remain distinct in the expanded card. The enlarged card reserves a separate footer for compatibility and rank pips, and its effect text is constrained to the space above that footer.

The catalog does not provide the player's owned stack quantity, so Polaria does not display a quantity badge. Set membership and special indicators should only be shown when the source data explicitly identifies them; name prefixes alone are not a complete data model for those attributes.

## Keeping it current

When a Public Export refresh changes a mod's image, rank values, rarity, polarity, or compatibility, regenerate the normalized catalog from that same pinned snapshot. When a card family or layer changes, update the local asset bundle, record its source revision and license, and add a visual/data regression check for a representative mod in that family.
