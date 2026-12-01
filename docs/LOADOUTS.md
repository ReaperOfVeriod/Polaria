# Named loadouts

Named loadouts are saved in the app's local SQLite database. They remain available after closing and reopening the desktop app and are stored on this device; no account or network service is involved.

Open **Saved Loadouts** from the left menu to manage named builds:

1. Enter a name under **Save as** and select **Save loadout**. Saving with an existing name (case-insensitive) updates that saved entry.
2. Select **Load build** on a saved entry to restore it. The app reloads the relevant weapon profile and mod options, then opens the damage simulation screen.
3. Use **Delete** on a saved entry; the app asks before deleting it.

The saved record includes the Warframe and its mods/abilities, primary/secondary/melee gear and their mods, Incarnon and adversary configurations, Riven details, companion/focus/Parazon context, shards/arcanes/aura, target setup, simulation options, and which effects are included in calculations. The current visible screen is also restored.

The save format is currently version 1. Each saved item is keyed by its case-insensitive name and has an update timestamp. The SQLite schema already contains the `saved_builds` table; CRUD access is implemented in the Rust database module and exposed to the UI through Tauri commands. The database round-trip and overwrite behavior are covered by the named-loadout regression test in [`TESTING.md`](TESTING.md).
