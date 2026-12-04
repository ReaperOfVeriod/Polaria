# Warframe ability icons

The icon files in this directory are sourced from the [Warframe Wiki ability data module](https://wiki.warframe.com/w/Module:Ability/data). The module-to-file mapping, per-file wiki page, and retrieval date are recorded in `manifest.json`. Icons are bundled locally so the ability tiles and configuration popup work without loading images from the network. The icons and game artwork remain the property of Digital Extremes.

Run `python3 scripts/sync_ability_icons.py` from the repository root to refresh the local icon set and generated lookup map. The script matches all `Suits` records in the Public Export—including Excalibur Umbra's variant-specific abilities—by ability identifier, then uses an unambiguous ability-name match when the internal identifier differs from the Wiki module.
