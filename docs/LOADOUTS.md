# Named loadouts

Named loadouts are saved in the app's separate local user SQLite database (`polaria-user.sqlite3`). They remain available after closing and reopening the desktop app and are stored on this device; no account or network service is involved. Game catalogs are stored separately in a read-only database. Existing saved records are copied from the old combined database the first time the app starts with split storage.

Open **Saved Loadouts** from the left menu to manage named builds:

1. Enter a name under **Save as** and select **Save loadout**. Saving with an existing name (case-insensitive) updates that saved entry.
2. Select **Load build** on a saved entry to restore it. The app reloads the relevant weapon profile and mod options, then opens the damage simulation screen.
3. Use **Delete** on a saved entry; the app asks before deleting it.

The saved record includes the Warframe and its mods/abilities, primary/secondary/melee gear and their mods, Incarnon and adversary configurations, Riven details, companion and companion-weapon builds, focus/Parazon context, shards/arcanes/aura, target setup, simulation options, and which effects are included in calculations. Companion mod slots are saved separately from the companion's claw or selected robotic weapon build. The current visible screen is also restored.

Archon Shards are configured per socket by selecting a shard color, one of that color's upgrades, and its Tauforged state. The UI lists six colors and their available upgrades. Current effects are applied in distinct places: Crimson Ability Strength/Duration and Azure Health/Shield/Energy contribute to Warframe stat readouts; Emerald Corrosive stack extensions are sent to the weapon status simulation; Crimson and Violet melee Critical Damage affect weapon calculations. Violet melee Critical Damage doubles when the high-energy condition is enabled. Other selectable upgrades are stored in the loadout but are not yet applied to calculations. The upgrade list and calculation coverage are not equivalent; check [COVERAGE.md](COVERAGE.md) before assuming an option is modeled.

Other loadout inputs also have different levels of effect support. Focus school selection is saved, and Madurai Sling Strength can be manually marked active for the Warframe ability-strength readout. Power Drain can be manually marked ready after a Mercy kill and contributes +50% Ability Strength to modeled ability effects. The modeled Warframe Arcanes are Arcane Fury for melee damage and Arcane Avenger for critical chance. Aura support includes Growing Power's manually activated Ability Strength and Corrosive Projection's enemy armor reduction; Steel Charge contributes melee damage and Ready Steel contributes initial melee combo. These are configuration snapshots: the app does not simulate their triggering gameplay unless stated otherwise.

The save format is currently version 1. Each saved item is keyed by its case-insensitive name and has an update timestamp. The SQLite schema already contains the `saved_builds` table; CRUD access is implemented in the Rust database module and exposed to the UI through Tauri commands. The database round-trip and overwrite behavior are covered by the named-loadout regression test in [`TESTING.md`](TESTING.md).
