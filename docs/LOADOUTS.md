# Named loadouts

Named loadouts are saved in the app's separate local user SQLite database (`polaria-user.sqlite3`). They remain available after closing and reopening the desktop app and are stored on this device; no account or network service is involved. Game catalogs are stored separately in a read-only database. Existing saved records are copied from the old combined database the first time the app starts with split storage.

Open **Saved Loadouts** from the left menu to manage named builds:

1. Enter a name under **Save as** and select **Save loadout**. Saving with an existing name (case-insensitive) updates that saved entry.
2. Select **Load build** on a saved entry to restore it. The app reloads the relevant weapon profile and mod options, then opens the damage simulation screen.
3. Use **Delete** on a saved entry; the app asks before deleting it.

The saved record includes the Warframe and its mods/abilities, primary/secondary/melee gear and their mods, Incarnon and adversary configurations, Riven details, companion and companion-weapon builds, focus/Parazon context, shards/arcanes/aura, target setup, simulation options, and which effects are included in calculations. Companion mod slots are saved separately from the companion's claw or selected robotic weapon build. The current visible screen is also restored.

Archon Shards are configured per socket by selecting a shard color, then one of that color's available upgrades, plus its Tauforged state. The selector lists the six shard colors and their upgrade choices. Existing version 1 saves that used the earlier direct effect selector are normalized when loaded, preserving the Crimson and Violet melee critical damage selections. In damage calculations, the currently modeled shard bonus is melee critical damage; the other selected shard upgrades are saved as build configuration but are not yet applied by the damage model.

The save format is currently version 1. Each saved item is keyed by its case-insensitive name and has an update timestamp. The SQLite schema already contains the `saved_builds` table; CRUD access is implemented in the Rust database module and exposed to the UI through Tauri commands. The database round-trip and overwrite behavior are covered by the named-loadout regression test in [`TESTING.md`](TESTING.md).
