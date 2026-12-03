# Warframe ability icons

The 264 icon files in this directory are sourced from the [Warframe Wiki ability data module](https://wiki.warframe.com/w/Module:Ability/data). The module-to-file mapping, per-file wiki page, and retrieval date are recorded in `manifest.json`. Icons are bundled locally so the ability tiles and configuration popup work without loading images from the network. The icons and game artwork remain the property of Digital Extremes.

Run `python3 scripts/sync_ability_icons.py` from the repository root to refresh the local icon set and generated lookup map. The script matches the normalized Warframe catalog by ability identifier and uses an unambiguous ability-name match for catalog entries whose internal identifier differs from the wiki module.
