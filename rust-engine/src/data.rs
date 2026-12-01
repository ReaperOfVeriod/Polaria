use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

const INDEX_URL: &str = "https://origin.warframe.com/PublicExport/index_en.txt.lzma";
const SELECTED: &[&str] = &[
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
        .header("User-Agent", "native-warframe-sim/0.1")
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

pub fn update_public_export(root: &Path) -> Result<Value, String> {
    let out = root.join("data/public-export");
    fs::create_dir_all(&out).map_err(|e| format!("create {}: {e}", out.display()))?;

    let compressed = read_http(INDEX_URL)?;
    let mut index_bytes = Vec::new();
    lzma_rs::lzma_decompress(&mut Cursor::new(&compressed), &mut index_bytes)
        .map_err(|e| format!("decompress Public Export index: {e}"))?;
    let index = String::from_utf8(index_bytes)
        .map_err(|e| format!("Public Export index is not UTF-8: {e}"))?;
    write_atomic(&out.join("index_en.txt.lzma"), &compressed)?;
    write_atomic(&out.join("index_en.txt"), index.as_bytes())?;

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
        write_atomic(&out.join(logical_name), &bytes)?;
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
    write_atomic(&out.join("manifest.json"), &bytes)?;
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
fn normalize_mod(item: &Value) -> Value {
    let ranks = item
        .get("levelStats")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let rank_stats: Vec<Value> = ranks
        .iter()
        .map(|rank| rank.get("stats").cloned().unwrap_or(json!([])))
        .collect();
    json!({
        "name": string_field(item, "name"),
        "lookupName": string_field(item, "name").to_lowercase(),
        "uniqueName": string_field(item, "uniqueName"),
        "codexSecret": item.get("codexSecret").and_then(Value::as_bool).unwrap_or(false),
        "compatibility": item.get("compatName"),
        "type": item.get("type"),
        "polarity": item.get("polarity"),
        "baseDrain": item.get("baseDrain"),
        "fusionLimit": item.get("fusionLimit"),
        "rankStats": rank_stats,
        "description": item.get("description").cloned().unwrap_or(json!([])),
        "source": "ExportUpgrades_en.json"
    })
}

pub fn normalize_public_export(root: &Path) -> Result<Value, String> {
    let upstream = root.join("data/public-export");
    let out = root.join("data/normalized");
    fs::create_dir_all(&out).map_err(|e| format!("create {}: {e}", out.display()))?;
    let weapons_raw: Value = serde_json::from_slice(
        &fs::read(upstream.join("ExportWeapons_en.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mods_raw: Value = serde_json::from_slice(
        &fs::read(upstream.join("ExportUpgrades_en.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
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
        .map(normalize_weapon)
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
        .map(normalize_mod)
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
    write_atomic(&out.join("catalog.json"), &catalog_bytes)?;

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
    write_atomic(&out.join("enemies.json"), &enemy_bytes)?;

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
        &out.join("manifest.json"),
        &serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
    )?;
    Ok(manifest)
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
    fs::create_dir_all(&out).map_err(|e| format!("create {}: {e}", out.display()))?;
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
        write_atomic(&out.join(&filename), &bytes)?;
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
        &out.join("enemies.json"),
        &serde_json::to_vec_pretty(&json!({"sourceManifest":manifest,"enemies":records}))
            .map_err(|e| e.to_string())?,
    )?;
    write_atomic(
        &out.join("manifest.json"),
        &serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
    )?;
    Ok(manifest)
}

#[derive(Default)]
struct ModBonuses {
    damage_pct: f64,
    critical_chance_pct: f64,
    critical_damage_pct: f64,
    status_chance_pct: f64,
    multishot_pct: f64,
    fire_rate_pct: f64,
    element_pct: HashMap<String, f64>,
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
    if slot != expected_slot {
        return false;
    }
    let compatibility = string_field(item, "compatibility").to_ascii_lowercase();
    let unique_name = string_field(weapon, "uniqueName").to_ascii_lowercase();
    let weapon_name = string_field(weapon, "name").to_ascii_lowercase();
    match compatibility.as_str() {
        "any" | "primary" | "secondary" | "melee" => true,
        "rifle" => unique_name.contains("/rifle/"),
        "pistol" => unique_name.contains("/pistol/") || unique_name.contains("/pistols/"),
        "shotgun" => unique_name.contains("/shotgun/"),
        "bow" => unique_name.contains("/bow/") || weapon_name.contains(" bow"),
        "sniper" => unique_name.contains("/sniperrifle/") || unique_name.contains("/sniper/"),
        _ => compatibility == weapon_name,
    }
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
    let catalog: Value = serde_json::from_slice(
        &fs::read(root.join("data/normalized/catalog.json"))
            .map_err(|e| format!("catalog unavailable; run update-data first: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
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
        .filter(|m| !m["codexSecret"].as_bool().unwrap_or(false) && mod_fits_weapon(weapon, m))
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
                && !item["codexSecret"].as_bool().unwrap_or(false)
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

fn add_mod_effect(bonuses: &mut ModBonuses, stat: &str) -> Result<(), String> {
    let (pct, label) = parse_percent_effect(stat)?;
    match label.to_ascii_lowercase().as_str() {
        "damage" | "melee damage" => bonuses.damage_pct += pct,
        "critical chance" => bonuses.critical_chance_pct += pct,
        "critical damage" => bonuses.critical_damage_pct += pct,
        "status chance" => bonuses.status_chance_pct += pct,
        "multishot" => bonuses.multishot_pct += pct,
        "fire rate" | "melee attack speed" => bonuses.fire_rate_pct += pct,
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
                *bonuses
                    .element_pct
                    .entry((*element).to_string())
                    .or_default() += pct;
            } else {
                return Err(format!(
                    "mod stat {stat:?} is not supported yet; supported: Damage, Critical Chance, Critical Damage, Status Chance, Multishot, Fire Rate, and one elemental damage type"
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
            add_mod_effect(&mut bonuses, stat)
                .map_err(|error| format!("{name} rank {rank}: {error}"))?;
        }
        bonuses.equipped.push(json!({
            "name":string_field(item,"name"), "rank":rank,
            "uniqueName":unique_name, "effects":effects
        }));
    }
    if bonuses.element_pct.len() > 1 {
        return Err(
            "combined elemental mods are not supported yet; equip one elemental damage type".into(),
        );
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
    let catalog_path = root.join("data/normalized/catalog.json");
    let catalog: Value = serde_json::from_slice(
        &fs::read(&catalog_path)
            .map_err(|e| format!("catalog unavailable; run update-data first: {e}"))?,
    )
    .map_err(|e| format!("parse catalog: {e}"))?;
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
    let attack_profile = weapon_attack_profile(root, weapon_name)?;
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
    } else if let Some(base_types) = weapon["baseDamageByType"].as_object() {
        for (kind, amount) in base_types {
            final_damage_types.insert(
                kind.clone(),
                json!(amount.as_f64().unwrap_or(0.0) * damage_multiplier * attack_scale),
            );
        }
    }
    for (element, pct) in &bonuses.element_pct {
        let added = base_damage * pct / 100.0 * damage_multiplier * attack_scale;
        let previous = final_damage_types
            .get(element)
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        final_damage_types.insert(element.clone(), json!(previous + added));
    }
    let modified_total: f64 = final_damage_types.values().filter_map(Value::as_f64).sum();
    let enemy_path = root.join("data/normalized/enemies.json");
    let enemy_catalog: Value = serde_json::from_slice(
        &fs::read(&enemy_path)
            .map_err(|e| format!("enemy catalog unavailable; run update-data first: {e}"))?,
    )
    .map_err(|e| format!("parse enemy catalog: {e}"))?;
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
        format!(
            "{} (Public Export base stats)",
            string_field(weapon, "name")
        )
    } else {
        format!(
            "{} ({})",
            string_field(weapon, "name"),
            mod_label.join(" + ")
        )
    };
    let mode_name = if attack_profile["isMelee"].as_bool() == Some(true) {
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
    selected_mode_result["effectiveBaseDamage"] =
        json!(mode_base_damage * damage_multiplier * slam_capacitor_multiplier);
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
    selected_mode_result["forcedStatus"] = if is_arca_titron && is_slam {
        json!("Electricity")
    } else {
        Value::Null
    };
    let stats = json!({
        "mode_name": mode_name,
        "base_damage": modified_total,
        "moddedBaseDamage": base_damage * damage_multiplier * attack_scale,
        "totalFinalDamage": modified_total,
        "finalDamageTypes": final_damage_types,
        "finalCritChance": weapon["criticalChance"].as_f64().unwrap_or(0.0) * 100.0 * (1.0 + bonuses.critical_chance_pct / 100.0),
        "baseCritMultiplier": weapon["criticalMultiplier"],
        "relativeCritDamageBonus": bonuses.critical_damage_pct / 100.0,
        "finalCritMultiplier": weapon["criticalMultiplier"].as_f64().unwrap_or(1.0)
            * (1.0 + bonuses.critical_damage_pct / 100.0),
        "finalStatusChance": weapon["statusChance"].as_f64().unwrap_or(0.0) * 100.0 * (1.0 + bonuses.status_chance_pct / 100.0),
        "simulationPerProjectileStatusChance": weapon["statusChance"].as_f64().unwrap_or(0.0) * 100.0 * (1.0 + bonuses.status_chance_pct / 100.0),
        "finalFireRate": weapon["fireRate"].as_f64().unwrap_or(0.0) * (1.0 + bonuses.fire_rate_pct / 100.0),
        "baseFireRate": weapon["fireRate"],
        "finalMultishot": weapon["multishot"].as_f64().unwrap_or(1.0) * (1.0 + bonuses.multishot_pct / 100.0),
        "magazineSize": weapon["magazineSize"].as_f64().unwrap_or(1.0),
        "realMagazineSize": weapon["magazineSize"].as_f64().unwrap_or(1.0),
        "reloadTime": weapon["reloadTime"].as_f64().unwrap_or(0.0),
        "ammoConsumption": 1
    });
    let manifest: Value = serde_json::from_slice(
        &fs::read(root.join("data/normalized/manifest.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(json!({
        "dataSource":"Digital Extremes WARFRAME Public Export",
        "dataManifest":manifest,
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
    let faction = string_field(enemy, "faction");
    let base_level = enemy["baseLevel"].as_f64().unwrap_or(1.0) as f32;
    let actual_level = normal_level.saturating_add(if steel_path { 100 } else { 0 });
    let difference = (actual_level as f32 - base_level).max(0.0);
    let (hc, he, hh, hhe) = health_formula(&faction);
    let health_mult = curve_multiplier(difference, hc, he, hh, hhe);
    let (sc, se, sh, she) = shield_formula(&faction);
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
        "faction": faction, "baseLevel": base_level, "requestedNormalPathLevel": normal_level,
        "level": actual_level, "steelPath": steel_path,
        "baseStats":{"health":base_health,"shields":base_shields,"armor":base_armor,"overguard":base_overguard},
        "scaledStats":{"health":health,"shields":shields,"armor":armor,"overguard":overguard},
        "source": enemy["source"]
    });
    Ok(json!({
        "enemyConfig":{"level":actual_level,"hp":health,"armor":armor,"shields":shields,"overguard":overguard,
            "faction":faction,"headshotMultiplier":1,"damageResistance":1},
        "enemyProfile":profile
    }))
}

pub fn list_enemy_names(root: &Path) -> Result<Vec<String>, String> {
    let catalog: Value = serde_json::from_slice(
        &fs::read(root.join("data/normalized/enemies.json"))
            .map_err(|e| format!("run update-data first: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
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
    let catalog_path = root.join("data/normalized/catalog.json");
    let catalog: Value = serde_json::from_slice(
        &fs::read(catalog_path).map_err(|e| format!("run update-data first: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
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
    let catalog: Value = serde_json::from_slice(
        &fs::read(root.join("data/normalized/catalog.json"))
            .map_err(|e| format!("run update-data first: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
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
    let catalog: Value = serde_json::from_slice(
        &fs::read(root.join("data/normalized/catalog.json"))
            .map_err(|e| format!("run update-data first: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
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

pub fn list_companion_names(root: &Path) -> Result<Vec<String>, String> {
    let catalog: Value = serde_json::from_slice(
        &fs::read(root.join("data/normalized/catalog.json"))
            .map_err(|e| format!("run update-data first: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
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
    let catalog: Value = serde_json::from_slice(
        &fs::read(root.join("data/normalized/catalog.json"))
            .map_err(|e| format!("catalog unavailable; run normalize-cached first: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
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
    let is_melee = weapon["slot"].as_u64() == Some(5);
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
    }))
}

pub fn root_from_executable() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}
