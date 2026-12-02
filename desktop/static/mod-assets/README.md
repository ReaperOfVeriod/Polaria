# Mod card components

The legacy flat assets and polarity symbols in this directory come from [WFCD/genesis-assets](https://github.com/WFCD/genesis-assets), pinned at commit `b1a88bfc13ede3779ce6d7a44ed8e85105009cc9`. The source repository provides these static assets under Apache-2.0; its license is included here.

The portrait card family layers under `warframemaker/` are copied from the public [Warframe Maker](https://warframemaker.com/) card maker's `images/CardParts/` assets. Their layout and artwork clipping are adapted from the site's public HTML/CSS/JavaScript source. They are kept in a separate directory so their proportions and naming do not get mixed with the Genesis assets. Polaria's individual mod artwork is loaded from the hash-pinned Public Export manifest and is not copied into this directory.

The Warframe Maker source uses rarity-specific background images and transparent overlays: frame top, lower compatibility tab, side lights, drain backer, polarity, text, and active rank pips. The asset directory preserves those original filenames and family folders for Bronze, Silver, Gold, Legendary, Galvanized, Amalgam, Riven, and rank indicators. The portrait card face is assembled by `desktop/src/lib/ModCardFace.svelte`; artwork is centered and clipped at the measured start of the text block, with a bottom-edge fade. Its radial rarity tint is omitted because it darkened the mod artwork in Polaria's preview. Add corresponding source layers and a family mapping when introducing another card family.

Warframe Maker's asset site does not provide an explicit asset license on the source page. Keep these files attributable to Warframe Maker and check its current usage terms before redistributing Polaria or its bundled assets.
