use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

const SCHEMA_VERSION: i64 = 1;
const INDEXER_VERSION: &str = "4";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub id: String,
    pub category: String,
    pub name: String,
    pub summary: String,
    pub source: String,
    pub payload: Value,
    pub score: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexStatus {
    pub database_path: String,
    pub entity_count: u64,
    pub source_count: u64,
    pub schema_version: i64,
    pub fingerprint: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedBuildSummary {
    pub name: String,
    pub updated_at: String,
}

pub fn save_build(path: &Path, name: &str, loadout: &Value) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err("Loadout name must be between 1 and 80 characters".into());
    }
    if !loadout.is_object() {
        return Err("Loadout data must be a JSON object".into());
    }
    let id = name.to_lowercase();
    let serialized =
        serde_json::to_string(loadout).map_err(|e| format!("serialize loadout: {e}"))?;
    let now = unix_timestamp().to_string();
    let conn = open_user(path)?;
    conn.execute(
        "INSERT INTO saved_builds(build_id,name,loadout_json,created_at,updated_at)
         VALUES(?1,?2,?3,?4,?4)
         ON CONFLICT(build_id) DO UPDATE SET name=excluded.name,
           loadout_json=excluded.loadout_json, updated_at=excluded.updated_at",
        params![id, name, serialized, now],
    )
    .map_err(|e| format!("save named loadout: {e}"))?;
    Ok(())
}

pub fn list_saved_builds(path: &Path) -> Result<Vec<SavedBuildSummary>, String> {
    let conn = open_user(path)?;
    let mut statement = conn
        .prepare("SELECT name,updated_at FROM saved_builds ORDER BY lower(name),name")
        .map_err(|e| format!("prepare saved loadout list: {e}"))?;
    let rows = statement
        .query_map([], |row| {
            Ok(SavedBuildSummary {
                name: row.get(0)?,
                updated_at: row.get(1)?,
            })
        })
        .map_err(|e| format!("list saved loadouts: {e}"))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("read saved loadout list: {e}"))
}

pub fn load_build(path: &Path, name: &str) -> Result<Value, String> {
    let conn = open_user(path)?;
    let serialized: String = conn
        .query_row(
            "SELECT loadout_json FROM saved_builds WHERE build_id=?1",
            [name.trim().to_lowercase()],
            |row| row.get(0),
        )
        .map_err(|e| format!("load named loadout {name:?}: {e}"))?;
    serde_json::from_str(&serialized).map_err(|e| format!("parse saved loadout: {e}"))
}

pub fn delete_build(path: &Path, name: &str) -> Result<bool, String> {
    let conn = open_user(path)?;
    conn.execute(
        "DELETE FROM saved_builds WHERE build_id=?1",
        [name.trim().to_lowercase()],
    )
    .map(|changed| changed > 0)
    .map_err(|e| format!("delete named loadout: {e}"))
}

fn unix_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

fn open(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create database directory: {e}"))?;
    }
    let conn = Connection::open(path).map_err(|e| format!("open SQLite database: {e}"))?;
    conn.busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| e.to_string())?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE IF NOT EXISTS app_meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS sources(
           source_id TEXT PRIMARY KEY, retrieved_at TEXT NOT NULL, manifest_sha256 TEXT NOT NULL,
           manifest_json TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS entities(
           entity_id TEXT PRIMARY KEY, category TEXT NOT NULL, name TEXT NOT NULL,
           lookup_name TEXT NOT NULL, summary TEXT NOT NULL, source_id TEXT NOT NULL,
           payload_json TEXT NOT NULL,
           FOREIGN KEY(source_id) REFERENCES sources(source_id)
         );
         CREATE INDEX IF NOT EXISTS entities_category_name ON entities(category, lookup_name);
         CREATE VIRTUAL TABLE IF NOT EXISTS entity_search USING fts5(
           entity_id UNINDEXED, category UNINDEXED, name, summary, tokenize='unicode61 remove_diacritics 2'
         );
         CREATE TABLE IF NOT EXISTS saved_builds(
           build_id TEXT PRIMARY KEY, name TEXT NOT NULL, loadout_json TEXT NOT NULL,
           created_at TEXT NOT NULL, updated_at TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS reference_scenarios(
           scenario_id TEXT PRIMARY KEY, name TEXT NOT NULL, game_version TEXT,
           conditions_json TEXT NOT NULL, expected_json TEXT, evidence TEXT NOT NULL DEFAULT '',
           verification_status TEXT NOT NULL DEFAULT 'unverified', updated_at TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS damage_observations(
           observation_id TEXT PRIMARY KEY, scenario_id TEXT, observed_json TEXT NOT NULL,
           evidence TEXT NOT NULL DEFAULT '', observed_at TEXT NOT NULL,
           FOREIGN KEY(scenario_id) REFERENCES reference_scenarios(scenario_id)
         );",
    ).map_err(|e| format!("initialize SQLite schema: {e}"))?;
    let version: i64 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if version > SCHEMA_VERSION {
        return Err(format!(
            "database schema version {version} is newer than supported version {SCHEMA_VERSION}"
        ));
    }
    if version < SCHEMA_VERSION {
        conn.pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|e| e.to_string())?;
    }
    Ok(conn)
}

/// Open the immutable game catalog without creating tables or enabling WAL.
/// Polaria-data artifacts use schema v2 or newer; schema v1 remains readable
/// for older local indexes during the transition.
fn open_game_data(path: &Path) -> Result<(Connection, i64), String> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("open game data {} read-only: {e}", path.display()))?;
    let version = conn
        .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
        .map_err(|e| format!("read game data schema version: {e}"))?;
    if version != 1 && version != 2 && version != 3 && version != 4 && version != 5 {
        return Err(format!("unsupported game data schema version {version}"));
    }
    Ok((conn, version))
}

fn open_user(path: &Path) -> Result<Connection, String> {
    initialize_user_database(path, &[])?;
    Connection::open(path).map_err(|e| format!("open user database: {e}"))
}

fn v2_table(category: &str) -> Option<(&'static str, &'static str)> {
    Some(match category {
        "weapon" => ("weapons", "weapon_id"),
        "mod" => ("mods", "mod_id"),
        "warframe" => ("warframes", "frame_id"),
        "ability" => ("abilities", "ability_id"),
        "enemy" => ("enemies", "enemy_id"),
        "companion" => ("companions", "companion_id"),
        "companion_item" => ("companion_items", "companion_item_id"),
        "arcane" => ("arcanes", "arcane_id"),
        "incarnon" => ("incarnon_profiles", "profile_id"),
        "incarnon_perk" => ("incarnon_perks", "perk_id"),
        "riven_stat" => ("riven_stats", "riven_stat_id"),
        _ => return None,
    })
}

fn records_for_v2(conn: &Connection, category: &str) -> Result<Vec<Value>, String> {
    let (table, _) = v2_table(category)
        .ok_or_else(|| format!("game data category {category:?} is not available in schema v2"))?;
    let mut statement = conn
        .prepare(&format!("SELECT payload_json FROM {table} ORDER BY name"))
        .map_err(|e| format!("prepare {category} data query: {e}"))?;
    let rows = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| format!("query {category} data: {e}"))?;
    rows.map(|row| {
        let value = row.map_err(|e| e.to_string())?;
        serde_json::from_str(&value).map_err(|e| format!("decode {category} record: {e}"))
    })
    .collect()
}

fn payload_for_v2(conn: &Connection, category: &str, id: &str) -> Result<Value, String> {
    let (table, id_column) = v2_table(category)
        .ok_or_else(|| format!("game data category {category:?} is not available in schema v2"))?;
    let sql = format!("SELECT payload_json FROM {table} WHERE {id_column}=?1");
    let encoded: String = conn
        .query_row(&sql, [id], |row| row.get(0))
        .map_err(|e| format!("load {category} search payload {id:?}: {e}"))?;
    serde_json::from_str(&encoded).map_err(|e| format!("decode {category} payload: {e}"))
}

/// Initialize only user-owned tables in their own database. Existing v1
/// combined databases are attached and copied once by primary key.
pub fn initialize_user_database(path: &Path, legacy_paths: &[PathBuf]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create user database directory: {e}"))?;
    }
    let conn = Connection::open(path).map_err(|e| format!("open user database: {e}"))?;
    conn.busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| e.to_string())?;
    let version = conn
        .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
        .map_err(|e| e.to_string())?;
    if version > 1 {
        return Err(format!(
            "user database schema version {version} is newer than supported version 1"
        ));
    }
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE IF NOT EXISTS saved_builds(
           build_id TEXT PRIMARY KEY, name TEXT NOT NULL, loadout_json TEXT NOT NULL,
           created_at TEXT NOT NULL, updated_at TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS reference_scenarios(
           scenario_id TEXT PRIMARY KEY, name TEXT NOT NULL, game_version TEXT,
           conditions_json TEXT NOT NULL, expected_json TEXT, evidence TEXT NOT NULL DEFAULT '',
           verification_status TEXT NOT NULL DEFAULT 'unverified', updated_at TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS damage_observations(
           observation_id TEXT PRIMARY KEY, scenario_id TEXT, observed_json TEXT NOT NULL,
           evidence TEXT NOT NULL DEFAULT '', observed_at TEXT NOT NULL,
           FOREIGN KEY(scenario_id) REFERENCES reference_scenarios(scenario_id)
         );",
    )
    .map_err(|e| format!("initialize user database schema: {e}"))?;
    if version < 1 {
        conn.pragma_update(None, "user_version", 1)
            .map_err(|e| e.to_string())?;
    }

    for (index, legacy) in legacy_paths.iter().enumerate() {
        if !legacy.exists() || legacy == path {
            continue;
        }
        let alias = format!("legacy_{index}");
        conn.execute(
            &format!("ATTACH DATABASE ?1 AS {alias}"),
            [legacy.to_string_lossy().as_ref()],
        )
        .map_err(|e| format!("attach legacy user database {}: {e}", legacy.display()))?;
        for table in ["saved_builds", "reference_scenarios", "damage_observations"] {
            let exists: bool = conn
                .query_row(
                    &format!("SELECT EXISTS(SELECT 1 FROM {alias}.sqlite_master WHERE type='table' AND name=?1)"),
                    [table],
                    |row| row.get(0),
                )
                .map_err(|e| format!("inspect legacy table {table}: {e}"))?;
            if exists {
                conn.execute_batch(&format!(
                    "INSERT OR IGNORE INTO main.{table} SELECT * FROM {alias}.{table};"
                ))
                .map_err(|e| format!("migrate legacy {table}: {e}"))?;
            }
        }
        conn.execute_batch(&format!("DETACH DATABASE {alias}"))
            .map_err(|e| format!("detach legacy user database: {e}"))?;
    }
    Ok(())
}

fn read_json(path: &Path) -> Result<Value, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("parse {}: {e}", path.display()))
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn read_source_manifest(root: &Path, rel: &str) -> Result<(Value, String), String> {
    let path = root.join(rel);
    let bytes =
        fs::read(&path).map_err(|e| format!("read source manifest {}: {e}", path.display()))?;
    let value = serde_json::from_slice(&bytes)
        .map_err(|e| format!("parse source manifest {}: {e}", path.display()))?;
    Ok((value, hash(&bytes)))
}

fn source_identity(manifests: &[(String, Value, String)]) -> String {
    let material = manifests
        .iter()
        .map(|(id, _, sha)| format!("{id}:{sha}"))
        .collect::<Vec<_>>()
        .join("\n");
    hash(material.as_bytes())
}

fn strings(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(s) => out.push(s.clone()),
        Value::Array(values) => values.iter().for_each(|v| strings(v, out)),
        Value::Object(map) => map.values().for_each(|v| strings(v, out)),
        _ => {}
    }
}

fn insert_entity(
    conn: &Connection,
    id: &str,
    category: &str,
    name: &str,
    summary: &str,
    source_id: &str,
    payload: &Value,
) -> Result<(), String> {
    let lookup = name.to_lowercase();
    let encoded = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO entities(entity_id, category, name, lookup_name, summary, source_id, payload_json) VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![id, category, name, lookup, summary, source_id, encoded],
    ).map_err(|e| format!("index {category} {name}: {e}"))?;
    let mut all_text = Vec::new();
    strings(payload, &mut all_text);
    let extra = all_text.join(" ");
    conn.execute(
        "INSERT INTO entity_search(entity_id, category, name, summary) VALUES(?1,?2,?3,?4)",
        params![id, category, name, format!("{summary} {extra}")],
    )
    .map_err(|e| format!("add {category} {name} to full-text index: {e}"))?;
    Ok(())
}

fn add_array(
    conn: &Connection,
    category: &str,
    source_id: &str,
    records: &[Value],
) -> Result<u64, String> {
    let mut inserted = 0;
    for (i, record) in records.iter().enumerate() {
        let name = record
            .get("name")
            .and_then(Value::as_str)
            .or_else(|| record.get("abilityName").and_then(Value::as_str))
            .unwrap_or("Unnamed record");
        let unique = record
            .get("uniqueName")
            .and_then(Value::as_str)
            .or_else(|| record.get("abilityUniqueName").and_then(Value::as_str))
            .unwrap_or("");
        let id = if unique.is_empty() {
            format!("{category}:{}:{i}", name.to_lowercase())
        } else {
            format!("{category}:{unique}")
        };
        let mut fields = Vec::new();
        strings(record, &mut fields);
        let summary = fields.into_iter().take(6).collect::<Vec<_>>().join(" · ");
        insert_entity(conn, &id, category, name, &summary, source_id, record)?;
        inserted += 1;
    }
    Ok(inserted)
}

fn add_incarnons(conn: &Connection, root: &Path, source_id: &str) -> Result<u64, String> {
    let data = read_json(&root.join("data/weapon-wiki/incarnon-profiles.json"))?;
    let profiles = data["profiles"]
        .as_array()
        .ok_or("Incarnon profiles missing profiles array")?;
    let mut count = 0;
    for profile in profiles {
        let weapon = profile["weaponName"].as_str().unwrap_or("Unknown weapon");
        let id = format!("incarnon:{}", weapon.to_lowercase());
        let summary = format!(
            "{} · {} · {} evolution tiers",
            profile["slot"].as_str().unwrap_or("Weapon"),
            profile["family"].as_str().unwrap_or(weapon),
            profile["evolutionOptions"]
                .as_object()
                .map(|o| o.len())
                .unwrap_or(0)
        );
        insert_entity(conn, &id, "incarnon", weapon, &summary, source_id, profile)?;
        count += 1;
        if let Some(tiers) = profile["evolutionOptions"].as_object() {
            for (tier, options) in tiers {
                for option in options.as_array().into_iter().flatten() {
                    let perk = option["name"].as_str().unwrap_or("Unnamed evolution");
                    let option_id = format!(
                        "incarnon-perk:{}:{tier}:{}",
                        weapon.to_lowercase(),
                        perk.to_lowercase()
                    );
                    let summary = option["description"].as_str().unwrap_or("");
                    insert_entity(
                        conn,
                        &option_id,
                        "incarnon_perk",
                        &format!("{weapon} · {perk}"),
                        summary,
                        source_id,
                        option,
                    )?;
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}

fn add_abilities(conn: &Connection, root: &Path, source_id: &str) -> Result<u64, String> {
    let exports = read_json(&root.join("data/public-export/ExportWarframes_en.json"))?;
    let mut count = 0;
    for frame in exports["ExportWarframes"].as_array().into_iter().flatten() {
        let frame_name = frame["name"].as_str().unwrap_or("Unknown Warframe");
        for (i, ability) in frame["abilities"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let ability_name = ability["abilityName"].as_str().unwrap_or("Unknown ability");
            let id = format!(
                "ability:{}:{}",
                frame_name.to_lowercase(),
                ability["abilityUniqueName"]
                    .as_str()
                    .unwrap_or(&i.to_string())
            );
            insert_entity(
                conn,
                &id,
                "ability",
                ability_name,
                &format!(
                    "{frame_name} · {}",
                    ability["description"].as_str().unwrap_or("")
                ),
                source_id,
                ability,
            )?;
            count += 1;
        }
    }
    let shared = exports["ExportAbilities"]
        .as_array()
        .into_iter()
        .flatten()
        .cloned()
        .collect::<Vec<_>>();
    count += add_array(conn, "ability_shared", source_id, &shared)?;
    Ok(count)
}

fn collect_manifests(root: &Path) -> Result<Vec<(String, Value, String)>, String> {
    [
        (
            "public_export".to_string(),
            "data/public-export/manifest.json",
        ),
        ("enemy_wiki".to_string(), "data/enemy-wiki/manifest.json"),
        ("normalized".to_string(), "data/normalized/manifest.json"),
        (
            "incarnon_wiki".to_string(),
            "data/weapon-wiki/manifest.json",
        ),
    ]
    .into_iter()
    .map(|(id, rel)| {
        let (manifest, sha) = read_source_manifest(root, rel)?;
        Ok((id, manifest, sha))
    })
    .collect()
}

/// Create or refresh the local searchable catalog from the currently pinned source snapshots.
/// The immutable source snapshots remain the provenance record; SQLite is the indexed/queryable copy.
pub fn sync_index(root: &Path, db_path: &Path) -> Result<IndexStatus, String> {
    let manifests = collect_manifests(root)?;
    let fingerprint = source_identity(&manifests);
    let conn = open(db_path)?;
    let current: Option<String> = conn
        .query_row(
            "SELECT value FROM app_meta WHERE key='source_fingerprint'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let current_indexer: Option<String> = conn
        .query_row(
            "SELECT value FROM app_meta WHERE key='indexer_version'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if current.as_deref() != Some(&fingerprint)
        || current_indexer.as_deref() != Some(INDEXER_VERSION)
    {
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        tx.execute_batch("DELETE FROM entity_search; DELETE FROM entities; DELETE FROM sources;")
            .map_err(|e| e.to_string())?;
        for (source_id, manifest, sha) in &manifests {
            let retrieved = manifest
                .get("retrievedAt")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| {
                    manifest
                        .get("retrievedAtUnix")
                        .and_then(Value::as_i64)
                        .map(|v| v.to_string())
                })
                .unwrap_or_default();
            tx.execute("INSERT INTO sources(source_id,retrieved_at,manifest_sha256,manifest_json) VALUES(?1,?2,?3,?4)", params![source_id, retrieved, sha, serde_json::to_string(manifest).map_err(|e| e.to_string())?]).map_err(|e| e.to_string())?;
        }
        let catalog = read_json(&root.join("data/normalized/catalog.json"))?;
        for (key, category) in [
            ("weapons", "weapon"),
            ("mods", "mod"),
            ("warframes", "warframe"),
            ("companions", "companion"),
        ] {
            let records = catalog[key]
                .as_array()
                .ok_or_else(|| format!("normalized catalog missing {key}"))?;
            add_array(&tx, category, "normalized", records)?;
            if key == "warframes" {
                for frame in records {
                    let frame_name = frame["name"].as_str().unwrap_or("Unknown Warframe");
                    for (i, ability) in frame["abilities"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .enumerate()
                    {
                        let name = ability["abilityName"].as_str().unwrap_or("Unknown ability");
                        let id = format!("ability:{}:{}", frame_name.to_lowercase(), i);
                        insert_entity(
                            &tx,
                            &id,
                            "ability",
                            name,
                            &format!(
                                "{frame_name} · {}",
                                ability["description"].as_str().unwrap_or("")
                            ),
                            "public_export",
                            ability,
                        )?;
                    }
                }
            }
        }
        let enemies = read_json(&root.join("data/normalized/enemies.json"))?;
        add_array(
            &tx,
            "enemy",
            "enemy_wiki",
            enemies["enemies"]
                .as_array()
                .ok_or("enemy catalog missing enemies")?,
        )?;
        add_incarnons(&tx, root, "incarnon_wiki")?;
        let riven = read_json(&root.join("data/weapon-wiki/riven-stats.json"))?;
        add_array(
            &tx,
            "riven_stat",
            "incarnon_wiki",
            riven["stats"]
                .as_array()
                .ok_or("Riven stats missing stats array")?,
        )?;
        add_abilities(&tx, root, "public_export")?;

        let upgrades = read_json(&root.join("data/public-export/ExportUpgrades_en.json"))?;
        add_array(
            &tx,
            "focus_upgrade",
            "public_export",
            upgrades["ExportFocusUpgrades"]
                .as_array()
                .ok_or("focus upgrades missing")?,
        )?;
        add_array(
            &tx,
            "mod_set",
            "public_export",
            upgrades["ExportModSet"]
                .as_array()
                .ok_or("mod sets missing")?,
        )?;
        add_array(
            &tx,
            "avionics",
            "public_export",
            upgrades["ExportAvionics"]
                .as_array()
                .ok_or("avionics missing")?,
        )?;
        let weapon_export = read_json(&root.join("data/public-export/ExportWeapons_en.json"))?;
        add_array(
            &tx,
            "railjack_weapon",
            "public_export",
            weapon_export["ExportRailjackWeapons"]
                .as_array()
                .ok_or("Railjack weapons missing")?,
        )?;
        let frame_export = read_json(&root.join("data/public-export/ExportWarframes_en.json"))?;
        add_array(
            &tx,
            "warframe_export",
            "public_export",
            frame_export["ExportWarframes"]
                .as_array()
                .ok_or("Warframe export missing")?,
        )?;
        let sentinel = read_json(&root.join("data/public-export/ExportSentinels_en.json"))?;
        add_array(
            &tx,
            "companion_item",
            "public_export",
            sentinel["ExportSentinels"]
                .as_array()
                .ok_or("companion export missing")?,
        )?;
        let arcs = read_json(&root.join("data/public-export/ExportRelicArcane_en.json"))?;
        let arc_records = arcs["ExportRelicArcane"]
            .as_array()
            .ok_or("arcane/relic export missing")?;
        // The export includes Warframe Arcanes prefixed with "Arcane", but
        // weapon Arcanes use Primary/Secondary/Melee names. Level stats mark
        // Arcane records; relic records instead contain relicRewards.
        let arcana = arc_records
            .iter()
            .filter(|v| v.get("levelStats").is_some())
            .cloned()
            .collect::<Vec<_>>();
        let relics = arc_records
            .iter()
            .filter(|v| v.get("levelStats").is_none())
            .cloned()
            .collect::<Vec<_>>();
        add_array(&tx, "arcane", "public_export", &arcana)?;
        add_array(&tx, "relic", "public_export", &relics)?;
        let regions = read_json(&root.join("data/public-export/ExportRegions_en.json"))?;
        add_array(
            &tx,
            "region",
            "public_export",
            regions["ExportRegions"]
                .as_array()
                .ok_or("regions missing")?,
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO app_meta(key,value) VALUES('source_fingerprint',?1)",
            [&fingerprint],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT OR REPLACE INTO app_meta(key,value) VALUES('indexer_version',?1)",
            [INDEXER_VERSION],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT OR REPLACE INTO app_meta(key,value) VALUES('indexed_at',?1)",
            [format!("{}", unix_time())],
        )
        .map_err(|e| e.to_string())?;
        tx.commit()
            .map_err(|e| format!("commit SQLite index: {e}"))?;
    }
    index_status_from_connection(&conn, db_path, fingerprint)
}

fn unix_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

fn index_status_from_connection(
    conn: &Connection,
    db_path: &Path,
    fingerprint: String,
) -> Result<IndexStatus, String> {
    let entity_count: u64 = conn
        .query_row("SELECT count(*) FROM entities", [], |r| r.get::<_, i64>(0))
        .map_err(|e| e.to_string())?
        .max(0) as u64;
    let source_count: u64 = conn
        .query_row("SELECT count(*) FROM sources", [], |r| r.get::<_, i64>(0))
        .map_err(|e| e.to_string())?
        .max(0) as u64;
    let schema_version = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(|e| e.to_string())?;
    Ok(IndexStatus {
        database_path: db_path.to_string_lossy().to_string(),
        entity_count,
        source_count,
        schema_version,
        fingerprint,
    })
}

pub fn status(db_path: &Path) -> Result<IndexStatus, String> {
    let (conn, version) = open_game_data(db_path)?;
    if version >= 2 {
        let entity_count: u64 = conn
            .query_row("SELECT count(*) FROM search_documents", [], |r| {
                r.get::<_, i64>(0)
            })
            .map_err(|e| e.to_string())?
            .max(0) as u64;
        let source_count: u64 = conn
            .query_row("SELECT count(*) FROM source_manifests", [], |r| {
                r.get::<_, i64>(0)
            })
            .map_err(|e| e.to_string())?
            .max(0) as u64;
        let fingerprint = conn
            .query_row(
                "SELECT value FROM game_meta WHERE key='source_fingerprint'",
                [],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        return Ok(IndexStatus {
            database_path: db_path.to_string_lossy().to_string(),
            entity_count,
            source_count,
            schema_version: version,
            fingerprint,
        });
    }
    let fingerprint: String = conn
        .query_row(
            "SELECT value FROM app_meta WHERE key='source_fingerprint'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    index_status_from_connection(&conn, db_path, fingerprint)
}

fn records_for(conn: &Connection, category: &str) -> Result<Vec<Value>, String> {
    let mut statement = conn
        .prepare(
            "SELECT payload_json FROM entities WHERE category=?1 ORDER BY lookup_name, entity_id",
        )
        .map_err(|e| e.to_string())?;
    let rows = statement
        .query_map([category], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    rows.map(|row| {
        let value = row.map_err(|e| e.to_string())?;
        serde_json::from_str(&value).map_err(|e| format!("decode indexed {category} record: {e}"))
    })
    .collect()
}

/// Read the normalized calculation catalogs from SQLite, preserving the JSON value shape used by the engine.
pub fn catalog(db_path: &Path) -> Result<Value, String> {
    let (conn, version) = open_game_data(db_path)?;
    let records = |category| {
        if version >= 2 {
            records_for_v2(&conn, category)
        } else {
            records_for(&conn, category)
        }
    };
    let mut warframes = records("warframe")?;
    if version >= 3 {
        attach_ability_scalings(&conn, &mut warframes)?;
    }
    Ok(json!({
        "weapons": records("weapon")?,
        "mods": records("mod")?,
        "warframes": warframes,
        "companions": records("companion")?,
        "notes": [],
        "dataSource": "SQLite local index"
    }))
}

/// Read the versioned Focus catalog when a schema v4+ data artifact is active.
/// Older pinned artifacts remain valid and report Focus data as unavailable.
pub fn focus_catalog(db_path: &Path) -> Result<Value, String> {
    let (conn, version) = open_game_data(db_path)?;
    if version < 4 {
        return Ok(json!({"available": false, "schemaVersion": version, "schools": []}));
    }

    let mut schools_statement = conn
        .prepare(
            "SELECT school_id,name,display_order,payload_json \
             FROM focus_schools ORDER BY display_order",
        )
        .map_err(|e| format!("prepare Focus school query: {e}"))?;
    let school_rows = schools_statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| format!("query Focus schools: {e}"))?;
    let mut schools = Vec::new();
    for row in school_rows {
        let (school_id, name, display_order, payload) =
            row.map_err(|e| format!("read Focus school: {e}"))?;
        let payload: Value = serde_json::from_str(&payload)
            .map_err(|e| format!("decode {name} Focus school payload: {e}"))?;

        let mut nodes_statement = conn
            .prepare(
                "SELECT node_id,name,unique_name,branch,tree_status,rank_count,payload_json,mechanics_json \
                 FROM focus_nodes WHERE school_id=?1 AND tree_status='current' \
                 ORDER BY branch,name,node_id",
            )
            .map_err(|e| format!("prepare {name} Focus node query: {e}"))?;
        let node_rows = nodes_statement
            .query_map([&school_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                ))
            })
            .map_err(|e| format!("query {name} Focus nodes: {e}"))?;
        let mut nodes = Vec::new();
        for node in node_rows {
            let (node_id, node_name, unique_name, branch, tree_status, rank_count, raw, mechanics) =
                node.map_err(|e| format!("read {name} Focus node: {e}"))?;
            nodes.push(json!({
                "nodeId": node_id,
                "name": node_name,
                "uniqueName": unique_name,
                "branch": branch,
                "treeStatus": tree_status,
                "rankCount": rank_count,
                "publicExport": serde_json::from_str::<Value>(&raw)
                    .map_err(|e| format!("decode {node_name} Public Export payload: {e}"))?,
                "mechanics": serde_json::from_str::<Value>(&mechanics)
                    .map_err(|e| format!("decode {node_name} Focus mechanics: {e}"))?,
            }));
        }

        let artifact: Option<(String, String, String)> = conn
            .query_row(
                "SELECT artifact_id,name,payload_json FROM focus_artifacts WHERE school_id=?1",
                [&school_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|e| format!("query {name} Tauron artifact: {e}"))?;
        let artifact = artifact
            .map(
                |(artifact_id, artifact_name, raw)| -> Result<Value, String> {
                    Ok(json!({
                        "artifactId": artifact_id,
                        "name": artifact_name,
                        "payload": serde_json::from_str::<Value>(&raw)
                            .map_err(|e| format!("decode {name} artifact payload: {e}"))?,
                    }))
                },
            )
            .transpose()?;
        schools.push(json!({
            "schoolId": school_id,
            "name": name,
            "displayOrder": display_order,
            "payload": payload,
            "artifact": artifact,
            "nodes": nodes,
        }));
    }

    Ok(json!({"available": true, "schemaVersion": version, "schools": schools}))
}

/// Read rank-30 Warframe stats from schema v5 and later game-data artifacts.
pub fn warframe_stats_catalog(db_path: &Path) -> Result<Value, String> {
    let (conn, version) = open_game_data(db_path)?;
    if version < 5 {
        return Err(format!(
            "Warframe stats are not in game-data schema {version}; use the legacy Public Export fallback"
        ));
    }
    let mut statement = conn
        .prepare(
            "SELECT w.name,s.payload_json FROM warframe_stats s \
             JOIN warframes w ON w.frame_id=s.frame_id ORDER BY w.lookup_name,w.name",
        )
        .map_err(|e| format!("prepare Warframe stat catalog query: {e}"))?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|e| format!("query Warframe stat catalog: {e}"))?;
    let mut stats = serde_json::Map::new();
    for row in rows {
        let (name, payload) = row.map_err(|e| format!("read Warframe stat row: {e}"))?;
        let decoded: Value = serde_json::from_str(&payload)
            .map_err(|e| format!("decode Warframe stats for {name}: {e}"))?;
        stats.insert(name, decoded);
    }
    Ok(Value::Object(stats))
}

fn attach_ability_scalings(conn: &Connection, warframes: &mut [Value]) -> Result<(), String> {
    let mut statement = conn.prepare(
        "SELECT a.ability_unique_name,s.wiki_name,s.wiki_revision_id,s.inputs_json,s.outputs_json \
         FROM ability_scalings s JOIN abilities a USING(ability_id)"
    ).map_err(|e| format!("prepare ability scaling query: {e}"))?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(|e| format!("query ability scaling data: {e}"))?;
    let mut by_unique_name = HashMap::new();
    for row in rows {
        let (unique_name, wiki_name, revision_id, inputs, outputs) =
            row.map_err(|e| e.to_string())?;
        let inputs: Value =
            serde_json::from_str(&inputs).map_err(|e| format!("decode {wiki_name} inputs: {e}"))?;
        let outputs: Value = serde_json::from_str(&outputs)
            .map_err(|e| format!("decode {wiki_name} outputs: {e}"))?;
        by_unique_name.insert(
            unique_name,
            json!({
                "wikiName": wiki_name,
                "wikiRevisionId": revision_id,
                "inputs": inputs,
                "outputs": outputs,
            }),
        );
    }
    for frame in warframes {
        let Some(abilities) = frame.get_mut("abilities").and_then(Value::as_array_mut) else {
            continue;
        };
        for ability in abilities {
            let Some(unique_name) = ability.get("abilityUniqueName").and_then(Value::as_str) else {
                continue;
            };
            if let Some(scaling) = by_unique_name.get(unique_name) {
                ability["wikiScaling"] = scaling.clone();
            }
        }
    }
    Ok(())
}

/// Return rank-specific data for every Arcane compatible with this weapon slot.
/// Compatibility and calculation coverage are separate: unsupported effects
/// remain visible to the loadout UI and are explicitly marked there.
pub fn weapon_arcane_options(db_path: &Path, slot: &str) -> Result<Vec<Value>, String> {
    if !matches!(slot, "primary" | "secondary" | "melee") {
        return Err(format!("unknown weapon slot {slot:?}"));
    }
    let (conn, version) = open_game_data(db_path)?;
    (if version >= 2 {
        records_for_v2(&conn, "arcane")?
    } else {
        records_for(&conn, "arcane")?
    })
    .into_iter()
    .filter_map(|record| {
        let name = record["name"].as_str()?;
        let compatibility = weapon_arcane_compatibility(name)?;
        (compatibility.0 == slot).then_some((record, compatibility.1))
    })
    .map(|(mut record, compatibility)| {
        let ranks = record["levelStats"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|rank| {
                rank["stats"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        record["weaponSlot"] = json!(slot);
        record["weaponCompatibility"] = json!(compatibility);
        record["rankStats"] = json!(ranks);
        Ok(record)
    })
    .collect()
}

/// Slot compatibility is maintained separately from display names because
/// several weapon Arcanes are named by their collection (Cascadia) or weapon
/// subtype (Longbow, Shotgun), rather than by Primary/Secondary/Melee.
fn weapon_arcane_compatibility(name: &str) -> Option<(&'static str, &'static str)> {
    if name.starts_with("Primary ") {
        Some(("primary", "all"))
    } else if name.starts_with("Secondary ")
        || name.starts_with("Cascadia ")
        || name == "Conjunction Voltage"
    {
        Some(("secondary", "all"))
    } else if name.starts_with("Melee ") {
        Some(("melee", "all"))
    } else if name == "Longbow Sharpshot" {
        Some(("primary", "bow"))
    } else if name == "Shotgun Vendetta" {
        Some(("primary", "shotgun"))
    } else {
        None
    }
}

pub fn enemy_catalog(db_path: &Path) -> Result<Value, String> {
    let (conn, version) = open_game_data(db_path)?;
    let enemies = if version >= 2 {
        records_for_v2(&conn, "enemy")?
    } else {
        records_for(&conn, "enemy")?
    };
    Ok(json!({"enemies": enemies, "notes": []}))
}

/// List all stored payloads in a category, in deterministic display order.
pub fn records(db_path: &Path, category: &str) -> Result<Vec<Value>, String> {
    let (conn, version) = open_game_data(db_path)?;
    if version >= 2 {
        records_for_v2(&conn, category)
    } else {
        records_for(&conn, category)
    }
}

pub fn riven_stats(db_path: &Path) -> Result<Vec<Value>, String> {
    records(db_path, "riven_stat")
}

pub fn incarnon_catalog(db_path: &Path) -> Result<Value, String> {
    let (conn, version) = open_game_data(db_path)?;
    let profiles = if version >= 2 {
        records_for_v2(&conn, "incarnon")?
    } else {
        records_for(&conn, "incarnon")?
    };
    let manifest = source_manifest(db_path, "incarnon_wiki")?;
    let urls = manifest["sources"].as_array().cloned().unwrap_or_default();
    Ok(json!({
        "source": "Pinned WARFRAME Wiki weapon modules and evolution pages",
        "sourceUrls": urls,
        "profiles": profiles
    }))
}

pub fn source_manifest(db_path: &Path, source_id: &str) -> Result<Value, String> {
    let (conn, version) = open_game_data(db_path)?;
    let table = if version >= 2 {
        "source_manifests"
    } else {
        "sources"
    };
    let payload: String = conn
        .query_row(
            &format!("SELECT manifest_json FROM {table} WHERE source_id=?1"),
            [source_id],
            |row| row.get(0),
        )
        .map_err(|e| {
            format!("source manifest {source_id:?} is missing from the SQLite index: {e}")
        })?;
    serde_json::from_str(&payload).map_err(|e| format!("decode source manifest {source_id}: {e}"))
}

fn fts_query(query: &str) -> String {
    query
        .split_whitespace()
        .map(|token| {
            let cleaned = token
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '\'')
                .collect::<String>();
            format!("\"{}\"*", cleaned.replace('"', ""))
        })
        .filter(|token| token != "\"\"*")
        .collect::<Vec<_>>()
        .join(" AND ")
}

pub fn search(
    db_path: &Path,
    query: &str,
    category: Option<&str>,
    limit: usize,
) -> Result<Vec<SearchHit>, String> {
    let q = fts_query(query);
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let (conn, version) = open_game_data(db_path)?;
    if version >= 2 {
        let mut stmt = conn.prepare(
            "SELECT d.entity_type,d.entity_id,d.display_name,d.summary,d.source_id,bm25(search_fts) \
             FROM search_fts JOIN search_documents d ON d.document_id=search_fts.rowid \
             WHERE search_fts MATCH ?1 AND (?2 IS NULL OR d.entity_type=?2) \
             ORDER BY bm25(search_fts),d.display_name LIMIT ?3"
        ).map_err(|e| format!("prepare v2 search: {e}"))?;
        let mut rows = stmt
            .query(params![q, category, limit.clamp(1, 100) as i64])
            .map_err(|e| format!("run v2 search: {e}"))?;
        let mut hits = Vec::new();
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let category: String = row.get(0).map_err(|e| e.to_string())?;
            let id: String = row.get(1).map_err(|e| e.to_string())?;
            hits.push(SearchHit {
                payload: payload_for_v2(&conn, &category, &id)?,
                id,
                category,
                name: row.get(2).map_err(|e| e.to_string())?,
                summary: row.get(3).map_err(|e| e.to_string())?,
                source: row.get(4).map_err(|e| e.to_string())?,
                score: row.get(5).map_err(|e| e.to_string())?,
            });
        }
        return Ok(hits);
    }
    let mut stmt = conn.prepare(
        "SELECT e.entity_id,e.category,e.name,e.summary,e.source_id,e.payload_json,bm25(entity_search,0.0,0.0,8.0,1.0) \
         FROM entity_search JOIN entities e USING(entity_id) \
         WHERE entity_search MATCH ?1 AND (?2 IS NULL OR e.category=?2) \
         ORDER BY bm25(entity_search,0.0,0.0,8.0,1.0), e.name LIMIT ?3"
    ).map_err(|e| format!("prepare search: {e}"))?;
    let rows = stmt
        .query_map(params![q, category, limit.clamp(1, 100) as i64], |row| {
            let payload: String = row.get(5)?;
            Ok(SearchHit {
                id: row.get(0)?,
                category: row.get(1)?,
                name: row.get(2)?,
                summary: row.get(3)?,
                source: row.get(4)?,
                payload: serde_json::from_str(&payload).unwrap_or(Value::Null),
                score: row.get(6)?,
            })
        })
        .map_err(|e| format!("run search: {e}"))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("read search results: {e}"))
}

pub fn default_db_path(root: &Path) -> PathBuf {
    root.join("data/local-index.sqlite3")
}

pub fn catalog_snapshot(root: &Path) -> Value {
    json!({"root":root.display().to_string(),"dbPath":default_db_path(root).display().to_string()})
}
