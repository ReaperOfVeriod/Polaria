use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

fn combine_primary_elements(first: &str, second: &str) -> Option<&'static str> {
    match (first, second) {
        ("Cold", "Toxin") | ("Toxin", "Cold") => Some("Viral"),
        ("Heat", "Cold") | ("Cold", "Heat") => Some("Blast"),
        ("Heat", "Electricity") | ("Electricity", "Heat") => Some("Radiation"),
        ("Heat", "Toxin") | ("Toxin", "Heat") => Some("Gas"),
        ("Cold", "Electricity") | ("Electricity", "Cold") => Some("Magnetic"),
        ("Electricity", "Toxin") | ("Toxin", "Electricity") => Some("Corrosive"),
        _ => None,
    }
}

const INDEX_URL: &str = "https://origin.warframe.com/PublicExport/index_en.txt.lzma";
const SELECTED: &[&str] = &[
    "ExportManifest.json",
    "ExportWeapons_en.json",
    "ExportUpgrades_en.json",
    "ExportWarframes_en.json",
    "ExportSentinels_en.json",
    "ExportRelicArcane_en.json",
    "ExportRegions_en.json",
];
const ENEMY_WIKI_MODULES: &[&str] = &[
    "grineer",
    "corpus",
    "infestation",
    "orokin",
    "sentient",
    "stalker",
    "narmer",
    "themurmur",
    "scaldra",
    "techrot",
    "unaffiliated",
];
const DAMAGE_TYPES: &[&str] = &[
    "Impact",
    "Puncture",
    "Slash",
    "Heat",
    "Cold",
    "Electricity",
    "Toxin",
    "Blast",
    "Radiation",
    "Gas",
    "Magnetic",
    "Viral",
    "Corrosive",
    "Void",
    "Tau",
    "Cinematic",
    "ShieldDrain",
    "HealthDrain",
    "EnergyDrain",
    "True",
];

fn sha256(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn read_http(url: &str) -> Result<Vec<u8>, String> {
    let mut response = ureq::get(url)
        .header("User-Agent", "polaria/0.1")
        .call()
        .map_err(|error| format!("GET {url}: {error}"))?;
    response
        .body_mut()
        .with_config()
        .limit(100 * 1024 * 1024)
        .read_to_vec()
        .map_err(|error| format!("read {url}: {error}"))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let temp = path.with_extension("tmp");
    fs::write(&temp, bytes).map_err(|e| format!("write {}: {e}", temp.display()))?;
    fs::rename(&temp, path).map_err(|e| format!("rename {}: {e}", path.display()))
}

fn staging_directory(output: &Path) -> Result<PathBuf, String> {
    let parent = output
        .parent()
        .ok_or_else(|| format!("{} has no parent directory", output.display()))?;
    fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let name = output.file_name().unwrap_or_default().to_string_lossy();
    let staging = parent.join(format!(".{name}-stage-{}-{stamp}", std::process::id()));
    fs::create_dir(&staging)
        .map_err(|e| format!("create staging directory {}: {e}", staging.display()))?;
    Ok(staging)
}

/// Publish a complete prepared data directory, restoring the prior snapshot if
/// the final rename fails. Download and parse failures happen before this point.
fn publish_staged_directory(staging: &Path, output: &Path) -> Result<(), String> {
    let parent = output
        .parent()
        .ok_or_else(|| format!("{} has no parent directory", output.display()))?;
    let staging_name = staging.file_name().unwrap_or_default().to_string_lossy();
    let backup = parent.join(format!("{staging_name}-previous"));
    let had_previous = output.exists();
    if had_previous {
        fs::rename(output, &backup)
            .map_err(|e| format!("stage previous {}: {e}", output.display()))?;
    }
    if let Err(publish_error) = fs::rename(staging, output) {
        if had_previous {
            if let Err(restore_error) = fs::rename(&backup, output) {
                return Err(format!(
                    "publish {} failed: {publish_error}; restoring previous snapshot also failed: {restore_error}",
                    output.display()
                ));
            }
        }
        return Err(format!("publish {}: {publish_error}", output.display()));
    }
    if had_previous {
        let _ = fs::remove_dir_all(backup);
    }
    Ok(())
}

pub fn update_public_export(root: &Path) -> Result<Value, String> {
    let out = root.join("data/public-export");
    let staging = staging_directory(&out)?;

    let compressed = read_http(INDEX_URL)?;
    let mut index_bytes = Vec::new();
    lzma_rs::lzma_decompress(&mut Cursor::new(&compressed), &mut index_bytes)
        .map_err(|e| format!("decompress Public Export index: {e}"))?;
    let index = String::from_utf8(index_bytes)
        .map_err(|e| format!("Public Export index is not UTF-8: {e}"))?;
    write_atomic(&staging.join("index_en.txt.lzma"), &compressed)?;
    write_atomic(&staging.join("index_en.txt"), index.as_bytes())?;

    let mut assets = serde_json::Map::new();
    for line in index.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let logical_name = line.split('!').next().unwrap_or_default();
        if !SELECTED.contains(&logical_name) {
            continue;
        }
        let url = format!("https://content.warframe.com/PublicExport/Manifest/{line}");
        let bytes = read_http(&url)?;
        serde_json::from_slice::<Value>(&bytes)
            .map_err(|e| format!("{logical_name} from {url} is not valid JSON: {e}"))?;
        write_atomic(&staging.join(logical_name), &bytes)?;
        assets.insert(
            logical_name.to_string(),
            json!({
                "url": url,
                "bytes": bytes.len(),
                "sha256": sha256(&bytes),
            }),
        );
    }
    for required in SELECTED {
        if !assets.contains_key(*required) {
            return Err(format!("Public Export index did not contain {required}"));
        }
    }
    let manifest = json!({
        "source": "Digital Extremes WARFRAME Public Export",
        "indexUrl": INDEX_URL,
        "retrievedAtUnix": unix_time_seconds(),
        "index": {"bytes": compressed.len(), "sha256": sha256(&compressed)},
        "files": assets,
        "notes": [
            "The index contains versioned hashed asset names; refresh it to discover current manifest URLs.",
            "Official export data is not a damage simulator and may omit runtime mechanics or enemy data.",
            "Check upstream terms before redistributing game-derived data."
        ]
    });
    let bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    write_atomic(&staging.join("manifest.json"), &bytes)?;
    publish_staged_directory(&staging, &out)?;
    Ok(manifest)
}

fn unix_time_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

fn string_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}
fn float_field(value: &Value, key: &str, fallback: f64) -> f64 {
    value.get(key).and_then(Value::as_f64).unwrap_or(fallback)
}

fn read_json_path(path: &Path) -> Result<Value, String> {
    serde_json::from_slice(&fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?)
        .map_err(|e| format!("parse {}: {e}", path.display()))
}

fn read_catalog(root: &Path) -> Result<Value, String> {
    read_json_path(&root.join("data/normalized/catalog.json"))
}

fn read_enemy_catalog(root: &Path) -> Result<Value, String> {
    read_json_path(&root.join("data/normalized/enemies.json"))
}

fn read_incarnon_catalog(root: &Path) -> Result<Value, String> {
    read_json_path(&root.join("data/weapon-wiki/incarnon-profiles.json"))
}

fn read_incarnon_manifest(root: &Path) -> Result<Value, String> {
    read_json_path(&root.join("data/weapon-wiki/manifest.json"))
}
fn normalize_weapon(item: &Value) -> Value {
    let raw = item
        .get("damagePerShot")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut damage = serde_json::Map::new();
    for (index, kind) in DAMAGE_TYPES.iter().enumerate() {
        if let Some(value) = raw.get(index).and_then(Value::as_f64).filter(|n| *n != 0.0) {
            damage.insert((*kind).to_string(), json!(value));
        }
    }
    json!({
        "name": string_field(item, "name"),
        "lookupName": string_field(item, "name").to_lowercase(),
        "uniqueName": string_field(item, "uniqueName"),
        "codexSecret": item.get("codexSecret").and_then(Value::as_bool).unwrap_or(false),
        "category": item.get("productCategory"),
        "slot": item.get("slot"),
        "trigger": item.get("trigger"),
        "baseDamageByType": damage,
        "baseDamageTotal": float_field(item, "totalDamage", 0.0),
        "criticalChance": float_field(item, "criticalChance", 0.0),
        "criticalMultiplier": float_field(item, "criticalMultiplier", 1.0),
        "statusChance": float_field(item, "procChance", 0.0),
        "fireRate": float_field(item, "fireRate", 0.0),
        "multishot": float_field(item, "multishot", 1.0),
        "magazineSize": item.get("magazineSize"),
        "reloadTime": item.get("reloadTime"),
        "accuracy": item.get("accuracy"),
        "masteryRequirement": item.get("masteryReq"),
        "slamAttack": item.get("slamAttack"),
        "slamRadialDamage": item.get("slamRadialDamage"),
        "slamRadius": item.get("slamRadius"),
        "slideAttack": item.get("slideAttack"),
        "heavyAttackDamage": item.get("heavyAttackDamage"),
        "heavySlamAttack": item.get("heavySlamAttack"),
        "heavySlamRadialDamage": item.get("heavySlamRadialDamage"),
        "heavySlamRadius": item.get("heavySlamRadius"),
        "windUp": item.get("windUp"),
        "followThrough": item.get("followThrough"),
        "comboDuration": item.get("comboDuration"),
        "range": item.get("range"),
        "source": "ExportWeapons_en.json"
    })
}
fn normalize_mod(item: &Value, texture_locations: &HashMap<String, String>) -> Value {
    let ranks = item
        .get("levelStats")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let rank_stats: Vec<Value> = ranks
        .iter()
        .map(|rank| rank.get("stats").cloned().unwrap_or(json!([])))
        .collect();
    let unique_name = string_field(item, "uniqueName");
    let image_url = texture_locations
        .get(&unique_name)
        .map(|texture| format!("https://content.warframe.com/PublicExport{texture}"))
        .unwrap_or_default();
    json!({
        "name": string_field(item, "name"),
        "lookupName": string_field(item, "name").to_lowercase(),
        "uniqueName": unique_name,
        "imageUrl": image_url,
        "codexSecret": item.get("codexSecret").and_then(Value::as_bool).unwrap_or(false),
        "rarity": item.get("rarity"),
        "compatibility": item.get("compatName"),
        "type": item.get("type"),
        "polarity": item.get("polarity"),
        "baseDrain": item.get("baseDrain"),
        "fusionLimit": item.get("fusionLimit"),
        "isUtility": item.get("isUtility").and_then(Value::as_bool).unwrap_or(false),
        "rankStats": rank_stats,
        "description": item.get("description").cloned().unwrap_or(json!([])),
        "source": "ExportUpgrades_en.json"
    })
}

pub fn normalize_public_export(root: &Path) -> Result<Value, String> {
    let upstream = root.join("data/public-export");
    let out = root.join("data/normalized");
    let staging = staging_directory(&out)?;
    let weapons_raw: Value = serde_json::from_slice(
        &fs::read(upstream.join("ExportWeapons_en.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mods_raw: Value = serde_json::from_slice(
        &fs::read(upstream.join("ExportUpgrades_en.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let texture_manifest: Value = serde_json::from_slice(
        &fs::read(upstream.join("ExportManifest.json")).map_err(|e| {
            format!("Public Export image manifest unavailable; run update-data first: {e}")
        })?,
    )
    .map_err(|e| e.to_string())?;
    let texture_locations: HashMap<String, String> = texture_manifest["Manifest"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            Some((
                entry["uniqueName"].as_str()?.to_string(),
                entry["textureLocation"].as_str()?.to_string(),
            ))
        })
        .collect();
    let warframes_raw: Value = serde_json::from_slice(
        &fs::read(upstream.join("ExportWarframes_en.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let companions_raw: Value = serde_json::from_slice(
        &fs::read(upstream.join("ExportSentinels_en.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let enemies_raw: Value = serde_json::from_slice(
        &fs::read(root.join("data/enemy-wiki/enemies.json"))
            .map_err(|e| format!("enemy wiki data unavailable; run update-data first: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
    let weapon_wiki_profiles = weapon_wiki_profiles(root)?;
    let weapons: Vec<Value> = weapons_raw
        .get("ExportWeapons")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| {
            item.get("name").and_then(Value::as_str).is_some()
                && item
                    .get("damagePerShot")
                    .and_then(Value::as_array)
                    .is_some()
        })
        .map(|item| {
            let mut weapon = normalize_weapon(item);
            if let Some(fields) = weapon.as_object_mut() {
                let profile = weapon_wiki_profiles.get(&string_field(item, "name").to_lowercase());
                fields.insert(
                    "isContinuousBeam".into(),
                    json!(profile.is_some_and(|(_, is_beam, _)| *is_beam)),
                );
                fields.insert(
                    "weaponClass".into(),
                    json!(profile.map(|(class, _, _)| class.as_str()).unwrap_or("")),
                );
                fields.insert(
                    "ammoCostPerAttack".into(),
                    json!(profile.map(|(_, _, ammo_cost)| *ammo_cost).unwrap_or(1.0)),
                );
            }
            weapon
        })
        .collect();
    let mods: Vec<Value> = mods_raw
        .get("ExportUpgrades")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| {
            item.get("name").and_then(Value::as_str).is_some()
                && item.get("uniqueName").and_then(Value::as_str).is_some()
        })
        .map(|item| normalize_mod(item, &texture_locations))
        .collect();
    let warframes: Vec<Value> = warframes_raw
        .get("ExportWarframes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| {
            item.get("productCategory").and_then(Value::as_str) == Some("Suits")
                && !item
                    .get("codexSecret")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
        })
        .map(|item| {
            json!({
                "name":string_field(item,"name"),
                "uniqueName":string_field(item,"uniqueName"),
                "abilities":item.get("abilities").cloned().unwrap_or(json!([])),
                "source":"ExportWarframes_en.json"
            })
        })
        .collect();
    let companions: Vec<Value> = companions_raw
        .get("ExportSentinels")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| {
            item.get("name").and_then(Value::as_str).is_some()
                && !item.get("codexSecret").and_then(Value::as_bool).unwrap_or(false)
        })
        .map(|item| json!({"name":string_field(item,"name"),"uniqueName":string_field(item,"uniqueName")}))
        .collect();
    let catalog = json!({
        "schemaVersion": 1,
        "dataSource": "Digital Extremes WARFRAME Public Export",
        "weapons": weapons,
        "mods": mods,
        "warframes": warframes,
        "companions": companions,
        "notes": [
            "Base values only; this catalog does not apply mods or implement damage rules.",
            "Some names have multiple uniqueName records; use uniqueName to disambiguate variants.",
            "Public Export does not provide a complete enemy damage-simulation model."
        ]
    });
    let catalog_bytes = serde_json::to_vec_pretty(&catalog).map_err(|e| e.to_string())?;
    let catalog_bytes = [catalog_bytes.as_slice(), b"\n"].concat();
    write_atomic(&staging.join("catalog.json"), &catalog_bytes)?;

    let enemy_records = enemies_raw.get("enemies").cloned().unwrap_or(json!([]));
    let enemy_catalog = json!({
        "schemaVersion": 1,
        "dataSource": "WARFRAME Wiki enemy stat modules",
        "sourceManifest": enemies_raw.get("sourceManifest"),
        "enemies": enemy_records,
        "notes": [
            "Base health, shields, armor, overguard, faction, and base level are sourced from the wiki modules.",
            "Scaled combat values are derived using the separate Enemy Level Scaling rules.",
            "Special boss attenuation and mission modifiers are not inferred by this catalog."
        ]
    });
    let enemy_bytes = serde_json::to_vec_pretty(&enemy_catalog).map_err(|e| e.to_string())?;
    let enemy_bytes = [enemy_bytes.as_slice(), b"\n"].concat();
    write_atomic(&staging.join("enemies.json"), &enemy_bytes)?;

    let upstream_manifest = fs::read(upstream.join("manifest.json"))
        .map_err(|e| format!("missing upstream manifest; fetch data first: {e}"))?;
    let upstream_manifest_value: Value =
        serde_json::from_slice(&upstream_manifest).map_err(|e| e.to_string())?;
    let enemy_wiki_manifest = fs::read(root.join("data/enemy-wiki/manifest.json"))
        .map_err(|e| format!("missing enemy wiki manifest: {e}"))?;
    let mut weapon_counts: HashMap<String, usize> = HashMap::new();
    for weapon in catalog["weapons"].as_array().into_iter().flatten() {
        *weapon_counts
            .entry(string_field(weapon, "lookupName"))
            .or_default() += 1;
    }
    let mut mod_counts: HashMap<String, usize> = HashMap::new();
    for item in catalog["mods"].as_array().into_iter().flatten() {
        *mod_counts
            .entry(string_field(item, "lookupName"))
            .or_default() += 1;
    }
    let manifest = json!({
        "schemaVersion": 1,
        "upstreamRetrievedAtUnix": upstream_manifest_value.get("retrievedAtUnix"),
        "upstreamManifestSha256": sha256(&upstream_manifest),
        "enemyWikiManifestSha256": sha256(&enemy_wiki_manifest),
        "weaponWikiModules": continuous_beam_module_hashes(root)?,
        "normalizedCatalog": {"file":"catalog.json", "bytes":catalog_bytes.len(), "sha256":sha256(&catalog_bytes)},
        "normalizedEnemyCatalog": {"file":"enemies.json", "bytes":enemy_bytes.len(), "sha256":sha256(&enemy_bytes)},
        "counts": {
            "weapons": catalog["weapons"].as_array().map(Vec::len).unwrap_or(0),
            "mods": catalog["mods"].as_array().map(Vec::len).unwrap_or(0),
            "warframes": catalog["warframes"].as_array().map(Vec::len).unwrap_or(0),
            "companions": catalog["companions"].as_array().map(Vec::len).unwrap_or(0),
            "enemies": enemy_catalog["enemies"].as_array().map(Vec::len).unwrap_or(0),
            "weaponNamesWithDuplicates": weapon_counts.values().filter(|n| **n > 1).count(),
            "modNamesWithDuplicates": mod_counts.values().filter(|n| **n > 1).count()
        }
    });
    write_atomic(
        &staging.join("manifest.json"),
        &serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
    )?;
    publish_staged_directory(&staging, &out)?;
    Ok(manifest)
}

fn continuous_beam_module_paths(root: &Path) -> [PathBuf; 3] {
    [
        root.join("data/weapon-wiki/sources/modules/Weapons_primary.lua"),
        root.join("data/weapon-wiki/sources/modules/Weapons_secondary.lua"),
        root.join("data/weapon-wiki/sources/modules/Weapons_melee.lua"),
    ]
}

fn continuous_beam_module_hashes(root: &Path) -> Result<Value, String> {
    let mut hashes = serde_json::Map::new();
    for path in continuous_beam_module_paths(root) {
        let bytes = fs::read(&path)
            .map_err(|e| format!("read weapon Wiki module {}: {e}", path.display()))?;
        hashes.insert(
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            json!(sha256(&bytes)),
        );
    }
    Ok(Value::Object(hashes))
}

/// Uses Wiki weapon classes and CompatibilityTags to distinguish continuous
/// beams from projectile weapons that merely accept beam-compatible mods.
fn weapon_wiki_profiles(root: &Path) -> Result<HashMap<String, (String, bool, f64)>, String> {
    let mut profiles = HashMap::new();
    for path in continuous_beam_module_paths(root) {
        let source = fs::read_to_string(&path)
            .map_err(|e| format!("read weapon Wiki module {}: {e}", path.display()))?;
        let lines: Vec<&str> = source.lines().collect();
        for start in 0..lines.len() {
            let Some(name) = parse_lua_key(lines[start]) else {
                continue;
            };
            let end = (start + 1..lines.len())
                .find(|index| parse_lua_key(lines[*index]).is_some())
                .unwrap_or(lines.len());
            let tags = lines[start + 1..end]
                .iter()
                .find(|line| line.contains("CompatibilityTags = {"))
                .copied()
                .unwrap_or_default();
            let class = lines[start + 1..end]
                .iter()
                .find_map(|line| line.split_once("Class = \"").map(|(_, rest)| rest))
                .and_then(|rest| rest.split_once('\"').map(|(value, _)| value))
                .unwrap_or_default()
                .to_string();
            let is_beam = tags.contains("\"BEAM\"") && !tags.contains("\"PROJECTILE\"");
            let ammo_cost = lines[start + 1..end]
                .iter()
                .find_map(|line| line.split_once("AmmoCost = ").map(|(_, raw)| raw))
                .and_then(|raw| raw.trim().trim_end_matches(',').parse::<f64>().ok())
                .unwrap_or(1.0);
            profiles.insert(name.to_lowercase(), (class, is_beam, ammo_cost));
        }
    }
    Ok(profiles)
}

pub fn update_and_normalize(root: &Path) -> Result<Value, String> {
    update_public_export(root)?;
    update_enemy_wiki(root)?;
    normalize_public_export(root)
}

fn parse_lua_key(line: &str) -> Option<String> {
    if !line.starts_with('\t') || line.starts_with("\t\t") || !line.trim_end().ends_with("= {") {
        return None;
    }
    let text = line.trim();
    if let Some(rest) = text.strip_prefix("[\"") {
        let end = rest.find("\"] = {")?;
        return Some(rest[..end].replace("\\\"", "\""));
    }
    let key = text.strip_suffix("= {")?.trim();
    if key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        Some(key.to_string())
    } else {
        None
    }
}

fn lua_scalar(lines: &[&str], field: &str) -> Option<Value> {
    let prefix = format!("\t\t\t{field} = ");
    for line in lines {
        if let Some(raw) = line.strip_prefix(&prefix) {
            let raw = raw.trim().trim_end_matches(',').trim();
            if raw == "true" {
                return Some(json!(true));
            }
            if raw == "false" {
                return Some(json!(false));
            }
            if raw.starts_with('"') && raw.ends_with('"') && raw.len() >= 2 {
                return Some(json!(raw[1..raw.len() - 1].replace("\\\"", "\"")));
            }
            if let Ok(value) = raw.parse::<i64>() {
                return Some(json!(value));
            }
            if let Ok(value) = raw.parse::<f64>() {
                return Some(json!(value));
            }
        }
    }
    None
}

fn parse_enemy_module(xml: &str, module: &str) -> Result<(Vec<Value>, Value), String> {
    let document = roxmltree::Document::parse(xml)
        .map_err(|e| format!("parse enemy wiki XML {module}: {e}"))?;
    let source_node = document
        .descendants()
        .find(|node| node.has_tag_name("text"))
        .ok_or_else(|| format!("enemy wiki export {module} has no page text"))?;
    let source = source_node
        .text()
        .ok_or_else(|| format!("enemy wiki export {module} has empty page text"))?;
    let revision = document
        .descendants()
        .find(|node| node.has_tag_name("revision"));
    let revision_id = revision
        .and_then(|node| node.children().find(|c| c.has_tag_name("id")))
        .and_then(|node| node.text())
        .unwrap_or_default();
    let revision_time = revision
        .and_then(|node| node.children().find(|c| c.has_tag_name("timestamp")))
        .and_then(|node| node.text())
        .unwrap_or_default();

    let lines: Vec<&str> = source.lines().collect();
    let mut records = Vec::new();
    for start in 0..lines.len() {
        let Some(key) = parse_lua_key(lines[start]) else {
            continue;
        };
        let end = (start + 1..lines.len())
            .find(|index| parse_lua_key(lines[*index]).is_some())
            .unwrap_or(lines.len());
        let entry = &lines[start + 1..end];
        let general_start = entry.iter().position(|line| line.trim() == "General = {");
        let stats_start = entry.iter().position(|line| line.trim() == "Stats = {");
        let Some(stats_start) = stats_start else {
            continue;
        };
        let stats_lines = &entry[stats_start + 1..];
        let general_lines = general_start
            .map(|g| &entry[g + 1..stats_start])
            .unwrap_or(&[]);
        let name = lua_scalar(general_lines, "Name")
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or(key);
        let faction = lua_scalar(general_lines, "Faction")
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        let health = lua_scalar(stats_lines, "Health");
        if health.is_none() {
            continue;
        }
        let mut record = serde_json::Map::new();
        record.insert("name".into(), json!(name));
        record.insert("lookupName".into(), json!(name.to_lowercase()));
        record.insert("module".into(), json!(module));
        record.insert("faction".into(), json!(faction));
        record.insert(
            "internalName".into(),
            lua_scalar(general_lines, "InternalName").unwrap_or(Value::Null),
        );
        record.insert(
            "factionDamageOverride".into(),
            lua_scalar(general_lines, "FactionDamageOverride").unwrap_or(Value::Null),
        );
        record.insert("baseHealth".into(), health.unwrap());
        record.insert(
            "baseShields".into(),
            lua_scalar(stats_lines, "Shield").unwrap_or(json!(0)),
        );
        record.insert(
            "baseArmor".into(),
            lua_scalar(stats_lines, "Armor").unwrap_or(json!(0)),
        );
        record.insert(
            "baseOverguard".into(),
            lua_scalar(stats_lines, "Overguard").unwrap_or(json!(0)),
        );
        record.insert(
            "baseLevel".into(),
            lua_scalar(stats_lines, "BaseLevel").unwrap_or(json!(1)),
        );
        for field in [
            "EximusHealth",
            "EximusShield",
            "EximusSHield",
            "EximusArmor",
            "EximusOverguard",
            "EximusDefault",
            "SteelPathDefault",
            "SteelPathHealthBonus",
            "ArchimedeaHealthBonus",
            "ProcResists",
        ] {
            if let Some(value) = lua_scalar(stats_lines, field) {
                let key = match field {
                    "EximusHealth" => "eximusHealth",
                    "EximusShield" | "EximusSHield" => "eximusShields",
                    "EximusArmor" => "eximusArmor",
                    "EximusOverguard" => "eximusOverguard",
                    "EximusDefault" => "eximusDefault",
                    "SteelPathDefault" => "steelPathDefault",
                    "SteelPathHealthBonus" => "steelPathHealthBonus",
                    "ArchimedeaHealthBonus" => "archimedeaHealthBonus",
                    "ProcResists" => "procResists",
                    _ => unreachable!(),
                };
                record.insert(key.into(), value);
            }
        }
        record.insert(
            "source".into(),
            json!(format!("Module:Enemies/data/{module}")),
        );
        records.push(Value::Object(record));
    }
    Ok((
        records,
        json!({"revisionId":revision_id,"revisionTimestamp":revision_time,"bytes":xml.len(),"sha256":sha256(xml.as_bytes())}),
    ))
}

pub fn update_enemy_wiki(root: &Path) -> Result<Value, String> {
    let out = root.join("data/enemy-wiki");
    let staging = staging_directory(&out)?;
    let mut records = Vec::new();
    let mut files = serde_json::Map::new();
    for module in ENEMY_WIKI_MODULES {
        let url =
            format!("https://wiki.warframe.com/w/Special:Export/Module:Enemies/data/{module}");
        let bytes = read_http(&url)?;
        let xml = String::from_utf8(bytes.clone())
            .map_err(|e| format!("enemy wiki XML {module} is not UTF-8: {e}"))?;
        let (mut parsed, metadata) = parse_enemy_module(&xml, module)?;
        if parsed.is_empty() {
            return Err(format!(
                "enemy wiki module {module} contained no enemy stat records"
            ));
        }
        records.append(&mut parsed);
        let filename = format!("ModuleEnemies_{module}.xml");
        write_atomic(&staging.join(&filename), &bytes)?;
        files.insert(module.to_string(), json!({"url":url,"file":filename,"revisionId":metadata["revisionId"],"revisionTimestamp":metadata["revisionTimestamp"],"bytes":bytes.len(),"sha256":sha256(&bytes)}));
    }
    let manifest = json!({
        "source":"WARFRAME Wiki enemy stat modules",
        "license":"WARFRAME Wiki licensing page: Module/MediaWiki code contributions are CC BY-SA 3.0 unless otherwise stated; site footer identifies CC BY-NC-SA 3.0 for site content. Review https://wiki.warframe.com/w/WARFRAME_Wiki:Licensing and https://weirdgloop.org/terms/",
        "retrievedAtUnix":unix_time_seconds(),
        "files":files,
        "enemyRecords":records.len(),
        "notes":["Base health, shields, armor, overguard, and base level are sourced from the wiki modules.","Level-scaled values are computed separately from the published Enemy Level Scaling formulas.","Special mission modifiers, bosses with damage attenuation, and exceptional enemy variants may need additional scenario-specific rules."]
    });
    write_atomic(
        &staging.join("enemies.json"),
        &serde_json::to_vec_pretty(&json!({"sourceManifest":manifest,"enemies":records}))
            .map_err(|e| e.to_string())?,
    )?;
    write_atomic(
        &staging.join("manifest.json"),
        &serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
    )?;
    publish_staged_directory(&staging, &out)?;
    Ok(manifest)
}

#[derive(Default)]
struct ModBonuses {
    damage_pct: f64,
    sentient_damage_pct: f64,
    status_damage_pct: f64,
    critical_chance_pct: f64,
    critical_damage_pct: f64,
    status_chance_pct: f64,
    multishot_pct: f64,
    fire_rate_pct: f64,
    heavy_attack_wind_up_speed_pct: f64,
    heavy_attack_efficiency_pct: f64,
    life_steal_on_heavy_attack_pct: f64,
    condition_overload_pct_per_status_type: f64,
    reload_speed_pct: f64,
    punch_through: f64,
    status_duration_pct: f64,
    ordered_element_pct: Vec<(String, f64)>,
    equipped: Vec<Value>,
}

fn clean_mod_label(text: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    for ch in text.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(ch),
            _ => {}
        }
    }
    result
        .split('(')
        .next()
        .unwrap_or(&result)
        .trim()
        .to_string()
}

fn parse_percent_effect(stat: &str) -> Result<(f64, String), String> {
    let (number, label) = stat
        .split_once('%')
        .ok_or_else(|| format!("unsupported mod stat {stat:?}: expected a percentage"))?;
    let pct = number
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("unsupported mod percentage in {stat:?}"))?;
    Ok((pct, clean_mod_label(label)))
}

fn parse_flat_effect(stat: &str) -> Result<(f64, String), String> {
    let stat = stat.trim();
    let (number, label) = stat
        .split_once(char::is_whitespace)
        .ok_or_else(|| format!("unsupported mod stat {stat:?}: expected a value and stat name"))?;
    let value = number
        .trim_start_matches('+')
        .parse::<f64>()
        .map_err(|_| format!("unsupported flat mod value in {stat:?}"))?;
    Ok((value, clean_mod_label(label)))
}

fn is_conditional_mod_effect(stat: &str) -> bool {
    // Public Export stores trigger text and the conditional bonus in one stat
    // string (for example, Galvanized Chamber's "On Kill:\r\n+30%...").
    // Keep these effects in the equipped-mod metadata, but don't apply them to
    // the always-active weapon preview until the calculation has a matching
    // condition/state enabled.
    stat.to_ascii_lowercase()
        .contains("damage per status type affecting the target")
        || stat
            .trim_start()
            .lines()
            .next()
            .is_some_and(|line| line.trim_end().ends_with(':'))
}

fn condition_overload_effect(stat: &str) -> Option<Value> {
    let (value_pct, label) = parse_percent_effect(stat).ok()?;
    let label = label.strip_prefix("Melee ").unwrap_or(&label);
    if !label.eq_ignore_ascii_case("Damage per Status Type affecting the target") {
        return None;
    }
    Some(json!({
        "trigger":"Target Status Types",
        "stat":"Melee Damage",
        "kind":"conditionOverloadPctPerStatusType",
        "valuePct":value_pct
    }))
}

fn kill_multishot_effect(stat: &str) -> Option<Value> {
    let (trigger, effect) = stat.split_once('\n')?;
    if !trigger.trim().eq_ignore_ascii_case("On Kill:") {
        return None;
    }
    let (amount, label) = effect.split_once('%')?;
    let amount = amount.trim().trim_start_matches('+').parse::<f64>().ok()?;
    let label = label.trim().to_ascii_lowercase();
    let duration_text = label.strip_prefix("multishot for ")?;
    let (duration_text, stacks_text) = duration_text.split_once("s.")?;
    let duration = duration_text.trim().parse::<f64>().ok()?;
    let stacks = stacks_text
        .trim()
        .strip_prefix("stacks up to ")?
        .trim_end_matches('.')
        .trim_end_matches('x')
        .parse::<u32>()
        .ok()?;
    Some(json!({
        "trigger":"On Kill",
        "stat":"Multishot",
        "valuePct":amount,
        "durationSeconds":duration,
        "maxStacks":stacks
    }))
}

fn reload_time_after_speed_bonus(base_reload: f64, reload_speed_pct: f64) -> Result<f64, String> {
    let multiplier = 1.0 + reload_speed_pct / 100.0;
    if multiplier <= 0.0 {
        return Err("reload speed bonuses reduce reload speed below zero".into());
    }
    Ok(base_reload / multiplier)
}

pub fn mod_fits_weapon(weapon: &Value, item: &Value) -> bool {
    let Some(kind) = item.get("type").and_then(Value::as_str) else {
        return false;
    };
    let slot = weapon.get("slot").and_then(Value::as_u64).unwrap_or(0);
    let expected_slot = match kind {
        "PRIMARY" => 1,
        "SECONDARY" => 0,
        "MELEE" => 5,
        _ => return false,
    };
    let special_weapon_family = if slot == 7 {
        exalted_weapon_mod_family(weapon)
    } else {
        None
    };
    if slot != expected_slot
        && special_weapon_family.is_none_or(|(special_slot, _)| special_slot != expected_slot)
    {
        return false;
    }
    let compatibility = string_field(item, "compatibility").to_ascii_lowercase();
    let unique_name = string_field(weapon, "uniqueName").to_ascii_lowercase();
    let weapon_name = string_field(weapon, "name").to_ascii_lowercase();
    let sentinel_weapon = weapon["category"].as_str() == Some("SentinelWeapons");
    if sentinel_weapon && kind == "PRIMARY" {
        return match compatibility.as_str() {
            "any" | "primary" => true,
            "rifle" => !["sweeper", "deconstructor"]
                .iter()
                .any(|name| weapon_name.contains(name)),
            "shotgun" => weapon_name.contains("sweeper"),
            "melee" => weapon_name.contains("deconstructor"),
            "sniper" => weapon_name.contains("vulklok"),
            _ => compatibility == weapon_name,
        };
    }
    match compatibility.as_str() {
        "any" | "primary" | "secondary" | "melee" => true,
        "rifle" => {
            special_weapon_family.is_some_and(|(_, family)| family == "Rifle")
                || weapon.get("weaponClass").and_then(Value::as_str) == Some("Rifle")
                || unique_name.contains("/rifle/")
        }
        "pistol" => {
            special_weapon_family.is_some_and(|(_, family)| family == "Pistol")
                || weapon.get("weaponClass").and_then(Value::as_str) == Some("Pistol")
                || unique_name.contains("/pistol/")
                || unique_name.contains("/pistols/")
                || unique_name.contains("pistols")
        }
        "shotgun" => {
            special_weapon_family.is_some_and(|(_, family)| family == "Shotgun")
                || weapon.get("weaponClass").and_then(Value::as_str) == Some("Shotgun")
                || unique_name.contains("/shotgun/")
        }
        "bow" => {
            special_weapon_family.is_some_and(|(_, family)| family == "Bow")
                || weapon.get("weaponClass").and_then(Value::as_str) == Some("Bow")
                || unique_name.contains("/bow/")
                || weapon_name.contains(" bow")
        }
        "sniper" => {
            special_weapon_family.is_some_and(|(_, family)| family == "Sniper")
                || weapon.get("weaponClass").and_then(Value::as_str) == Some("Sniper")
                || unique_name.contains("/sniperrifle/")
                || unique_name.contains("/sniper/")
        }
        _ => compatibility == weapon_name,
    }
}

/// Public Export places moddable Exalted weapons and Garuda's Talons in the
/// SpecialItems slot. Use their actual slot and class when checking compatibility.
fn exalted_weapon_mod_family(weapon: &Value) -> Option<(u64, &'static str)> {
    let class = weapon.get("weaponClass").and_then(Value::as_str)?;
    if class != "Exalted Weapon" && class != "Claws" {
        return None;
    }
    if weapon
        .get("comboDuration")
        .is_some_and(|value| !value.is_null())
    {
        return Some((5, "Melee"));
    }
    let name = string_field(weapon, "name").to_ascii_lowercase();
    if let Some(family) = weapon.get("modFamily").and_then(Value::as_str) {
        return match family {
            "Rifle" => Some((1, "Rifle")),
            "Shotgun" => Some((1, "Shotgun")),
            "Bow" => Some((1, "Bow")),
            "Sniper" => Some((1, "Sniper")),
            "Pistol" => Some((0, "Pistol")),
            "Melee" => Some((5, "Melee")),
            _ => None,
        };
    }
    if name.contains("artemis bow") {
        return Some((1, "Bow"));
    }
    if name == "neutralizer" {
        return Some((1, "Sniper"));
    }
    if [
        "dex pixia",
        "diwata",
        "regulators",
        "balefire charger",
        "noctua",
        "glory",
    ]
    .iter()
    .any(|base| name == *base || name == format!("{base} prime"))
    {
        return Some((0, "Pistol"));
    }
    None
}

/// Return visible Warframe mods from the Public Export's Warframe mod category.
pub fn list_mods_for_warframe(root: &Path) -> Result<Vec<Value>, String> {
    list_mods_for_warframe_from_catalog(&read_catalog(root)?)
}

pub fn list_mods_for_warframe_db(db_path: &Path) -> Result<Vec<Value>, String> {
    list_mods_for_warframe_from_catalog(&crate::database::catalog(db_path)?)
}

/// Return standard Parazon hacking and Mercy mods. The Parazon export also
/// includes Immortal/Requiem and newer special-event mods; those are not part
/// of the regular three-slot Parazon loadout.
pub fn list_mods_for_parazon_db(db_path: &Path) -> Result<Vec<Value>, String> {
    let catalog = crate::database::catalog(db_path)?;
    let mut grouped: HashMap<String, Vec<Value>> = HashMap::new();
    for item in catalog["mods"]
        .as_array()
        .ok_or("mod catalog is missing")?
        .iter()
        .filter(|item| item["type"].as_str() == Some("PARAZON"))
        .filter(|item| {
            let unique_name = string_field(item, "uniqueName").to_ascii_lowercase();
            unique_name.contains("/dataspike/cipher/")
                || unique_name.contains("/dataspike/assassin/")
                || unique_name.contains("/warframe/avatartimelimitincrease")
        })
    {
        grouped
            .entry(string_field(item, "lookupName"))
            .or_default()
            .push(item.clone());
    }
    let mut mods: Vec<Value> = grouped
        .into_values()
        .map(|choices| {
            let refs = choices.iter().collect::<Vec<_>>();
            prefer_canonical_mod_variant(refs)
                .into_iter()
                .max_by_key(|item| item["fusionLimit"].as_u64().unwrap_or(0))
                .cloned()
                .unwrap_or_else(|| choices[0].clone())
        })
        .collect();
    mods.sort_by(|a, b| {
        string_field(a, "name")
            .to_lowercase()
            .cmp(&string_field(b, "name").to_lowercase())
    });
    Ok(mods)
}

fn list_mods_for_warframe_from_catalog(catalog: &Value) -> Result<Vec<Value>, String> {
    let mut grouped: HashMap<String, Vec<Value>> = HashMap::new();
    for item in catalog["mods"]
        .as_array()
        .ok_or("mod catalog is missing")?
        .iter()
        .filter(|item| {
            // DE marks several legitimate Warframe mods (including Primed
            // and Umbral mods) as codexSecret. Keep those; ranked duplicate
            // variants are resolved below by prefer_canonical_mod_variant.
            matches!(item["type"].as_str(), Some("WARFRAME" | "AURA" | "EXILUS"))
        })
    {
        grouped
            .entry(string_field(item, "lookupName"))
            .or_default()
            .push(item.clone());
    }
    let mut mods: Vec<Value> = grouped
        .into_values()
        .map(|choices| {
            let refs = choices.iter().collect::<Vec<_>>();
            let preferred = prefer_canonical_mod_variant(refs);
            preferred
                .into_iter()
                .max_by_key(|item| item["fusionLimit"].as_u64().unwrap_or(0))
                .cloned()
                .unwrap_or_else(|| choices[0].clone())
        })
        .collect();
    mods.sort_by(|a, b| {
        string_field(a, "name")
            .to_lowercase()
            .cmp(&string_field(b, "name").to_lowercase())
    });
    Ok(mods)
}

fn is_ranked_variant(item: &Value) -> bool {
    string_field(item, "uniqueName").split('/').any(|part| {
        matches!(
            part.to_ascii_lowercase().as_str(),
            "beginner" | "intermediate" | "expert"
        )
    })
}

fn prefer_canonical_mod_variant(mut choices: Vec<&Value>) -> Vec<&Value> {
    let standard: Vec<&Value> = choices
        .iter()
        .copied()
        .filter(|item| !is_ranked_variant(item))
        .collect();
    if !standard.is_empty() {
        choices = standard;
    }
    let shortest = choices
        .iter()
        .map(|item| {
            string_field(item, "uniqueName")
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .len()
        })
        .min();
    if let Some(shortest) = shortest {
        choices.retain(|item| {
            string_field(item, "uniqueName")
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .len()
                == shortest
        });
    }
    choices
}

/// Return visible mods accepted by the same compatibility rules as the case builder.
pub fn list_mods_for_weapon(root: &Path, weapon_name: &str) -> Result<Vec<Value>, String> {
    list_mods_for_weapon_from_catalog(&read_catalog(root)?, weapon_name)
}

pub fn list_mods_for_weapon_db(db_path: &Path, weapon_name: &str) -> Result<Vec<Value>, String> {
    list_mods_for_weapon_from_catalog(&crate::database::catalog(db_path)?, weapon_name)
}

fn list_mods_for_weapon_from_catalog(
    catalog: &Value,
    weapon_name: &str,
) -> Result<Vec<Value>, String> {
    let weapons = catalog["weapons"]
        .as_array()
        .ok_or("weapon catalog is missing")?;
    let matching = weapons
        .iter()
        .filter(|w| string_field(w, "lookupName") == weapon_name.to_lowercase())
        .collect::<Vec<_>>();
    if matching.len() != 1 {
        return Err(format!("weapon {weapon_name:?} is missing or ambiguous"));
    }
    let weapon = matching[0];
    let mut grouped: HashMap<String, Vec<Value>> = HashMap::new();
    for item in catalog["mods"]
        .as_array()
        .ok_or("mod catalog is missing")?
        .iter()
        // DE marks several mods that are usable on weapons as codexSecret,
        // including the Sacrificial set. Visibility in Public Export is not
        // the same as in-game equipability; keep compatible canonical mods.
        .filter(|m| mod_fits_weapon(weapon, m))
    {
        grouped
            .entry(string_field(item, "lookupName"))
            .or_default()
            .push(item.clone());
    }
    let mut mods = Vec::new();
    for (_, mut choices) in grouped {
        let borrowed = prefer_canonical_mod_variant(choices.iter().collect());
        choices = borrowed.into_iter().cloned().collect();
        choices.sort_by_key(|item| std::cmp::Reverse(item["fusionLimit"].as_u64().unwrap_or(0)));
        let best_rank = choices
            .first()
            .and_then(|item| item["fusionLimit"].as_u64())
            .unwrap_or(0);
        choices.retain(|item| item["fusionLimit"].as_u64().unwrap_or(0) == best_rank);
        if choices.len() == 1 {
            mods.push(choices.remove(0));
        }
    }
    mods.sort_by_key(|m| string_field(m, "name").to_lowercase());
    Ok(mods)
}

fn resolve_mod<'a>(
    mods: &'a [Value],
    weapon: &Value,
    requested_name: &str,
) -> Result<&'a Value, String> {
    let mut matching: Vec<&Value> = mods
        .iter()
        .filter(|item| {
            string_field(item, "lookupName") == requested_name.trim().to_lowercase()
                && mod_fits_weapon(weapon, item)
        })
        .collect();
    if matching.is_empty() {
        return Err(format!(
            "no compatible public mod named {requested_name:?} for {}",
            string_field(weapon, "name")
        ));
    }
    matching = prefer_canonical_mod_variant(matching);
    matching.sort_by_key(|item| std::cmp::Reverse(item["fusionLimit"].as_u64().unwrap_or(0)));
    let best_rank = matching[0]["fusionLimit"].as_u64().unwrap_or(0);
    matching.retain(|item| item["fusionLimit"].as_u64().unwrap_or(0) == best_rank);
    if matching.len() > 1 {
        let choices = matching
            .iter()
            .map(|item| string_field(item, "uniqueName"))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "mod name {requested_name:?} is ambiguous; use a unique-name selector (available: {choices})"
        ));
    }
    Ok(matching[0])
}

fn add_mod_effect(
    bonuses: &mut ModBonuses,
    stat: &str,
    set_bonus_multiplier: f64,
) -> Result<(), String> {
    // Punch Through is measured in meters rather than percent. It does not
    // change a single-target hit's damage, but it is a valid weapon stat and
    // must not prevent the rest of a multi-stat mod (such as Primed Shred)
    // from contributing to the weapon preview or damage calculation.
    if stat.trim_start().starts_with('x') {
        let (multiplier, label) = parse_flat_effect(stat.trim_start_matches('x'))?;
        if label.eq_ignore_ascii_case("Damage to Sentients") {
            // The Sacrificial set scales the full multiplier shown by the
            // mod. With both mods equipped, x1.33 becomes x1.66 (displayed
            // in-game as x1.7), so do not scale only the bonus over x1.0.
            bonuses.sentient_damage_pct += (multiplier * set_bonus_multiplier - 1.0) * 100.0;
            return Ok(());
        }
        return Err(format!("mod stat {stat:?} is not supported yet"));
    }
    if !stat.contains('%') {
        let (value, label) = parse_flat_effect(stat)?;
        if label.eq_ignore_ascii_case("Punch Through") {
            bonuses.punch_through += value;
            return Ok(());
        }
        return Err(format!(
            "mod stat {stat:?} is not supported yet; supported flat stat: Punch Through"
        ));
    }
    let (pct, label) = parse_percent_effect(stat)?;
    let pct = pct * set_bonus_multiplier;
    match label.to_ascii_lowercase().as_str() {
        "damage" | "melee damage" => bonuses.damage_pct += pct,
        "damage to sentients" => bonuses.sentient_damage_pct += pct,
        "status damage" => bonuses.status_damage_pct += pct,
        "critical chance" => bonuses.critical_chance_pct += pct,
        "critical damage" => bonuses.critical_damage_pct += pct,
        "status chance" => bonuses.status_chance_pct += pct,
        "multishot" => bonuses.multishot_pct += pct,
        "fire rate" | "melee attack speed" => bonuses.fire_rate_pct += pct,
        "heavy attack wind up speed" => bonuses.heavy_attack_wind_up_speed_pct += pct,
        "heavy attack efficiency" => bonuses.heavy_attack_efficiency_pct += pct,
        "life steal on heavy attack" => bonuses.life_steal_on_heavy_attack_pct += pct,
        "reload speed" => bonuses.reload_speed_pct += pct,
        "status duration" => bonuses.status_duration_pct += pct,
        _ => {
            let element = [
                "Heat",
                "Cold",
                "Electricity",
                "Toxin",
                "Blast",
                "Corrosive",
                "Gas",
                "Magnetic",
                "Radiation",
                "Viral",
            ]
            .iter()
            .find(|candidate| candidate.eq_ignore_ascii_case(&label));
            if let Some(element) = element {
                bonuses
                    .ordered_element_pct
                    .push(((*element).to_string(), pct));
            } else {
                return Err(format!(
                    "mod stat {stat:?} is not supported yet; supported: Damage, Status Damage, Critical Chance, Critical Damage, Status Chance, Status Duration, Multishot, Fire Rate, Heavy Attack Wind Up Speed, Heavy Attack Efficiency, Life Steal on Heavy Attack, and elemental damage types"
                ));
            }
        }
    }
    Ok(())
}

fn resolve_mods(
    catalog_mods: &[Value],
    weapon: &Value,
    specifications: &[String],
) -> Result<ModBonuses, String> {
    let mut bonuses = ModBonuses::default();
    let mut unique_names = HashSet::new();
    let sacrificial_names = ["sacrificial pressure", "sacrificial steel"];
    let mut sacrificial_count = 0;
    for specification in specifications {
        let (name, _) = specification
            .split_once('=')
            .ok_or_else(|| format!("mod must use NAME=RANK syntax, got {specification:?}"))?;
        if sacrificial_names.contains(&name.trim().to_ascii_lowercase().as_str()) {
            sacrificial_count += 1;
        }
    }
    let sacrificial_set_multiplier = if sacrificial_count >= sacrificial_names.len() {
        1.25
    } else {
        1.0
    };
    for specification in specifications {
        let (name, rank_text) = specification
            .split_once('=')
            .ok_or_else(|| format!("mod must use NAME=RANK syntax, got {specification:?}"))?;
        let rank: usize = rank_text
            .parse()
            .map_err(|_| format!("invalid rank in mod specification {specification:?}"))?;
        let item = resolve_mod(catalog_mods, weapon, name)?;
        let unique_name = string_field(item, "uniqueName");
        if !unique_names.insert(unique_name.clone()) {
            return Err(format!("mod {name:?} is installed more than once"));
        }
        let fusion_limit = item["fusionLimit"].as_u64().unwrap_or(0) as usize;
        if rank > fusion_limit {
            return Err(format!(
                "{name} max rank is {fusion_limit}, but rank {rank} was requested"
            ));
        }
        let rank_stats = item["rankStats"][rank]
            .as_array()
            .ok_or_else(|| format!("{name} has no Public Export stats at rank {rank}"))?;
        let effects: Vec<String> = rank_stats
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        if effects.is_empty() {
            return Err(format!("{name} has no supported stats at rank {rank}"));
        }
        for stat in &effects {
            if is_conditional_mod_effect(stat) {
                if name.trim().eq_ignore_ascii_case("Condition Overload") {
                    bonuses.condition_overload_pct_per_status_type +=
                        condition_overload_effect(stat)
                            .and_then(|effect| effect["valuePct"].as_f64())
                            .unwrap_or(0.0);
                }
                // Conditional lines remain visible in `effects`; the combat
                // simulator consumes explicitly modeled trigger metadata.
                continue;
            }
            let set_bonus_multiplier = if sacrificial_set_multiplier > 1.0
                && sacrificial_names.contains(&name.trim().to_ascii_lowercase().as_str())
            {
                sacrificial_set_multiplier
            } else {
                1.0
            };
            add_mod_effect(&mut bonuses, stat, set_bonus_multiplier)
                .map_err(|error| format!("{name} rank {rank}: {error}"))?;
        }
        let conditional_effects: Vec<Value> = effects
            .iter()
            .filter_map(|stat| {
                kill_multishot_effect(stat).or_else(|| {
                    (name.trim().eq_ignore_ascii_case("Condition Overload"))
                        .then(|| condition_overload_effect(stat))
                        .flatten()
                })
            })
            .collect();
        bonuses.equipped.push(json!({
            "name":string_field(item,"name"), "rank":rank,
            "uniqueName":unique_name, "effects":effects,
            "conditionalEffects":conditional_effects
        }));
    }
    Ok(bonuses)
}

pub fn make_weapon_case(
    root: &Path,
    weapon_name: &str,
    enemy_name: &str,
    normal_level: u32,
    steel_path: bool,
    seconds: f64,
    mod_specifications: &[String],
) -> Result<Value, String> {
    make_weapon_case_for_attack(
        root,
        weapon_name,
        enemy_name,
        normal_level,
        steel_path,
        seconds,
        "",
        mod_specifications,
    )
}

fn adversary_variant_info(name: &str) -> Option<Value> {
    let lower = name.to_ascii_lowercase();
    let (family, source) = if lower.starts_with("kuva ") {
        ("Kuva", "progenitor Warframe")
    } else if lower.starts_with("tenet ") {
        ("Tenet", "progenitor Warframe or shop rotation")
    } else if lower.starts_with("coda ") || lower.starts_with("dual coda ") {
        ("Coda", "Eleanor's shop rotation")
    } else {
        return None;
    };
    Some(json!({
        "family": family,
        "bonusSource": source,
        "bonusTypes": ["Impact", "Heat", "Cold", "Electricity", "Toxin", "Magnetic", "Radiation"],
        "minimumBonusPct": 25.0,
        "maximumBonusPct": 60.0,
        "maximumRank": 40,
        "valenceFusion": true,
        "elementalVice": true
    }))
}

pub fn make_weapon_case_for_attack(
    root: &Path,
    weapon_name: &str,
    enemy_name: &str,
    normal_level: u32,
    steel_path: bool,
    seconds: f64,
    attack_mode: &str,
    mod_specifications: &[String],
) -> Result<Value, String> {
    make_weapon_case_for_attack_with_mechanics(
        root,
        weapon_name,
        enemy_name,
        normal_level,
        steel_path,
        seconds,
        attack_mode,
        0,
        1.0,
        mod_specifications,
    )
}

pub fn make_weapon_case_for_attack_with_mechanics(
    root: &Path,
    weapon_name: &str,
    enemy_name: &str,
    normal_level: u32,
    steel_path: bool,
    seconds: f64,
    attack_mode: &str,
    slam_capacitor_charges: u8,
    heavy_attack_combo_multiplier: f64,
    mod_specifications: &[String],
) -> Result<Value, String> {
    make_weapon_case_for_attack_with_valence(
        root,
        weapon_name,
        enemy_name,
        normal_level,
        steel_path,
        seconds,
        attack_mode,
        slam_capacitor_charges,
        heavy_attack_combo_multiplier,
        None,
        0.0,
        mod_specifications,
    )
}

pub fn make_weapon_case_for_attack_with_valence(
    root: &Path,
    weapon_name: &str,
    enemy_name: &str,
    normal_level: u32,
    steel_path: bool,
    seconds: f64,
    attack_mode: &str,
    slam_capacitor_charges: u8,
    heavy_attack_combo_multiplier: f64,
    valence_element: Option<&str>,
    valence_bonus_pct: f64,
    mod_specifications: &[String],
) -> Result<Value, String> {
    make_weapon_case_for_attack_with_mechanics_from_sources(
        root,
        read_catalog(root)?,
        read_enemy_catalog(root)?,
        read_incarnon_catalog(root)?,
        read_incarnon_manifest(root)?,
        weapon_name,
        enemy_name,
        normal_level,
        steel_path,
        seconds,
        attack_mode,
        slam_capacitor_charges,
        heavy_attack_combo_multiplier,
        valence_element,
        valence_bonus_pct,
        mod_specifications,
    )
}

pub fn make_weapon_case_for_attack_with_mechanics_db(
    db_path: &Path,
    weapon_name: &str,
    enemy_name: &str,
    normal_level: u32,
    steel_path: bool,
    seconds: f64,
    attack_mode: &str,
    slam_capacitor_charges: u8,
    heavy_attack_combo_multiplier: f64,
    mod_specifications: &[String],
) -> Result<Value, String> {
    make_weapon_case_for_attack_with_valence_db(
        db_path,
        weapon_name,
        enemy_name,
        normal_level,
        steel_path,
        seconds,
        attack_mode,
        slam_capacitor_charges,
        heavy_attack_combo_multiplier,
        None,
        0.0,
        mod_specifications,
    )
}

pub fn make_weapon_case_for_attack_with_valence_db(
    db_path: &Path,
    weapon_name: &str,
    enemy_name: &str,
    normal_level: u32,
    steel_path: bool,
    seconds: f64,
    attack_mode: &str,
    slam_capacitor_charges: u8,
    heavy_attack_combo_multiplier: f64,
    valence_element: Option<&str>,
    valence_bonus_pct: f64,
    mod_specifications: &[String],
) -> Result<Value, String> {
    make_weapon_case_for_attack_with_mechanics_from_sources(
        db_path,
        crate::database::catalog(db_path)?,
        crate::database::enemy_catalog(db_path)?,
        crate::database::incarnon_catalog(db_path)?,
        crate::database::source_manifest(db_path, "incarnon_wiki")?,
        weapon_name,
        enemy_name,
        normal_level,
        steel_path,
        seconds,
        attack_mode,
        slam_capacitor_charges,
        heavy_attack_combo_multiplier,
        valence_element,
        valence_bonus_pct,
        mod_specifications,
    )
}

fn make_weapon_case_for_attack_with_mechanics_from_sources(
    source_root: &Path,
    catalog: Value,
    enemy_catalog: Value,
    incarnon_catalog: Value,
    incarnon_manifest: Value,
    weapon_name: &str,
    enemy_name: &str,
    normal_level: u32,
    steel_path: bool,
    seconds: f64,
    attack_mode: &str,
    slam_capacitor_charges: u8,
    heavy_attack_combo_multiplier: f64,
    valence_element: Option<&str>,
    valence_bonus_pct: f64,
    mod_specifications: &[String],
) -> Result<Value, String> {
    let matching: Vec<&Value> = catalog["weapons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|weapon| string_field(weapon, "lookupName") == weapon_name.to_lowercase())
        .collect();
    if matching.is_empty() {
        return Err(format!("no Public Export weapon named {weapon_name:?}"));
    }
    if matching.len() > 1 {
        return Err(format!(
            "weapon name {weapon_name:?} is ambiguous; use an exact uniqueName selector (not yet implemented)"
        ));
    }
    let weapon = matching[0];
    let attack_profile = weapon_attack_profile_from_catalog(
        &catalog,
        &incarnon_catalog,
        &incarnon_manifest,
        weapon_name,
    )?;
    let available_modes = attack_profile["attackModes"]
        .as_array()
        .ok_or("weapon attack modes are missing")?;
    let selected_mode = if attack_mode.is_empty() {
        available_modes
            .first()
            .ok_or("weapon has no attack modes")?
    } else {
        available_modes
            .iter()
            .find(|mode| mode["id"].as_str() == Some(attack_mode))
            .ok_or_else(|| {
                format!("attack mode {attack_mode:?} is not available for {weapon_name}")
            })?
    };
    let is_arca_titron = string_field(weapon, "lookupName") == "arca titron";
    let is_slam = selected_mode["isSlam"].as_bool() == Some(true);
    let is_heavy_attack = selected_mode["isHeavyAttack"].as_bool() == Some(true);
    if slam_capacitor_charges > 5 {
        return Err("Arca Titron Slam Capacitor charges must be between 0 and 5".into());
    }
    if slam_capacitor_charges > 0 && (!is_arca_titron || !is_slam) {
        return Err("Slam Capacitor charges apply only to Arca Titron slam attacks".into());
    }
    if !heavy_attack_combo_multiplier.is_finite()
        || !(1.0..=12.0).contains(&heavy_attack_combo_multiplier)
    {
        return Err("Heavy attack combo multiplier must be between 1 and 12".into());
    }
    let mode_base_damage = selected_mode["baseDamage"].as_f64().unwrap_or(0.0);
    let adversary = adversary_variant_info(&string_field(weapon, "name"));
    if !valence_bonus_pct.is_finite() {
        return Err("Valence bonus must be a finite percentage".into());
    }
    if valence_element.is_some() && adversary.is_none() {
        return Err(format!(
            "{} does not use a Valence bonus",
            string_field(weapon, "name")
        ));
    }
    if valence_element.is_some() {
        if !(25.0..=60.0).contains(&valence_bonus_pct) {
            return Err("Valence bonus must be between 25% and 60%".into());
        }
    } else if valence_bonus_pct != 0.0 {
        return Err("Choose a Valence element when entering a Valence bonus".into());
    }
    if let Some(element) = valence_element {
        if !matches!(
            element,
            "Impact" | "Heat" | "Cold" | "Electricity" | "Toxin" | "Magnetic" | "Radiation"
        ) {
            return Err(format!(
                "{element} is not a valid adversary weapon Valence type"
            ));
        }
    }
    let valence_base_damage = if valence_element.is_some() {
        mode_base_damage * valence_bonus_pct / 100.0
    } else {
        0.0
    };
    let base_damage = weapon["baseDamageTotal"].as_f64().unwrap_or(0.0);
    let attack_scale = if base_damage > 0.0 {
        mode_base_damage / base_damage
    } else {
        1.0
    };
    let catalog_mods = catalog["mods"]
        .as_array()
        .ok_or("normalized mod catalog is missing")?;
    let bonuses = resolve_mods(catalog_mods, weapon, mod_specifications)?;
    let damage_multiplier = 1.0 + bonuses.damage_pct / 100.0;
    if damage_multiplier <= 0.0 {
        return Err("combined base damage mods reduce damage below zero".into());
    }
    // Slam Capacitor is additive with base-damage mods, so represent its
    // contribution as a ratio applied after the ordinary modded damage stats.
    let slam_capacitor_bonus = if is_arca_titron && is_slam {
        f64::from(slam_capacitor_charges) * 2.5
    } else {
        0.0
    };
    let slam_capacitor_multiplier = (damage_multiplier + slam_capacitor_bonus) / damage_multiplier;
    let mut final_damage_types = serde_json::Map::new();
    if is_arca_titron && is_slam {
        // Arca Titron's slam damage is specifically 100% Electricity, unlike
        // its normal melee attack's Impact/Slash distribution.
        final_damage_types.insert(
            "Electricity".into(),
            json!(mode_base_damage * damage_multiplier),
        );
    } else if let Some(mode_types) = selected_mode["damageByType"].as_object() {
        for (kind, amount) in mode_types {
            final_damage_types.insert(
                kind.clone(),
                json!(amount.as_f64().unwrap_or(0.0) * damage_multiplier),
            );
        }
    } else if let Some(base_types) = weapon["baseDamageByType"].as_object() {
        for (kind, amount) in base_types {
            final_damage_types.insert(
                kind.clone(),
                json!(amount.as_f64().unwrap_or(0.0) * damage_multiplier * attack_scale),
            );
        }
    }
    let elemental_types = ["Heat", "Cold", "Electricity", "Toxin"];
    let mut innate = Vec::new();
    for kind in elemental_types {
        if let Some(amount) = final_damage_types
            .remove(kind)
            .and_then(|value| value.as_f64())
        {
            innate.push((kind.to_string(), amount));
        }
    }
    if let Some(element) = valence_element {
        innate.push((element.to_string(), valence_base_damage * damage_multiplier));
    }
    // Elemental mods are combined in installed slot order. Preserve this
    // order, then combine the weapon's innate/Valence elements in HCET order.
    // The specification list is built from mod slots in reading order. Preserve
    // that order: it determines which primary elements combine with one another.
    let elemental_mods = bonuses.ordered_element_pct.clone();
    let mut ordered_primary: Vec<(String, f64)> = Vec::new();
    for (element, pct) in elemental_mods {
        let added = (mode_base_damage + valence_base_damage) * pct / 100.0 * damage_multiplier;
        if elemental_types.contains(&element.as_str()) {
            if let Some((_, amount)) = ordered_primary
                .iter_mut()
                .find(|(kind, _)| kind == &element)
            {
                *amount += added;
            } else {
                ordered_primary.push((element, added));
            }
        } else {
            let previous = final_damage_types
                .get(&element)
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            final_damage_types.insert(element, json!(previous + added));
        }
    }
    innate.sort_by_key(|(kind, _)| {
        elemental_types
            .iter()
            .position(|candidate| *candidate == kind)
            .unwrap_or(elemental_types.len())
    });
    for (kind, amount) in innate {
        if let Some((_, prior_amount)) =
            ordered_primary.iter_mut().find(|(prior, _)| prior == &kind)
        {
            *prior_amount += amount;
        } else {
            ordered_primary.push((kind, amount));
        }
    }
    for pair in ordered_primary.chunks(2) {
        if pair.len() == 2 {
            let (first, first_amount) = &pair[0];
            let (second, second_amount) = &pair[1];
            if let Some(combined) = combine_primary_elements(first, second) {
                let previous = final_damage_types
                    .get(combined)
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                final_damage_types.insert(
                    combined.to_string(),
                    json!(previous + first_amount + second_amount),
                );
                continue;
            }
        }
        for (kind, amount) in pair {
            let previous = final_damage_types
                .get(kind)
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            final_damage_types.insert(kind.clone(), json!(previous + amount));
        }
    }
    let modified_total: f64 = final_damage_types.values().filter_map(Value::as_f64).sum();
    let enemy_matches: Vec<&Value> = enemy_catalog["enemies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|enemy| string_field(enemy, "lookupName") == enemy_name.to_lowercase())
        .collect();
    if enemy_matches.is_empty() {
        return Err(format!("no WARFRAME Wiki enemy named {enemy_name:?}"));
    }
    if enemy_matches.len() > 1 {
        let modules = enemy_matches
            .iter()
            .map(|enemy| string_field(enemy, "module"))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "enemy name {enemy_name:?} is ambiguous across modules: {modules}"
        ));
    }
    let enemy_record = enemy_matches[0];
    let target = scaled_enemy(enemy_record, normal_level, steel_path)?;
    let mod_label = bonuses
        .equipped
        .iter()
        .filter_map(|item| {
            Some(format!(
                "{} r{}",
                item["name"].as_str()?,
                item["rank"].as_u64()?
            ))
        })
        .collect::<Vec<_>>();
    let base_mode_name = if mod_label.is_empty() {
        let source_label = if weapon["curatedAttackModes"].is_array() {
            weapon["source"]
                .as_str()
                .unwrap_or("curated source base stats")
        } else {
            "Public Export base stats"
        };
        format!("{} ({source_label})", string_field(weapon, "name"))
    } else {
        format!(
            "{} ({})",
            string_field(weapon, "name"),
            mod_label.join(" + ")
        )
    };
    let mode_name = if attack_profile["isMelee"].as_bool() == Some(true)
        || selected_mode["isIncarnon"].as_bool() == Some(true)
        || selected_mode["id"]
            .as_str()
            .is_some_and(|id| id != "default")
    {
        format!(
            "{} · {}",
            base_mode_name,
            selected_mode["label"].as_str().unwrap_or("Combo hit")
        )
    } else {
        base_mode_name
    };
    let mut selected_mode_result = selected_mode.clone();
    selected_mode_result["slamCapacitorCharges"] = json!(slam_capacitor_charges);
    selected_mode_result["slamCapacitorDamageMultiplier"] = json!(slam_capacitor_multiplier);
    selected_mode_result["effectiveBaseDamage"] = json!(
        (mode_base_damage + valence_base_damage) * damage_multiplier * slam_capacitor_multiplier
    );
    selected_mode_result["valenceElement"] = valence_element
        .map(|value| json!(value))
        .unwrap_or(Value::Null);
    selected_mode_result["valenceBonusPct"] = json!(valence_bonus_pct);
    selected_mode_result["effectiveRadius"] = json!(
        selected_mode["radius"].as_f64().unwrap_or(0.0)
            + if is_arca_titron && is_slam {
                f64::from(slam_capacitor_charges) * 2.0
            } else {
                0.0
            }
    );
    selected_mode_result["heavyAttackComboMultiplier"] = json!(if is_heavy_attack {
        heavy_attack_combo_multiplier
    } else {
        1.0
    });
    let base_wind_up = selected_mode["windUp"].as_f64().unwrap_or(0.0);
    let effective_wind_up = if is_heavy_attack && !is_slam {
        base_wind_up / (1.0 + bonuses.heavy_attack_wind_up_speed_pct / 100.0)
    } else {
        0.0
    };
    selected_mode_result["windUp"] = json!(effective_wind_up);
    selected_mode_result["heavyAttackWindUpSpeedPct"] =
        json!(bonuses.heavy_attack_wind_up_speed_pct);
    selected_mode_result["forcedStatus"] = if is_arca_titron && is_slam {
        json!("Electricity")
    } else {
        Value::Null
    };
    let mode_crit_chance = selected_mode
        .get("criticalChance")
        .and_then(Value::as_f64)
        .unwrap_or_else(|| weapon["criticalChance"].as_f64().unwrap_or(0.0));
    let mode_crit_multiplier = selected_mode
        .get("criticalMultiplier")
        .and_then(Value::as_f64)
        .unwrap_or_else(|| weapon["criticalMultiplier"].as_f64().unwrap_or(1.0));
    let mode_status_chance = selected_mode
        .get("statusChance")
        .and_then(Value::as_f64)
        .unwrap_or_else(|| weapon["statusChance"].as_f64().unwrap_or(0.0));
    let mode_fire_rate = selected_mode
        .get("fireRate")
        .and_then(Value::as_f64)
        .unwrap_or_else(|| weapon["fireRate"].as_f64().unwrap_or(0.0));
    let mode_multishot = selected_mode
        .get("multishot")
        .and_then(Value::as_f64)
        .unwrap_or_else(|| weapon["multishot"].as_f64().unwrap_or(1.0));
    let mode_magazine = selected_mode
        .get("magazineSize")
        .and_then(Value::as_f64)
        .unwrap_or_else(|| weapon["magazineSize"].as_f64().unwrap_or(1.0));
    let mode_reload = selected_mode
        .get("reloadTime")
        .and_then(Value::as_f64)
        .unwrap_or_else(|| weapon["reloadTime"].as_f64().unwrap_or(0.0));
    let final_reload_time = reload_time_after_speed_bonus(mode_reload, bonuses.reload_speed_pct)?;
    let mut dot_element_damage_bonuses = serde_json::Map::new();
    for (element, pct) in &bonuses.ordered_element_pct {
        let prior = dot_element_damage_bonuses
            .get(element)
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        dot_element_damage_bonuses.insert(element.clone(), json!(prior + pct / 100.0));
    }
    let stats = json!({
        "mode_name": mode_name,
        "base_damage": modified_total,
        "moddedBaseDamage": (mode_base_damage + valence_base_damage) * damage_multiplier,
        "simulationSentientDamageBonus": bonuses.sentient_damage_pct / 100.0,
        "totalFinalDamage": modified_total,
        "finalDamageTypes": final_damage_types,
        "finalCritChance": mode_crit_chance * 100.0 * (1.0 + bonuses.critical_chance_pct / 100.0),
        "criticalChanceModFactor": 1.0 + bonuses.critical_chance_pct / 100.0,
        "baseCritMultiplier": mode_crit_multiplier,
        "relativeCritDamageBonus": bonuses.critical_damage_pct / 100.0,
        "finalCritMultiplier": mode_crit_multiplier
            * (1.0 + bonuses.critical_damage_pct / 100.0),
        "finalStatusChance": mode_status_chance * 100.0 * (1.0 + bonuses.status_chance_pct / 100.0),
        "statusChanceModFactor": 1.0 + bonuses.status_chance_pct / 100.0,
        "simulationStatusDurationMultiplier": (1.0 + bonuses.status_duration_pct / 100.0).max(0.0),
        "simulationPerProjectileStatusChance": mode_status_chance * 100.0 * (1.0 + bonuses.status_chance_pct / 100.0),
        "simulationStatusDamageBonus": bonuses.status_damage_pct / 100.0,
        "simulationDotElementDamageBonuses": dot_element_damage_bonuses,
        "finalFireRate": mode_fire_rate * (1.0 + bonuses.fire_rate_pct / 100.0),
        "heavyAttackWindUpSpeedPct": bonuses.heavy_attack_wind_up_speed_pct,
        "heavyAttackEfficiencyPct": bonuses.heavy_attack_efficiency_pct.min(90.0),
        "lifeStealOnHeavyAttackPct": bonuses.life_steal_on_heavy_attack_pct,
        "conditionOverloadPctPerStatusType": bonuses.condition_overload_pct_per_status_type,
        "baseFireRate": mode_fire_rate,
        "finalMultishot": mode_multishot * (1.0 + bonuses.multishot_pct / 100.0),
        "finalPunchThrough": selected_mode["punchThrough"].as_f64().unwrap_or(0.0)
            + bonuses.punch_through,
        "magazineSize": mode_magazine,
        "realMagazineSize": mode_magazine,
        "reloadTime": final_reload_time,
        "ammoConsumption": selected_mode["ammoCostPerAttack"]
            .as_f64()
            .unwrap_or_else(|| weapon["ammoCostPerAttack"].as_f64().unwrap_or(1.0))
    });
    let manifest: Value = if source_root.join("data/normalized/manifest.json").exists() {
        read_json_path(&source_root.join("data/normalized/manifest.json"))?
    } else {
        crate::database::source_manifest(source_root, "normalized")?
    };
    Ok(json!({
        "dataSource":"Digital Extremes WARFRAME Public Export",
        "dataManifest":manifest,
        "incarnonDataSource":attack_profile["incarnon"],
        "incarnonDataManifest":attack_profile["incarnonDataManifest"],
        "weapon":weapon,
        "equippedMods":bonuses.equipped,
        "attackProfile":selected_mode_result,
        "weaponStats":[stats],
        "enemyConfig":target["enemyConfig"],
        "enemyProfile":target["enemyProfile"],
        "enemyDataManifest":enemy_catalog["sourceManifest"],
        "simulationParams":{
            "maxTime":seconds,
            "selectedModeName":mode_name,
            "slamCapacitorCharges":slam_capacitor_charges,
            "slamCapacitorMultiplier":slam_capacitor_multiplier,
            "heavyAttackComboMultiplier":if is_heavy_attack { heavy_attack_combo_multiplier } else { 1.0 },
            "forcedStatus":if is_arca_titron && is_slam { json!("Electricity") } else { Value::Null }
        },
        "generateDebugLog":true
    }))
}

fn curve_multiplier(
    difference: f32,
    low_coefficient: f32,
    low_exponent: f32,
    high_coefficient: f32,
    high_exponent: f32,
) -> f32 {
    if difference <= 0.0 {
        return 1.0;
    }
    let f1 = 1.0f32 + low_coefficient * difference.powf(low_exponent);
    let f2 = 1.0f32 + high_coefficient * difference.powf(high_exponent);
    let t = ((difference - 70.0f32) / (80.0f32 - 70.0f32)).clamp(0.0, 1.0);
    let smooth = (t * t) * (3.0f32 - 2.0f32 * t);
    f1 + ((f2 - f1) * smooth)
}

fn health_formula(faction: &str) -> (f32, f32, f32, f32) {
    let f = faction.to_ascii_lowercase();
    if f.contains("infested") {
        (0.0225, 2.12, 16.0998, 0.72)
    } else if f.contains("corpus") || f.contains("zariman") {
        (0.015, 2.12, 13.4165, 0.55)
    } else if f.contains("orokin") || f.contains("corrupt") {
        (0.015, 2.1, 10.7332, 0.685)
    } else if f.contains("murmur")
        || f.contains("sentient")
        || f.contains("anarch")
        || f.contains("unaffiliated")
    {
        (0.015, 2.0, 10.7332, 0.5)
    } else if f.contains("techrot") {
        (0.02, 2.12, 15.0998, 0.7)
    } else {
        (0.015, 2.12, 10.7332, 0.72)
    }
}

fn shield_formula(faction: &str) -> (f32, f32, f32, f32) {
    let f = faction.to_ascii_lowercase();
    if f.contains("corpus") || f.contains("zariman") {
        (0.02, 1.76, 2.0, 0.76)
    } else if f.contains("orokin") || f.contains("corrupt") {
        (0.02, 1.75, 2.0, 0.75)
    } else if f.contains("techrot") {
        (0.02, 1.76, 3.5, 0.76)
    } else {
        (0.02, 1.75, 1.6, 0.75)
    }
}

fn scaled_enemy(enemy: &Value, normal_level: u32, steel_path: bool) -> Result<Value, String> {
    let base_faction = string_field(enemy, "faction");
    let faction_override = string_field(enemy, "factionDamageOverride");
    let damage_faction = if !faction_override.is_empty() && !faction_override.starts_with('/') {
        faction_override.clone()
    } else {
        base_faction.clone()
    };
    let base_level = enemy["baseLevel"].as_f64().unwrap_or(1.0) as f32;
    // The level entered in the builder is the enemy's displayed in-game level.
    // Steel Path increases health and shields, but no longer adds armor; adding
    // 100 here incorrectly pushed high-level Simulacrum targets to the armor cap.
    let actual_level = normal_level;
    let difference = (actual_level as f32 - base_level).max(0.0);
    let (hc, he, hh, hhe) = health_formula(&base_faction);
    let health_mult = curve_multiplier(difference, hc, he, hh, hhe);
    let (sc, se, sh, she) = shield_formula(&base_faction);
    let shield_mult = curve_multiplier(difference, sc, se, sh, she);
    let armor_mult = curve_multiplier(difference, 0.005, 1.75, 0.4, 0.75);
    let base_health = enemy["baseHealth"].as_f64().unwrap_or(0.0) as f32;
    let base_shields = enemy["baseShields"].as_f64().unwrap_or(0.0) as f32;
    let base_armor = enemy["baseArmor"].as_f64().unwrap_or(0.0) as f32;
    let base_overguard = enemy["baseOverguard"].as_f64().unwrap_or(0.0) as f32;
    let special_sp_bonus = if steel_path {
        enemy["steelPathHealthBonus"].as_f64().unwrap_or(0.0) as f32
    } else {
        0.0
    };
    let health = if steel_path && special_sp_bonus > 0.0 {
        (base_health + special_sp_bonus) * health_mult
    } else {
        base_health * health_mult * if steel_path { 2.5 } else { 1.0 }
    };
    let shields = base_shields * shield_mult * if steel_path { 2.5 } else { 1.0 };
    let armor = if base_armor > 0.0 {
        (base_armor * armor_mult).clamp(200.0, 2700.0)
    } else {
        0.0
    };
    let overguard = base_overguard;
    let profile = json!({
        "name": enemy["name"], "module": enemy["module"], "internalName": enemy["internalName"],
        "faction": base_faction, "damageFaction": damage_faction, "factionDamageOverride": faction_override,
        "baseLevel": base_level, "requestedEnemyLevel": normal_level,
        "level": actual_level, "steelPath": steel_path,
        "baseStats":{"health":base_health,"shields":base_shields,"armor":base_armor,"overguard":base_overguard},
        "scaledStats":{"health":health,"shields":shields,"armor":armor,"overguard":overguard},
        "source": enemy["source"]
    });
    Ok(json!({
        "enemyConfig":{"level":actual_level,"hp":health,"armor":armor,"shields":shields,"overguard":overguard,
            "faction":damage_faction,"headshotMultiplier":1,"damageResistance":1},
        "enemyProfile":profile
    }))
}

pub fn list_enemy_names(root: &Path) -> Result<Vec<String>, String> {
    list_enemy_names_from_catalog(&read_enemy_catalog(root)?)
}

pub fn list_enemy_names_db(db: &Path) -> Result<Vec<String>, String> {
    list_enemy_names_from_catalog(&crate::database::enemy_catalog(db)?)
}

fn list_enemy_names_from_catalog(catalog: &Value) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = catalog["enemies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|enemy| enemy["name"].as_str().map(str::to_string))
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    Ok(names)
}

pub fn list_weapon_names(root: &Path) -> Result<Vec<String>, String> {
    list_weapon_names_from_catalog(&read_catalog(root)?)
}

pub fn list_weapon_names_db(db: &Path) -> Result<Vec<String>, String> {
    list_weapon_names_from_catalog(&crate::database::catalog(db)?)
}

fn list_weapon_names_from_catalog(catalog: &Value) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = catalog["weapons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| w.get("name").and_then(Value::as_str).map(str::to_string))
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    Ok(names)
}

pub fn list_weapon_names_for_slot(root: &Path, slot: u64) -> Result<Vec<String>, String> {
    list_weapon_names_for_slot_from_catalog(&read_catalog(root)?, slot)
}

pub fn list_weapon_names_for_slot_db(db: &Path, slot: u64) -> Result<Vec<String>, String> {
    list_weapon_names_for_slot_from_catalog(&crate::database::catalog(db)?, slot)
}

fn list_weapon_names_for_slot_from_catalog(
    catalog: &Value,
    slot: u64,
) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = catalog["weapons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|weapon| weapon["slot"].as_u64() == Some(slot))
        .filter_map(|weapon| weapon["name"].as_str().map(str::to_string))
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    Ok(names)
}

pub fn list_warframe_names(root: &Path) -> Result<Vec<String>, String> {
    list_warframe_names_from_catalog(&read_catalog(root)?)
}

pub fn list_warframe_names_db(db: &Path) -> Result<Vec<String>, String> {
    list_warframe_names_from_catalog(&crate::database::catalog(db)?)
}

fn list_warframe_names_from_catalog(catalog: &Value) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = catalog["warframes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|frame| frame["name"].as_str().map(str::to_string))
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    Ok(names)
}

pub fn list_warframe_abilities(root: &Path) -> Result<Value, String> {
    list_warframe_abilities_from_catalog(&read_catalog(root)?)
}

pub fn list_warframe_abilities_db(db: &Path) -> Result<Value, String> {
    list_warframe_abilities_from_catalog(&crate::database::catalog(db)?)
}

pub fn focus_catalog_db(db: &Path) -> Result<Value, String> {
    crate::database::focus_catalog(db)
}

/// Legacy fallback for rank-30 Warframe stats when the selected artifact is
/// schema v1–v4. Newer artifacts carry these values in `warframe_stats`.
pub fn list_warframe_stats(root: &Path) -> Result<Value, String> {
    let export = read_json_path(&root.join("data/public-export/ExportWarframes_en.json"))?;
    let mut stats = serde_json::Map::new();
    for frame in export["ExportWarframes"].as_array().into_iter().flatten() {
        if frame["productCategory"].as_str() != Some("Suits")
            || frame["codexSecret"].as_bool().unwrap_or(false)
        {
            continue;
        }
        let Some(name) = frame["name"].as_str() else {
            continue;
        };
        stats.insert(
            name.to_string(),
            json!({
                "health": frame["health"],
                "shield": frame["shield"],
                "armor": frame["armor"],
                "energy": frame["power"],
                "sprintSpeed": frame["sprintSpeed"],
            }),
        );
    }
    Ok(Value::Object(stats))
}

/// Read Warframe base stats from the selected versioned game-data artifact.
pub fn list_warframe_stats_db(db: &Path) -> Result<Value, String> {
    crate::database::warframe_stats_catalog(db)
}

fn list_warframe_abilities_from_catalog(catalog: &Value) -> Result<Value, String> {
    let mut abilities = serde_json::Map::new();
    for frame in catalog["warframes"].as_array().into_iter().flatten() {
        let Some(name) = frame["name"].as_str() else {
            continue;
        };
        if let Some(frame_abilities) = frame["abilities"].as_array() {
            abilities.insert(name.to_string(), Value::Array(frame_abilities.clone()));
        }
    }
    Ok(Value::Object(abilities))
}

pub fn list_companion_names(root: &Path) -> Result<Vec<String>, String> {
    list_companion_names_from_catalog(&read_catalog(root)?)
}

pub fn list_companion_names_db(db: &Path) -> Result<Vec<String>, String> {
    list_companion_names_from_catalog(&crate::database::catalog(db)?)
}

pub fn list_companion_weapon_names_db(db: &Path) -> Result<Vec<String>, String> {
    let catalog = crate::database::catalog(db)?;
    let mut names: Vec<String> = catalog["weapons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|weapon| weapon["category"].as_str() == Some("SentinelWeapons"))
        .filter_map(|weapon| weapon["name"].as_str().map(str::to_string))
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    Ok(names)
}

fn list_companion_names_from_catalog(catalog: &Value) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = catalog["companions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|companion| companion["name"].as_str().map(str::to_string))
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    Ok(names)
}

fn append_attack_mode(
    modes: &mut Vec<Value>,
    weapon: &Value,
    id: &str,
    label: &str,
    field: &str,
    radius_field: Option<&str>,
    wind_up: bool,
) {
    if let Some(damage) = weapon[field].as_f64().filter(|value| *value > 0.0) {
        modes.push(json!({
            "id": id,
            "label": label,
            "baseDamage": damage,
            "radius": radius_field.and_then(|key| weapon[key].as_f64()).unwrap_or(0.0),
            "windUp": if wind_up { float_field(weapon, "windUp", 0.0) } else { 0.0 },
            "isSlam": id == "slam" || id == "slam_radial" || id == "heavy_slam" || id == "heavy_slam_radial",
            "isHeavyAttack": id == "heavy" || id == "heavy_slam" || id == "heavy_slam_radial",
        }));
    }
}

/// Return data-backed attack choices for a weapon. Melee values come from the
/// same Public Export weapon record used to build its damage profile.
pub fn weapon_attack_profile(root: &Path, weapon_name: &str) -> Result<Value, String> {
    weapon_attack_profile_from_catalog(
        &read_catalog(root)?,
        &read_incarnon_catalog(root)?,
        &read_incarnon_manifest(root)?,
        weapon_name,
    )
}

pub fn weapon_attack_profile_db(db: &Path, weapon_name: &str) -> Result<Value, String> {
    weapon_attack_profile_from_catalog(
        &crate::database::catalog(db)?,
        &crate::database::incarnon_catalog(db)?,
        &crate::database::source_manifest(db, "incarnon_wiki")?,
        weapon_name,
    )
}

fn weapon_attack_profile_from_catalog(
    catalog: &Value,
    incarnon_catalog: &Value,
    incarnon_manifest: &Value,
    weapon_name: &str,
) -> Result<Value, String> {
    let matches = catalog["weapons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| string_field(item, "lookupName") == weapon_name.to_lowercase())
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err(format!("weapon {weapon_name:?} is missing or ambiguous"));
    }
    let weapon = matches[0];
    let is_melee = weapon["slot"].as_u64() == Some(5)
        || exalted_weapon_mod_family(weapon).is_some_and(|(slot, _)| slot == 5);
    let mut modes = Vec::new();
    let base_damage = float_field(weapon, "baseDamageTotal", 0.0);
    if is_melee {
        modes.push(json!({ "id":"combo", "label":"Combo hit", "baseDamage":base_damage, "radius":0, "windUp":0, "isSlam":false, "isHeavyAttack":false }));
        append_attack_mode(
            &mut modes,
            weapon,
            "slide",
            "Slide attack",
            "slideAttack",
            None,
            false,
        );
        append_attack_mode(
            &mut modes,
            weapon,
            "slam_radial",
            "Slam attack (radial)",
            "slamRadialDamage",
            Some("slamRadius"),
            false,
        );
        append_attack_mode(
            &mut modes,
            weapon,
            "heavy",
            "Heavy attack",
            "heavyAttackDamage",
            None,
            true,
        );
        append_attack_mode(
            &mut modes,
            weapon,
            "heavy_slam_radial",
            "Heavy slam (radial)",
            "heavySlamRadialDamage",
            Some("heavySlamRadius"),
            true,
        );
    } else {
        modes.push(json!({ "id":"default", "label":"Direct hit", "baseDamage":base_damage, "radius":0, "windUp":0, "isSlam":false, "isHeavyAttack":false }));
    }
    // Curated sources can provide explicit mode profiles when Public Export
    // omits the weapon or it has attacks unlike a standard direct-hit profile.
    if let Some(curated_modes) = weapon["curatedAttackModes"].as_array() {
        if !curated_modes.is_empty() {
            modes = curated_modes.clone();
        }
    }
    let incarnon_profile = incarnon_catalog["profiles"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|profile| string_field(profile, "lookupName") == weapon_name.to_lowercase());
    let incarnon_data_manifest = if incarnon_profile.is_some() {
        incarnon_manifest.clone()
    } else {
        Value::Null
    };
    if let Some(profile) = incarnon_profile {
        if let Some(incarnon_modes) = profile["modes"].as_array() {
            modes.extend(incarnon_modes.iter().map(|mode| {
                json!({
                    "id": mode["id"],
                    "label": mode["label"],
                    "baseDamage": mode["baseDamage"],
                    "damageByType": mode["damageByType"],
                    "criticalChance": mode["criticalChance"],
                    "criticalMultiplier": mode["criticalMultiplier"],
                    "statusChance": mode["statusChance"],
                    "fireRate": mode["fireRate"],
                    "multishot": mode["multishot"],
                    "magazineSize": mode["magazineSize"],
                    "reloadTime": mode["reloadTime"],
                    "radius": mode["radius"],
                    "shotType": mode["shotType"],
                    "punchThrough": mode["punchThrough"],
                    "falloff": mode["falloff"],
                    "forcedProcs": mode["forcedProcs"],
                    "attackParentIndex": mode["attackParentIndex"],
                    "isArea": mode["isArea"],
                    "isSlam": false,
                    "isHeavyAttack": false,
                    "isIncarnon": true
                })
            }));
        }
    }
    let weapon_is_continuous_beam = weapon["isContinuousBeam"].as_bool().unwrap_or(false);
    let beam_ramp_start_factor = match string_field(weapon, "name").to_ascii_lowercase().as_str() {
        "convectrix" => 0.6,
        "phage" => 0.7,
        "embolist" | "glaxion vandal" => 0.3,
        _ => 0.2,
    };
    for mode in &mut modes {
        let is_continuous_beam = mode["isContinuousBeam"]
            .as_bool()
            .unwrap_or(weapon_is_continuous_beam);
        mode["isContinuousBeam"] = json!(is_continuous_beam);
        if is_continuous_beam {
            mode["beamRampStartFactor"] = json!(beam_ramp_start_factor);
        }
    }
    let is_arca_titron = string_field(weapon, "lookupName") == "arca titron";
    if is_arca_titron {
        for mode in &mut modes {
            if mode["isSlam"].as_bool() == Some(true) {
                mode["forcedProcs"] = if mode["id"].as_str() == Some("heavy_slam_radial") {
                    json!(["Electricity", "Lifted"])
                } else {
                    json!(["Impact", "Electricity"])
                };
            }
        }
    }
    Ok(json!({
        "name": weapon["name"],
        "isMelee": is_melee,
        "weaponCategory": weapon["category"],
        "weaponClass": weapon["weaponClass"],
        "weaponUniqueName": weapon["uniqueName"],
        "adversary": adversary_variant_info(&string_field(weapon, "name")),
        "incarnon": incarnon_profile.map(|profile| json!({
            "adapterName": profile["adapterName"],
            "requiresAdapter": profile["requiresAdapter"],
            "naturalIncarnon": profile["naturalIncarnon"],
            "source": incarnon_catalog["source"],
            "evolutions": profile["evolutions"],
            "evolutionOptions": profile["evolutionOptions"],
            "notes": profile["notes"],
            "hasFormModes": profile["modes"].as_array().is_some_and(|modes| !modes.is_empty()),
            "sourceUrls": incarnon_catalog["sourceUrls"]
        })),
        "incarnonDataManifest": incarnon_data_manifest,
        "attackModes": modes,
        "slamCapacitor": if is_arca_titron { json!({
            "maxCharges":5,
            "damageBonusPerCharge":250,
            "rangeBonusPerCharge":2,
            "forcedStatus":"Electricity"
        }) } else { Value::Null },
        "range": weapon["range"],
        "followThrough": weapon["followThrough"],
        "comboDuration": weapon["comboDuration"],
        "baseDamageTotal": weapon["baseDamageTotal"],
        "baseDamageByType": weapon["baseDamageByType"],
        "criticalChance": weapon["criticalChance"],
        "criticalMultiplier": weapon["criticalMultiplier"],
        "statusChance": weapon["statusChance"],
        "fireRate": weapon["fireRate"],
        "magazineSize": weapon["magazineSize"],
        "reloadTime": weapon["reloadTime"],
        "multishot": weapon["multishot"],
        "accuracy": weapon["accuracy"],
    }))
}

pub fn root_from_executable() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentinel_weapons_use_their_compatible_primary_mod_families() {
        let vulklok = json!({"category":"SentinelWeapons", "slot":1, "name":"Vulklok", "uniqueName":"/Lotus/Types/Sentinels/SentinelWeapons/SentElecRailgun"});
        let rifle_mod = json!({"type":"PRIMARY", "compatibility":"Rifle"});
        let shotgun_mod = json!({"type":"PRIMARY", "compatibility":"Shotgun"});
        assert!(mod_fits_weapon(&vulklok, &rifle_mod));
        assert!(!mod_fits_weapon(&vulklok, &shotgun_mod));

        let sweeper = json!({"category":"SentinelWeapons", "slot":1, "name":"Sweeper Prime", "uniqueName":"/Lotus/Types/Sentinels/SentinelWeapons/PrimeSentShotgun"});
        assert!(!mod_fits_weapon(&sweeper, &rifle_mod));
        assert!(mod_fits_weapon(&sweeper, &shotgun_mod));
    }

    #[test]
    fn fast_hands_reload_speed_updates_reload_time() {
        let mut bonuses = ModBonuses::default();
        add_mod_effect(&mut bonuses, "+30% Reload Speed", 1.0).unwrap();

        assert_eq!(bonuses.reload_speed_pct, 30.0);
        assert!(
            (reload_time_after_speed_bonus(2.0, bonuses.reload_speed_pct).unwrap() - 1.5384615385)
                .abs()
                < 1e-9
        );
    }

    #[test]
    fn reload_speed_cannot_reduce_reload_time_below_zero() {
        assert!(reload_time_after_speed_bonus(2.0, -100.0).is_err());
    }

    #[test]
    fn punch_through_is_parsed_as_a_flat_weapon_stat() {
        let mut bonuses = ModBonuses::default();
        add_mod_effect(&mut bonuses, "+55% Fire Rate (x2 for Bows)", 1.0).unwrap();
        add_mod_effect(&mut bonuses, "+2.2 Punch Through", 1.0).unwrap();

        assert_eq!(bonuses.fire_rate_pct, 55.0);
        assert_eq!(bonuses.punch_through, 2.2);
    }

    #[test]
    fn condition_overload_is_recognized_as_a_target_status_conditional() {
        let line = "+80% Melee Damage per Status Type affecting the target";
        assert!(is_conditional_mod_effect(line));
        assert_eq!(
            condition_overload_effect(line),
            Some(json!({
                "trigger":"Target Status Types",
                "stat":"Melee Damage",
                "kind":"conditionOverloadPctPerStatusType",
                "valuePct":80.0
            }))
        );
        assert_eq!(
            condition_overload_effect("+80% Damage per Status Type affecting the target"),
            Some(json!({
                "trigger":"Target Status Types",
                "stat":"Melee Damage",
                "kind":"conditionOverloadPctPerStatusType",
                "valuePct":80.0
            }))
        );
        assert!(is_conditional_mod_effect(
            "+80% Damage per Status Type affecting the target"
        ));
    }

    #[test]
    fn status_duration_mods_are_passed_to_the_simulator() {
        let mut bonuses = ModBonuses::default();
        add_mod_effect(&mut bonuses, "+90% Status Duration", 1.0).unwrap();
        add_mod_effect(&mut bonuses, "+25% Status Duration", 1.0).unwrap();

        assert_eq!(bonuses.status_duration_pct, 115.0);
    }

    #[test]
    fn sacrificial_set_enhances_each_mods_bonus_and_full_sentient_multiplier() {
        let mut bonuses = ModBonuses::default();
        add_mod_effect(&mut bonuses, "+110% Melee Damage", 1.25).unwrap();
        add_mod_effect(&mut bonuses, "x1.33 Damage to Sentients", 1.25).unwrap();
        add_mod_effect(
            &mut bonuses,
            "+220% Critical Chance (x2 for Heavy Attacks)",
            1.25,
        )
        .unwrap();
        add_mod_effect(&mut bonuses, "x1.33 Damage to Sentients", 1.25).unwrap();

        assert_eq!(bonuses.damage_pct, 137.5);
        assert_eq!(bonuses.critical_chance_pct, 275.0);
        assert!((bonuses.sentient_damage_pct - 132.5).abs() < 1e-9);
    }
}
