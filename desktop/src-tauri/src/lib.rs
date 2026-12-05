use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use tauri::{Manager, State};

struct AppState {
    game_database_path: PathBuf,
    user_database_path: PathBuf,
    game_data_root: PathBuf,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InitialData {
    weapons: Vec<String>,
    primary_weapons: Vec<String>,
    secondary_weapons: Vec<String>,
    melee_weapons: Vec<String>,
    enemies: Vec<String>,
    warframes: Vec<String>,
    warframe_abilities: Value,
    focus_catalog: Value,
    warframe_stats: Value,
    companions: Vec<String>,
    companion_weapons: Vec<String>,
    indexed_records: u64,
}

fn warframe_stats_for_database(
    db: &std::path::Path,
    legacy_root: &std::path::Path,
) -> Result<Value, String> {
    let status = polaria_engine::database::status(db)?;
    if status.schema_version >= 5 {
        polaria_engine::data::list_warframe_stats_db(db)
    } else {
        // Keep schema v1–v4 artifacts readable while the app migrates to the
        // schema-v5 release that bundles these stats alongside frame records.
        polaria_engine::data::list_warframe_stats(legacy_root)
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModChoice {
    name: String,
    image_url: String,
    rarity: String,
    polarity: String,
    base_drain: i32,
    max_rank: u32,
    kind: String,
    is_utility: bool,
    rank_stats: Vec<Vec<String>>,
    compatibility: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModPick {
    name: String,
    rank: u32,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BuildRequest {
    weapon: String,
    enemy: String,
    level: u32,
    steel_path: bool,
    mods: Vec<ModPick>,
    hit_zone: String,
    crit_mode: String,
    #[serde(default)]
    target_primed: bool,
    #[serde(default)]
    target_status_types: Vec<String>,
    #[serde(default)]
    developer_trace: bool,
    #[serde(default)]
    incarnon_adapter_installed: bool,
    #[serde(default)]
    valence_element: Option<String>,
    #[serde(default)]
    valence_bonus_pct: f64,
    headshot_multiplier: f64,
    samples: usize,
    #[serde(default = "default_simulation_seconds")]
    simulation_seconds: f64,
    #[serde(default = "default_target_count")]
    target_count: u32,
    attack_mode: String,
    slam_capacitor_charges: u8,
    heavy_attack_combo_multiplier: f64,
    loadout_bonuses: Vec<LoadoutBonus>,
    enemy_armor_reduction_pct: f64,
    loadout_context: Value,
}

fn default_simulation_seconds() -> f64 {
    10.0
}

fn default_target_count() -> u32 {
    1
}

fn select_game_database_path(
    explicit: Option<PathBuf>,
    configured_data_dir: Option<PathBuf>,
    development_release: Option<PathBuf>,
    bundled_release: Option<PathBuf>,
    development_legacy: Option<PathBuf>,
    legacy_user_database: Option<PathBuf>,
    fallback: PathBuf,
) -> PathBuf {
    explicit
        .or(configured_data_dir)
        .or_else(|| {
            [
                development_release,
                bundled_release,
                development_legacy,
                legacy_user_database,
            ]
            .into_iter()
            .flatten()
            .find(|path| path.is_file())
        })
        .unwrap_or(fallback)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoadoutBonus {
    source: String,
    kind: String,
    value: f64,
    element: Option<String>,
    chance: Option<f64>,
}

fn valence_for_case(element: Option<&str>, bonus_pct: f64) -> (Option<&str>, f64) {
    match element {
        Some(element) => (Some(element), bonus_pct),
        None => (None, 0.0),
    }
}

#[tauri::command]
fn initial_data(state: State<'_, AppState>) -> Result<InitialData, String> {
    let db = &state.game_database_path;
    let database_status = polaria_engine::database::status(db)?;
    let warframe_stats = warframe_stats_for_database(db, &state.game_data_root)?;
    let weapons = polaria_engine::data::list_weapon_names_db(db)?;
    let enemies = polaria_engine::data::list_enemy_names_db(db)?;
    Ok(InitialData {
        weapons,
        primary_weapons: polaria_engine::data::list_weapon_names_for_slot_db(db, 1)?,
        secondary_weapons: polaria_engine::data::list_weapon_names_for_slot_db(db, 0)?,
        melee_weapons: polaria_engine::data::list_weapon_names_for_slot_db(db, 5)?,
        enemies,
        warframes: polaria_engine::data::list_warframe_names_db(db)?,
        warframe_abilities: polaria_engine::data::list_warframe_abilities_db(db)?,
        focus_catalog: polaria_engine::data::focus_catalog_db(db)?,
        warframe_stats,
        companions: polaria_engine::data::list_companion_names_db(db)?,
        companion_weapons: polaria_engine::data::list_companion_weapon_names_db(db)?,
        indexed_records: database_status.entity_count,
    })
}

#[tauri::command]
fn saved_loadouts(
    state: State<'_, AppState>,
) -> Result<Vec<polaria_engine::database::SavedBuildSummary>, String> {
    polaria_engine::database::list_saved_builds(&state.user_database_path)
}

#[tauri::command]
fn save_loadout(state: State<'_, AppState>, name: String, loadout: Value) -> Result<(), String> {
    polaria_engine::database::save_build(&state.user_database_path, &name, &loadout)
}

#[tauri::command]
fn load_loadout(state: State<'_, AppState>, name: String) -> Result<Value, String> {
    polaria_engine::database::load_build(&state.user_database_path, &name)
}

#[tauri::command]
fn delete_loadout(state: State<'_, AppState>, name: String) -> Result<bool, String> {
    polaria_engine::database::delete_build(&state.user_database_path, &name)
}

#[tauri::command]
fn search_game_data(
    query: String,
    category: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<polaria_engine::database::SearchHit>, String> {
    polaria_engine::database::search(&state.game_database_path, &query, category.as_deref(), 30)
}

#[tauri::command]
fn riven_stat_options(state: State<'_, AppState>) -> Result<Vec<Value>, String> {
    polaria_engine::database::riven_stats(&state.game_database_path)
}

fn to_mod_choices(mods: Vec<Value>) -> Vec<ModChoice> {
    mods.into_iter()
        .filter_map(|m| {
            let name = m["name"].as_str()?;
            let kind = m["type"].as_str().unwrap_or("");
            let fusion = m["fusionLimit"].as_u64().unwrap_or(0) as u32;
            Some(ModChoice {
                name: name.into(),
                image_url: m["imageUrl"].as_str().unwrap_or("").into(),
                rarity: m["rarity"].as_str().unwrap_or("").into(),
                polarity: m["polarity"].as_str().unwrap_or("").into(),
                base_drain: m["baseDrain"].as_i64().unwrap_or(0) as i32,
                max_rank: fusion,
                kind: kind.into(),
                is_utility: m["isUtility"].as_bool().unwrap_or(false),
                rank_stats: m["rankStats"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|rank| {
                        rank.as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .collect(),
                compatibility: m["compatibility"].as_str().unwrap_or("").into(),
            })
        })
        .collect()
}

#[tauri::command]
fn mods_for_weapon(weapon: String, state: State<'_, AppState>) -> Result<Vec<ModChoice>, String> {
    let mods = polaria_engine::data::list_mods_for_weapon_db(&state.game_database_path, &weapon)?;
    Ok(to_mod_choices(mods))
}

#[tauri::command]
fn weapon_arcane_options(slot: String, state: State<'_, AppState>) -> Result<Vec<Value>, String> {
    polaria_engine::database::weapon_arcane_options(&state.game_database_path, &slot)
}

#[tauri::command]
fn mods_for_warframe(state: State<'_, AppState>) -> Result<Vec<ModChoice>, String> {
    let mods = polaria_engine::data::list_mods_for_warframe_db(&state.game_database_path)?;
    Ok(to_mod_choices(mods))
}

#[tauri::command]
fn mods_for_parazon(state: State<'_, AppState>) -> Result<Vec<ModChoice>, String> {
    let mods = polaria_engine::data::list_mods_for_parazon_db(&state.game_database_path)?;
    Ok(to_mod_choices(mods))
}

#[tauri::command]
fn companion_profile(companion: String, state: State<'_, AppState>) -> Result<Value, String> {
    let companions =
        polaria_engine::database::records(&state.game_database_path, "companion_item")?;
    let profile = companions
        .into_iter()
        .find(|item| {
            item["name"]
                .as_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(&companion))
        })
        .ok_or_else(|| format!("companion profile for {companion:?} is missing"))?;
    Ok(with_companion_recovery_time(profile, &companion))
}

fn with_companion_recovery_time(mut profile: Value, companion: &str) -> Value {
    // Public Export has Health, Shield, Armor and Power, but omits the
    // in-game companion recovery timer. The Wiki documents 60s for companions
    // after the rework; Venari retains her distinct 45s respawn timer.
    // Sources: https://wiki.warframe.com/w/Companions and
    // https://wiki.warframe.com/w/Venari
    if profile.get("recoveryTime").is_none() {
        profile["recoveryTime"] = json!(if companion.to_ascii_lowercase().starts_with("venari") {
            45
        } else {
            60
        });
    }
    profile
}

#[tauri::command]
fn mods_for_companion(
    companion: String,
    claws: bool,
    state: State<'_, AppState>,
) -> Result<Vec<ModChoice>, String> {
    let catalog = polaria_engine::database::catalog(&state.game_database_path)?;
    let name = companion.trim().to_ascii_lowercase();
    let catlike = ["kavat", "vulpaphyla", "venari"]
        .iter()
        .any(|family| name.contains(family));
    let canine = ["kubrow", "predasite", "charger"]
        .iter()
        .any(|family| name.contains(family));
    let mods = catalog["mods"]
        .as_array()
        .ok_or("mod catalog is missing")?
        .iter()
        .filter(|item| !item["codexSecret"].as_bool().unwrap_or(false))
        .filter(|item| {
            let compatibility = item["compatibility"]
                .as_str()
                .unwrap_or("")
                .to_ascii_lowercase();
            let kind = item["type"].as_str().unwrap_or("");
            if claws {
                matches!(kind, "MELEE" | "STANCE")
                    && (compatibility == "claws"
                        || (catlike && compatibility == "kavat claws")
                        || (canine && compatibility == "kubrow claws"))
            } else {
                matches!(kind, "SENTINEL" | "KAVAT")
                    && (compatibility == "companion"
                        || compatibility == "beast"
                        || compatibility == name
                        || (catlike && (compatibility == "kavat" || compatibility == "vulpaphyla"))
                        || (canine && compatibility == "kubrow"))
            }
        })
        .cloned()
        .collect();
    Ok(to_mod_choices(mods))
}

#[tauri::command]
fn weapon_profile(weapon: String, state: State<'_, AppState>) -> Result<Value, String> {
    polaria_engine::data::weapon_attack_profile_db(&state.game_database_path, &weapon)
}

#[tauri::command]
fn build_result(request: BuildRequest, state: State<'_, AppState>) -> Result<Value, String> {
    build_result_from_database(request, &state.game_database_path)
}

fn build_result_from_database(
    request: BuildRequest,
    database_path: &std::path::Path,
) -> Result<Value, String> {
    let case = prepare_weapon_case(&request, database_path)?;
    let simulation =
        polaria_engine::simulate_batch(&case, request.samples.clamp(1, 100), 20261130)?;
    Ok(json!({ "case": case, "simulation": simulation }))
}

#[tauri::command]
fn preview_weapon_stats(
    request: BuildRequest,
    state: State<'_, AppState>,
) -> Result<Value, String> {
    let case = prepare_weapon_case(&request, &state.game_database_path)?;
    case["weaponStats"]
        .as_array()
        .and_then(|stats| stats.first())
        .cloned()
        .ok_or_else(|| "engine produced no weapon stats".into())
}

fn prepare_weapon_case(
    request: &BuildRequest,
    database_path: &std::path::Path,
) -> Result<Value, String> {
    if request.level == 0 || request.level > 999 {
        return Err("Enemy level must be between 1 and 999".into());
    }
    let profile = polaria_engine::data::weapon_attack_profile_db(database_path, &request.weapon)?;
    let selected_incarnon_mode =
        profile["attackModes"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|mode| {
                mode["id"].as_str() == Some(&request.attack_mode)
                    && mode["isIncarnon"].as_bool() == Some(true)
            });
    if selected_incarnon_mode
        && profile["incarnon"]["requiresAdapter"].as_bool() != Some(false)
        && !request.incarnon_adapter_installed
    {
        return Err(
            "Install this weapon's Incarnon Genesis adapter before selecting its Incarnon form"
                .into(),
        );
    }
    let mod_specs = request
        .mods
        .iter()
        .map(|m| format!("{}={}", m.name, m.rank))
        .collect::<Vec<_>>();
    let (valence_element, valence_bonus_pct) = valence_for_case(
        request.valence_element.as_deref(),
        request.valence_bonus_pct,
    );
    let mut case = polaria_engine::data::make_weapon_case_for_attack_with_valence_db(
        database_path,
        &request.weapon,
        &request.enemy,
        request.level,
        request.steel_path,
        request.simulation_seconds.clamp(0.1, 60.0),
        &request.attack_mode,
        request.slam_capacitor_charges,
        request.heavy_attack_combo_multiplier,
        valence_element,
        valence_bonus_pct,
        &mod_specs,
    )?;
    attach_exalted_blade_mechanics(&mut case);
    let mut loadout_bonuses = request
        .loadout_bonuses
        .iter()
        .map(|bonus| LoadoutBonus {
            source: bonus.source.clone(),
            kind: bonus.kind.clone(),
            value: bonus.value,
            element: bonus.element.clone(),
            chance: bonus.chance,
        })
        .collect::<Vec<_>>();
    if request.target_primed {
        loadout_bonuses.push(LoadoutBonus {
            source: "Target primed by Molecular Prime".into(),
            kind: "targetDamageVulnerabilityPct".into(),
            value: 100.0,
            element: None,
            chance: None,
        });
    }
    apply_loadout_effects(
        &mut case,
        &loadout_bonuses,
        request.enemy_armor_reduction_pct,
    )?;
    apply_exalted_ability_rank(&mut case, &request.loadout_context);
    case["simulationParams"]["initialTargetStatusTypes"] = json!(request.target_status_types);
    case["includeDeveloperTrace"] = json!(request.developer_trace);
    case["loadoutContext"] = request.loadout_context.clone();
    let headshot_bonus = {
        let stats = case["weaponStats"]
            .as_array_mut()
            .and_then(|a| a.first_mut())
            .ok_or("engine produced no weapon stats")?;
        match request.crit_mode.as_str() {
            "noncrit" => stats["finalCritChance"] = json!(0.0),
            "crit" => stats["finalCritChance"] = json!(100.0),
            _ => {}
        }
        stats["headshotDamageBonusPct"].as_f64().unwrap_or(0.0) / 100.0
    };
    let enemy = case["enemyConfig"]
        .as_object_mut()
        .ok_or("engine produced no enemy config")?;
    let is_headshot = request.hit_zone == "head";
    enemy.insert(
        "headshotMultiplier".into(),
        json!(if is_headshot {
            request.headshot_multiplier.max(1.0) * (1.0 + headshot_bonus)
        } else {
            1.0
        }),
    );
    case["simulationParams"]["headshotChance"] = json!(if is_headshot { 1.0 } else { 0.0 });
    case["generateDebugLog"] = json!(true);
    case["simulationParams"]["maxTime"] = json!(request.simulation_seconds.clamp(0.1, 60.0));
    case["simulationParams"]["targetCount"] = json!(request.target_count.clamp(1, 100));
    Ok(case)
}

fn attach_exalted_blade_mechanics(case: &mut Value) {
    let Some(name) = case["weapon"]["name"].as_str() else {
        return;
    };
    let warframe = match name {
        "Exalted Umbra Blade" => "Excalibur Umbra",
        "Exalted Prime Blade" => "Excalibur Prime",
        "Exalted Blade" => "Excalibur",
        _ => return,
    };

    // Public Export exposes the weapon's unranked 35 damage. The ability's
    // rank-scaled base damage is 100/125/200/250, so store those values and
    // convert from Export damage when preparing the requested attack.
    case["weapon"]["ability"] = json!("Exalted Blade");
    case["weapon"]["warframe"] = json!(warframe);
    case["attackProfile"]["abilityBaseDamageByRank"] = json!([100.0, 125.0, 200.0, 250.0]);

    // Exalted Blade heavy attacks launch two cross-shaped energy waves. They
    // are separate hit entities and their damage does not use melee combo.
    if case["attackProfile"]["isHeavyAttack"].as_bool() == Some(true)
        && case["attackProfile"]["isSlam"].as_bool() != Some(true)
    {
        case["attackProfile"]["exaltedHeavyWaveCount"] = json!(2);
        case["attackProfile"]["exaltedHeavyWavesIgnoreCombo"] = json!(true);
        case["attackProfile"]["forcedProcs"] = json!(["Lifted"]);
        case["attackProfile"]["label"] = json!("Heavy attack energy wave");
    }
}

/// Apply rank and Ability Strength scaling for Warframe-granted weapons when
/// their curated profile declares rank-scaled ability base damage.
fn apply_exalted_ability_rank(case: &mut Value, loadout_context: &Value) {
    let weapon = &case["weapon"];
    if weapon["weaponClass"].as_str() != Some("Exalted Weapon")
        || weapon["ability"].as_str().is_none()
        || weapon["warframe"].as_str() != loadout_context["warframe"].as_str()
    {
        return;
    }
    let Some(base_damage_by_rank) = case["attackProfile"]["abilityBaseDamageByRank"].as_array()
    else {
        return;
    };
    let rank = loadout_context["warframeRank"]
        .as_u64()
        .unwrap_or(30)
        .min(30) as usize;
    let ability_rank_index = match rank {
        0..=2 => 0,
        3..=6 => 1,
        7..=9 => 2,
        _ => 3,
    };
    let rank_index = ability_rank_index.min(base_damage_by_rank.len().saturating_sub(1));
    let Some(ability_base_damage) = base_damage_by_rank.get(rank_index).and_then(Value::as_f64)
    else {
        return;
    };
    let exported_base_damage = case["weapon"]["baseDamageTotal"].as_f64().unwrap_or(0.0);
    if exported_base_damage <= 0.0 {
        return;
    }
    let rank_multiplier = ability_base_damage / exported_base_damage;
    let ability_strength = loadout_context["abilityStrength"]
        .as_f64()
        .unwrap_or(100.0)
        .max(0.0)
        / 100.0;
    let ability_multiplier = ability_strength * rank_multiplier;
    if !ability_multiplier.is_finite() || !rank_multiplier.is_finite() {
        return;
    }
    let rank_scaled_base_damage =
        case["attackProfile"]["baseDamage"].as_f64().unwrap_or(0.0) * rank_multiplier;
    let Some(stats) = case["weaponStats"]
        .as_array_mut()
        .and_then(|items| items.first_mut())
    else {
        return;
    };
    let current_modded_base = stats["moddedBaseDamage"].as_f64().unwrap_or(0.0);
    if current_modded_base <= 0.0 {
        return;
    }
    // Ability rank changes the Exalted Blade's base damage. Ability Strength
    // then multiplies the fully modded result, rather than being added to
    // melee damage mods. Every resolved damage type must receive both scales.
    let factor = ability_multiplier;
    let scaled_modded_base = current_modded_base * factor;
    if let Some(types) = stats["finalDamageTypes"].as_object_mut() {
        for value in types.values_mut() {
            if let Some(amount) = value.as_f64() {
                *value = json!(amount * factor);
            }
        }
    }
    let final_damage = stats["totalFinalDamage"].as_f64().unwrap_or(0.0) * factor;
    stats["moddedBaseDamage"] = json!(scaled_modded_base);
    stats["base_damage"] = json!(final_damage);
    stats["totalFinalDamage"] = json!(final_damage);
    case["attackProfile"]["baseDamage"] = json!(rank_scaled_base_damage);
    case["attackProfile"]["effectiveBaseDamage"] = json!(
        case["attackProfile"]["effectiveBaseDamage"]
            .as_f64()
            .unwrap_or(rank_scaled_base_damage)
            * rank_multiplier
    );
    case["attackProfile"]["appliedAbilityBaseDamage"] = json!(ability_base_damage);
    case["attackProfile"]["appliedAbilityRankMultiplier"] = json!(rank_multiplier);
    case["attackProfile"]["appliedAbilityStrength"] = json!(ability_strength * 100.0);
    case["attackProfile"]["appliedAbilityDamageMultiplier"] = json!(ability_multiplier);
}

fn apply_loadout_effects(
    case: &mut Value,
    bonuses: &[LoadoutBonus],
    enemy_armor_reduction_pct: f64,
) -> Result<(), String> {
    if !enemy_armor_reduction_pct.is_finite() || !(0.0..=100.0).contains(&enemy_armor_reduction_pct)
    {
        return Err("Enemy armor reduction must be between 0 and 100 percent".into());
    }
    let attack_base = case["attackProfile"]["baseDamage"].as_f64().unwrap_or(0.0);
    let target_faction = case["enemyConfig"]["faction"]
        .as_str()
        .unwrap_or("")
        .to_ascii_lowercase();
    let physical_base_types = case["attackProfile"]["damageByType"]
        .as_object()
        .cloned()
        .or_else(|| case["weapon"]["baseDamageByType"].as_object().cloned())
        .unwrap_or_default();
    let weapon_base_total = case["weapon"]["baseDamageTotal"]
        .as_f64()
        .unwrap_or(attack_base);
    let is_slam = case["attackProfile"]["isSlam"].as_bool() == Some(true);
    let charges = case["simulationParams"]["slamCapacitorCharges"]
        .as_f64()
        .unwrap_or(0.0);
    let stats = case["weaponStats"]
        .as_array_mut()
        .and_then(|items| items.first_mut())
        .ok_or("engine produced no weapon stats")?;
    let current_base = stats["moddedBaseDamage"].as_f64().unwrap_or(attack_base);
    let current_factor = if attack_base > 0.0 {
        current_base / attack_base
    } else {
        1.0
    };
    let mut extra_damage_pct = 0.0;
    let mut extra_crit_chance = 0.0;
    let mut extra_crit_chance_pct = 0.0;
    let mut extra_crit_damage_pct = 0.0;
    let mut extra_crit_damage_flat = 0.0;
    let mut extra_base_crit_damage_flat = 0.0;
    let mut extra_base_crit_chance_flat = 0.0;
    let mut extra_base_status_chance_flat = 0.0;
    let mut extra_status_chance_flat = 0.0;
    let mut extra_multishot_flat = 0.0;
    let mut extra_headshot_damage_pct = 0.0;
    let mut extra_faction_damage_pct = 0.0;
    let mut extra_corrosive_status_stacks = 0.0;
    let mut extra_multiplicative_damage_pct = 0.0;
    let mut target_damage_vulnerability_pct = 0.0;
    let mut target_status_damage_pct = 0.0;
    let mut extra_hit_pct = 0.0;
    let mut extra_status_pct = 0.0;
    let mut extra_fire_rate_pct = 0.0;
    let mut extra_multishot_pct = 0.0;
    let mut extra_reload_speed_pct = 0.0;
    let mut noncrit_proc_chance: f64 = 0.0;
    let mut noncrit_proc_damage_pct: f64 = 0.0;
    let mut phoenix_talons_pct = 0.0;
    let mut elemental_bonuses = Vec::new();
    let mut physical_bonuses = Vec::new();
    let mut sources = Vec::new();
    for bonus in bonuses {
        if !bonus.value.is_finite() || bonus.value.abs() > 10_000.0 {
            return Err(format!("{} has an invalid bonus value", bonus.source));
        }
        if bonus.value == 0.0 {
            continue;
        }
        sources.push(json!({"source":bonus.source,"kind":bonus.kind,"value":bonus.value,"chance":bonus.chance,"element":bonus.element}));
        match bonus.kind.as_str() {
            "damagePct" => extra_damage_pct += bonus.value,
            "critChanceFlat" => extra_crit_chance += bonus.value,
            "critChancePct" => extra_crit_chance_pct += bonus.value,
            "critDamagePct" => extra_crit_damage_pct += bonus.value,
            "critDamageFlat" => extra_crit_damage_flat += bonus.value,
            "baseCritDamageFlat" => extra_base_crit_damage_flat += bonus.value,
            "baseCritChanceFlat" => extra_base_crit_chance_flat += bonus.value,
            "baseStatusChanceFlat" => extra_base_status_chance_flat += bonus.value,
            "statusChanceFlat" => extra_status_chance_flat += bonus.value,
            "factionDamagePct" => {
                let applies_to = bonus
                    .element
                    .as_deref()
                    .map(|faction| {
                        let faction = faction.to_ascii_lowercase();
                        target_faction.contains(&faction) || faction.contains(&target_faction)
                    })
                    .unwrap_or(true);
                if applies_to {
                    extra_faction_damage_pct += bonus.value;
                }
            }
            "multiplicativeDamagePct" => extra_multiplicative_damage_pct += bonus.value,
            "targetDamageVulnerabilityPct" => target_damage_vulnerability_pct += bonus.value,
            "targetStatusDamagePct" => target_status_damage_pct += bonus.value,
            "corrosiveStatusStackBonus" => extra_corrosive_status_stacks += bonus.value,
            "extraHitPct" => extra_hit_pct += bonus.value,
            "statusChancePct" => extra_status_pct += bonus.value,
            "fireRatePct" => extra_fire_rate_pct += bonus.value,
            "multishotPct" => extra_multishot_pct += bonus.value,
            "multishotFlat" => extra_multishot_flat += bonus.value,
            "reloadSpeedPct" => extra_reload_speed_pct += bonus.value,
            "headshotDamagePct" => extra_headshot_damage_pct += bonus.value,
            "nonCritDamageProc" => {
                noncrit_proc_chance = bonus.chance.unwrap_or(0.0).clamp(0.0, 100.0);
                noncrit_proc_damage_pct += bonus.value;
            }
            "elementalPct" => {
                let element = bonus
                    .element
                    .as_deref()
                    .filter(|value| {
                        matches!(
                            *value,
                            "Heat"
                                | "Cold"
                                | "Electricity"
                                | "Toxin"
                                | "Blast"
                                | "Corrosive"
                                | "Gas"
                                | "Magnetic"
                                | "Radiation"
                                | "Viral"
                                | "Void"
                        )
                    })
                    .ok_or_else(|| {
                        format!("{} needs a valid elemental damage type", bonus.source)
                    })?;
                elemental_bonuses.push((element.to_string(), bonus.value));
            }
            "physicalDamagePct" => {
                let element = bonus
                    .element
                    .as_deref()
                    .filter(|value| matches!(*value, "Impact" | "Puncture" | "Slash"))
                    .ok_or_else(|| format!("{} needs a physical damage type", bonus.source))?;
                physical_bonuses.push((element.to_string(), bonus.value));
            }
            "phoenixTalonsPct" => phoenix_talons_pct += bonus.value,
            _ => {
                return Err(format!(
                    "{} uses an unknown loadout bonus type",
                    bonus.source
                ));
            }
        }
    }

    let damage_factor = current_factor + extra_damage_pct / 100.0;
    if damage_factor <= 0.0 {
        return Err("Loadout damage bonuses reduce weapon damage below zero".into());
    }
    let weapon_damage_ratio = damage_factor / current_factor.max(0.000_001);
    let capacitor_bonus = if is_slam { charges * 2.5 } else { 0.0 };
    let capacitor_ratio = if is_slam {
        (damage_factor + capacitor_bonus) / damage_factor
    } else {
        1.0
    };
    if let Some(types) = stats["finalDamageTypes"].as_object_mut() {
        for value in types.values_mut() {
            if let Some(amount) = value.as_f64() {
                *value = json!(amount * weapon_damage_ratio);
            }
        }
        for (element, pct) in &elemental_bonuses {
            let added = attack_base * damage_factor * pct / 100.0;
            let previous = types.get(element).and_then(Value::as_f64).unwrap_or(0.0);
            types.insert(element.clone(), json!(previous + added));
        }
        let mode_scale = if weapon_base_total > 0.0 {
            attack_base / weapon_base_total
        } else {
            1.0
        };
        for (kind, pct) in &physical_bonuses {
            let base_amount = physical_base_types
                .get(kind)
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                * mode_scale;
            let added = base_amount * damage_factor * pct / 100.0;
            let previous = types.get(kind).and_then(Value::as_f64).unwrap_or(0.0);
            types.insert(kind.clone(), json!((previous + added).max(0.0)));
        }
        if phoenix_talons_pct != 0.0 {
            // Phoenix Talons adds a flat physical-damage bonus after physical
            // mods. The bonus is based on total modded weapon damage (including
            // elemental damage), then split by the weapon's physical-type
            // weighting. Using the resolved physical components also lets
            // physical-damage mods change that weighting.
            let physical_weights = ["Impact", "Puncture", "Slash"]
                .into_iter()
                .filter_map(|kind| {
                    types
                        .get(kind)
                        .and_then(Value::as_f64)
                        .map(|amount| (kind, amount))
                })
                .filter(|(_, amount)| *amount > 0.0)
                .collect::<Vec<_>>();
            let physical_total = physical_weights
                .iter()
                .map(|(_, amount)| amount)
                .sum::<f64>();
            let all_damage_total = types.values().filter_map(Value::as_f64).sum::<f64>();
            if physical_total > 0.0 && all_damage_total > 0.0 {
                for (kind, amount) in physical_weights {
                    let weight = amount / physical_total;
                    let added = all_damage_total * phoenix_talons_pct / 100.0 * weight;
                    let previous = types.get(kind).and_then(Value::as_f64).unwrap_or(0.0);
                    types.insert(kind.to_string(), json!((previous + added).max(0.0)));
                }
            }
        }
        // Negative Riven or loadout elemental values can reduce a type, but
        // damage types cannot contribute negative damage to totals or proc rolls.
        for value in types.values_mut() {
            if let Some(amount) = value.as_f64() {
                *value = json!(amount.max(0.0));
            }
        }
        if extra_hit_pct != 0.0 {
            let total_weapon_damage = types.values().filter_map(Value::as_f64).sum::<f64>();
            let xata_damage = total_weapon_damage * extra_hit_pct / 100.0
                * (1.0 + extra_faction_damage_pct / 100.0);
            let previous = types.get("Void").and_then(Value::as_f64).unwrap_or(0.0);
            types.insert("Void".into(), json!((previous + xata_damage).max(0.0)));
        }
    }
    stats["moddedBaseDamage"] = json!(current_base * weapon_damage_ratio);
    let mut dot_element_bonuses = stats["simulationDotElementDamageBonuses"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    for (element, pct) in &elemental_bonuses {
        let prior = dot_element_bonuses
            .get(element)
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        dot_element_bonuses.insert(element.clone(), json!(prior + pct / 100.0));
    }
    stats["simulationDotElementDamageBonuses"] = json!(dot_element_bonuses);
    stats["base_damage"] = json!(
        stats["finalDamageTypes"]
            .as_object()
            .into_iter()
            .flat_map(|types| types.values())
            .filter_map(Value::as_f64)
            .sum::<f64>()
    );
    stats["totalFinalDamage"] = stats["base_damage"].clone();
    stats["finalCritChance"] = json!(
        stats["finalCritChance"].as_f64().unwrap_or(0.0) * (1.0 + extra_crit_chance_pct / 100.0)
            + extra_crit_chance
            + extra_base_crit_chance_flat
                * stats["criticalChanceModFactor"].as_f64().unwrap_or(1.0)
    );
    stats["relativeCritDamageBonus"] = json!(
        stats["relativeCritDamageBonus"].as_f64().unwrap_or(0.0) + extra_crit_damage_pct / 100.0
    );
    stats["flatCritDamageBonus"] = json!(extra_crit_damage_flat);
    let base_crit =
        stats["baseCritMultiplier"].as_f64().unwrap_or(1.0) + extra_base_crit_damage_flat;
    stats["baseCritMultiplier"] = json!(base_crit);
    stats["finalCritMultiplier"] = json!(
        base_crit * (1.0 + stats["relativeCritDamageBonus"].as_f64().unwrap_or(0.0))
            + extra_crit_damage_flat
    );
    stats["finalStatusChance"] = json!(
        stats["finalStatusChance"].as_f64().unwrap_or(0.0) * (1.0 + extra_status_pct / 100.0)
            + extra_status_chance_flat
            + extra_base_status_chance_flat
                * stats["statusChanceModFactor"].as_f64().unwrap_or(1.0)
    );
    stats["simulationPerProjectileStatusChance"] = stats["finalStatusChance"].clone();
    stats["finalFireRate"] =
        json!(stats["finalFireRate"].as_f64().unwrap_or(0.0) * (1.0 + extra_fire_rate_pct / 100.0));
    stats["finalMultishot"] = json!(
        stats["finalMultishot"].as_f64().unwrap_or(1.0) * (1.0 + extra_multishot_pct / 100.0)
            + extra_multishot_flat
    );
    stats["headshotDamageBonusPct"] = json!(extra_headshot_damage_pct);
    stats["nonCritProcChance"] = json!(noncrit_proc_chance / 100.0);
    stats["nonCritProcDamagePct"] = json!(noncrit_proc_damage_pct);
    stats["simulationFactionDamageBonus"] = json!(extra_faction_damage_pct / 100.0);
    stats["simulationMultiplicativeDamageBonus"] = json!(extra_multiplicative_damage_pct / 100.0);
    stats["simulationTargetDamageVulnerability"] = json!(target_damage_vulnerability_pct / 100.0);
    stats["simulationCorrosiveStatusStackBonus"] = json!(extra_corrosive_status_stacks);
    let mod_status_damage_bonus = stats["simulationTargetStatusDamageBonus"]
        .as_f64()
        .unwrap_or(0.0);
    stats["simulationTargetStatusDamageBonus"] =
        json!(mod_status_damage_bonus + target_status_damage_pct / 100.0);
    if extra_reload_speed_pct != 0.0 {
        let reload_multiplier = 1.0 + extra_reload_speed_pct / 100.0;
        if reload_multiplier <= 0.0 {
            return Err("Reload speed bonuses reduce reload speed below zero".into());
        }
        stats["reloadTime"] =
            json!(stats["reloadTime"].as_f64().unwrap_or(0.0) / reload_multiplier);
    }

    case["simulationParams"]["slamCapacitorMultiplier"] = json!(capacitor_ratio);
    case["attackProfile"]["slamCapacitorDamageMultiplier"] = json!(capacitor_ratio);
    case["attackProfile"]["effectiveBaseDamage"] =
        json!(attack_base * (damage_factor + capacitor_bonus));
    case["loadoutBonusEffects"] = json!(sources);
    let armor_ratio = 1.0 - enemy_armor_reduction_pct / 100.0;
    case["enemyConfig"]["armor"] =
        json!(case["enemyConfig"]["armor"].as_f64().unwrap_or(0.0) * armor_ratio);
    case["enemyProfile"]["scaledStats"]["armor"] = case["enemyConfig"]["armor"].clone();
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let bundled = app.path().resource_dir()?.join("engine-data");
            let development = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../rust-engine");
            let bundled_data_complete = bundled.join("data/normalized/catalog.json").exists()
                && bundled.join("data/normalized/enemies.json").exists()
                && bundled.join("data/normalized/manifest.json").exists()
                && bundled.join("data/public-export/manifest.json").exists()
                && bundled
                    .join("data/public-export/ExportWarframes_en.json")
                    .exists()
                && bundled
                    .join("data/public-export/ExportUpgrades_en.json")
                    .exists()
                && bundled
                    .join("data/public-export/ExportWeapons_en.json")
                    .exists()
                && bundled
                    .join("data/public-export/ExportSentinels_en.json")
                    .exists()
                && bundled
                    .join("data/public-export/ExportRelicArcane_en.json")
                    .exists()
                && bundled
                    .join("data/public-export/ExportRegions_en.json")
                    .exists()
                && bundled.join("data/enemy-wiki/manifest.json").exists()
                && bundled
                    .join("data/weapon-wiki/incarnon-profiles.json")
                    .exists()
                && bundled.join("data/weapon-wiki/riven-stats.json").exists()
                && bundled.join("data/weapon-wiki/manifest.json").exists();
            let data_root = if bundled_data_complete {
                bundled
            } else {
                development.clone()
            };
            let app_data = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data)?;
            let user_database_path = app_data.join("polaria-user.sqlite3");
            let legacy_database_paths = vec![
                app_data.join("polaria.sqlite3"),
                app_data.join("warframe-damage-lab.sqlite3"),
            ];
            polaria_engine::database::initialize_user_database(
                &user_database_path,
                &legacy_database_paths,
            )
            .map_err(std::io::Error::other)?;

            let bundled_game_data = app
                .path()
                .resource_dir()?
                .join("engine-data/polaria-data.sqlite3");
            let configured_game_data = std::env::var_os("POLARIA_DATA_DB").map(PathBuf::from);
            if let Some(path) = configured_game_data.as_ref() {
                if !path.is_file() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        format!(
                            "POLARIA_DATA_DB does not point to a file: {}",
                            path.display()
                        ),
                    )
                    .into());
                }
            }
            let configured_data_dir = std::env::var_os("POLARIA_DATA_DIR")
                .map(PathBuf::from)
                .map(|dir| dir.join("artifacts/local/polaria-data.sqlite3"));
            if let Some(path) = configured_data_dir.as_ref() {
                if !path.is_file() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        format!(
                            "POLARIA_DATA_DIR has no local artifact at {}",
                            path.display()
                        ),
                    )
                    .into());
                }
            }
            let development_ability_data = development.join("data/ability-scaling.sqlite3");
            let development_release_data = development.join("data/release/polaria-data.sqlite3");
            let development_game_data = development.join("data/local-index.sqlite3");
            let legacy_game_data = legacy_database_paths
                .iter()
                .find(|candidate| candidate.exists())
                .cloned();
            let game_database_path = select_game_database_path(
                configured_game_data,
                configured_data_dir,
                Some(development_release_data),
                Some(bundled_game_data),
                Some(development_ability_data),
                development_game_data
                    .is_file()
                    .then_some(development_game_data)
                    .or(legacy_game_data),
                app_data.join("polaria-game-v1.sqlite3"),
            );

            // Keep legacy v1 indexes usable until the pinned v2 artifact is
            // installed locally or bundled. A selected v2 artifact always wins.
            if !game_database_path.exists() {
                polaria_engine::database::sync_index(&data_root, &game_database_path)
                    .map_err(std::io::Error::other)?;
            }
            app.manage(AppState {
                game_database_path,
                user_database_path,
                game_data_root: data_root,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            initial_data,
            search_game_data,
            riven_stat_options,
            mods_for_weapon,
            weapon_arcane_options,
            mods_for_warframe,
            mods_for_parazon,
            companion_profile,
            mods_for_companion,
            weapon_profile,
            build_result,
            preview_weapon_stats,
            saved_loadouts,
            save_loadout,
            load_loadout,
            delete_loadout
        ])
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}

#[cfg(test)]
mod tests {
    use super::{
        BuildRequest, LoadoutBonus, apply_loadout_effects, build_result_from_database,
        select_game_database_path, valence_for_case, with_companion_recovery_time,
    };
    use serde_json::json;
    use std::{path::PathBuf, sync::OnceLock};

    #[test]
    fn companion_profiles_get_the_correct_recovery_stat_name_and_value() {
        assert_eq!(
            with_companion_recovery_time(json!({"power":100}), "Panzer Vulpaphyla")["recoveryTime"],
            60
        );
        assert_eq!(
            with_companion_recovery_time(json!({}), "Venari Prime")["recoveryTime"],
            45
        );
        assert_eq!(
            with_companion_recovery_time(json!({"recoveryTime":30}), "Wyrm")["recoveryTime"],
            30
        );
    }

    #[test]
    fn pinned_release_database_wins_over_stale_ability_database() {
        let root =
            std::env::temp_dir().join(format!("polaria-db-precedence-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let release = root.join("release.sqlite3");
        let stale = root.join("ability-scaling.sqlite3");
        std::fs::write(&release, b"").unwrap();
        std::fs::write(&stale, b"").unwrap();

        let selected = select_game_database_path(
            None,
            None,
            Some(release.clone()),
            None,
            Some(stale),
            None,
            root.join("fallback.sqlite3"),
        );

        assert_eq!(selected, release);
        std::fs::remove_dir_all(root).unwrap();
    }

    fn indexed_database() -> &'static PathBuf {
        static PATH: OnceLock<PathBuf> = OnceLock::new();
        PATH.get_or_init(|| {
            if let Some(path) = std::env::var_os("POLARIA_DATA_DB") {
                return PathBuf::from(path);
            }
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../rust-engine");
            let path = std::env::temp_dir()
                .join(format!("polaria-tauri-e2e-{}.sqlite3", std::process::id()));
            polaria_engine::database::sync_index(&root, &path)
                .expect("index the checked-in game data for the command integration test");
            path
        })
    }

    fn pinned_release_database() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../rust-engine/data/release/polaria-data.sqlite3")
    }

    #[test]
    fn exalted_blade_heavy_waves_scale_with_frame_rank_and_strength_without_combo() {
        let make_result = |combo: f64| {
            let request: BuildRequest = serde_json::from_value(json!({
                "weapon": "Exalted Umbra Blade",
                "enemy": "Lancer",
                "level": 220,
                "steelPath": false,
                "mods": [],
                "hitZone": "body",
                "critMode": "noncrit",
                "targetPrimed": false,
                "incarnonAdapterInstalled": false,
                "valenceElement": null,
                "valenceBonusPct": 0.0,
                "headshotMultiplier": 3.0,
                "samples": 1,
                "simulationSeconds": 1.0,
                "targetCount": 1,
                "attackMode": "heavy",
                "slamCapacitorCharges": 0,
                "heavyAttackComboMultiplier": combo,
                "loadoutBonuses": [],
                "enemyArmorReductionPct": 0.0,
                "loadoutContext": {
                    "warframe": "Excalibur Umbra",
                    "warframeRank": 30,
                    "abilityStrength": 177.0
                }
            }))
            .expect("deserialize an Exalted Blade heavy-wave request");
            build_result_from_database(request, &pinned_release_database()).unwrap()
        };

        let one_combo = make_result(1.0);
        let two_combo = make_result(2.0);
        let case = &one_combo["case"];
        assert_eq!(case["weapon"]["ability"], "Exalted Blade");
        assert_eq!(case["attackProfile"]["exaltedHeavyWaveCount"], 2);
        assert_eq!(case["attackProfile"]["exaltedHeavyWavesIgnoreCombo"], true);
        assert!(
            (case["weaponStats"][0]["moddedBaseDamage"].as_f64().unwrap() - 2212.5).abs() < 1e-8
        );

        let hit_events = one_combo["simulation"]["runs"][0]["debugLog"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["kind"] == "Projectile Hit")
            .count();
        assert_eq!(hit_events, 2, "one heavy attack should resolve both waves");
        let one_combo_hit = one_combo["simulation"]["runs"][0]["firstHitDamage"]
            .as_f64()
            .unwrap();
        let two_combo_hit = two_combo["simulation"]["runs"][0]["firstHitDamage"]
            .as_f64()
            .unwrap();
        assert!(
            (one_combo_hit - two_combo_hit).abs() < 1e-8,
            "heavy waves must ignore the selected melee combo multiplier"
        );
    }

    #[test]
    fn exalted_umbra_blade_reference_build_resolves_rank_strength_mods_and_shards() {
        let run = |crit_mode: &str| {
            let request: BuildRequest = serde_json::from_value(json!({
                "weapon": "Exalted Umbra Blade",
                "enemy": "Lancer",
                "level": 220,
                "steelPath": false,
                "mods": [
                    {"name":"Sacrificial Pressure","rank":10},
                    {"name":"Sacrificial Steel","rank":10},
                    {"name":"Virulent Scourge","rank":3},
                    {"name":"Volcanic Edge","rank":3},
                    {"name":"Condition Overload","rank":5},
                    {"name":"Melee Elementalist","rank":5},
                    {"name":"Galvanized Reflex","rank":10},
                    {"name":"Life Strike","rank":3},
                    {"name":"Dispatch Overdrive","rank":5}
                ],
                "hitZone": "body",
                "critMode": crit_mode,
                "targetPrimed": false,
                "incarnonAdapterInstalled": false,
                "valenceElement": null,
                "valenceBonusPct": 0.0,
                "headshotMultiplier": 3.0,
                "samples": 100,
                "simulationSeconds": 1.0,
                "targetCount": 1,
                "attackMode": "heavy",
                "slamCapacitorCharges": 0,
                "heavyAttackComboMultiplier": 2.0,
                "loadoutBonuses": [
                    {"source":"Excalibur passive · Sword damage","kind":"damagePct","value":10.0},
                    {"source":"Violet Shard 1","kind":"critDamagePct","value":75.0},
                    {"source":"Violet Shard 2","kind":"critDamagePct","value":75.0},
                    {"source":"Violet Shard 3","kind":"critDamagePct","value":75.0},
                    {"source":"Violet Shard 4","kind":"critDamagePct","value":75.0},
                    {"source":"Warcry","kind":"fireRatePct","value":53.1}
                ],
                "enemyArmorReductionPct": 0.0,
                "loadoutContext": {
                    "warframe": "Excalibur Umbra",
                    "warframeRank": 30,
                    "abilityStrength": 177.0
                }
            }))
            .expect("deserialize the in-game Excalibur Umbra heavy-attack reference");
            build_result_from_database(request, &pinned_release_database()).unwrap()
        };

        let crit = run("crit");
        let rolled = run("normal");
        let stats = &crit["case"]["weaponStats"][0];
        let profile = &crit["case"]["attackProfile"];
        assert_eq!(profile["appliedAbilityBaseDamage"], 250.0);
        assert_eq!(profile["appliedAbilityStrength"], 177.0);
        assert_eq!(profile["exaltedHeavyWaveCount"], 2);
        assert_eq!(profile["exaltedHeavyWavesIgnoreCombo"], true);
        assert_eq!(profile["forcedProcs"], json!(["Lifted"]));
        assert_eq!(stats["finalCritMultiplier"], 8.0);
        assert!(
            (stats["totalFinalDamage"].as_f64().unwrap() - 12_047.0625).abs() < 0.01,
            "rank, Ability Strength, weapon mods, and Excalibur's sword passive must resolve before defenses"
        );
        let mixed_wave_total = rolled["simulation"]["runs"]
            .as_array()
            .into_iter()
            .flatten()
            .find_map(|run| {
                let hits = run["debugLog"]
                    .as_array()?
                    .iter()
                    .filter(|event| event["kind"] == "Projectile Hit")
                    .collect::<Vec<_>>();
                if hits.len() >= 2 && hits[0]["critTier"] == 1 && hits[1]["critTier"] == 0 {
                    run["firstAttackDamage"].as_f64()
                } else {
                    None
                }
            })
            .expect("the seeded reference batch includes one critical and one non-critical wave");
        assert!(
            (mixed_wave_total - 18_865.0).abs() <= 18_865.0 * 0.01,
            "the two modeled waves should match the combined 18,865 damage observed in the clean-spawn clip; got {mixed_wave_total:.2}"
        );
    }

    #[test]
    fn warframe_stats_follow_the_selected_database_schema() {
        let legacy_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../rust-engine");
        let stats = super::warframe_stats_for_database(indexed_database(), &legacy_root).unwrap();
        assert_eq!(stats["Nova Prime"]["health"], 270);
        assert_eq!(stats["Nova Prime"]["shield"], 270);
        assert_eq!(stats["Nova Prime"]["energy"], 215);
        assert_eq!(stats["Nova Prime"]["sprintSpeed"], 1.2);
    }

    #[test]
    fn no_valence_element_discards_stale_bonus_percentage() {
        assert_eq!(valence_for_case(None, 25.0), (None, 0.0));
    }

    #[test]
    fn selected_valence_element_keeps_user_entered_percentage() {
        assert_eq!(valence_for_case(Some("Toxin"), 60.0), (Some("Toxin"), 60.0));
    }

    #[test]
    fn emerald_shard_bonuses_reach_the_engine_status_stack_cap() {
        let mut case = json!({
            "attackProfile": {"baseDamage": 100.0, "damageByType": {"Impact": 100.0}},
            "weapon": {"baseDamageTotal": 100.0, "baseDamageByType": {"Impact": 100.0}},
            "enemyConfig": {"armor": 1000.0, "faction": "Grineer"},
            "enemyProfile": {"scaledStats": {"armor": 1000.0}},
            "simulationParams": {},
            "weaponStats": [{
                "moddedBaseDamage": 100.0,
                "finalDamageTypes": {"Impact": 100.0},
                "finalCritChance": 0.0,
                "finalCritMultiplier": 1.0,
                "finalStatusChance": 100.0,
                "finalFireRate": 1.0,
                "finalMultishot": 1.0
            }]
        });
        let bonuses = [
            LoadoutBonus {
                source: "Emerald".into(),
                kind: "corrosiveStatusStackBonus".into(),
                value: 2.0,
                element: None,
                chance: None,
            },
            LoadoutBonus {
                source: "Tauforged Emerald".into(),
                kind: "corrosiveStatusStackBonus".into(),
                value: 3.0,
                element: None,
                chance: None,
            },
        ];

        apply_loadout_effects(&mut case, &bonuses, 0.0).unwrap();
        assert_eq!(
            case["weaponStats"][0]["simulationCorrosiveStatusStackBonus"],
            5.0
        );
        assert_eq!(case["loadoutBonusEffects"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn madurai_phoenix_talons_adds_total_damage_using_physical_type_weights() {
        let mut case = json!({
            "attackProfile": {"baseDamage": 30.0, "damageByType": {"Impact": 8.0, "Puncture": 4.0, "Slash": 8.0, "Heat": 10.0}},
            "weapon": {"baseDamageTotal": 30.0, "baseDamageByType": {"Impact": 8.0, "Puncture": 4.0, "Slash": 8.0, "Heat": 10.0}},
            "enemyConfig": {"armor": 0.0, "faction": "Grineer"},
            "enemyProfile": {"scaledStats": {"armor": 0.0}},
            "simulationParams": {},
            "weaponStats": [{
                "moddedBaseDamage": 30.0,
                "finalDamageTypes": {"Impact": 8.0, "Puncture": 4.0, "Slash": 8.0, "Heat": 10.0},
                "finalCritChance": 0.0,
                "finalCritMultiplier": 1.0,
                "finalStatusChance": 0.0,
                "finalFireRate": 1.0,
                "finalMultishot": 1.0
            }]
        });
        let bonuses = [LoadoutBonus {
            source: "Madurai · Phoenix Talons Rank 4".into(),
            kind: "phoenixTalonsPct".into(),
            value: 30.0,
            element: None,
            chance: None,
        }];

        apply_loadout_effects(&mut case, &bonuses, 0.0).unwrap();

        for (kind, expected) in [("Impact", 11.6), ("Puncture", 5.8), ("Slash", 11.6)] {
            let actual = case["weaponStats"][0]["finalDamageTypes"][kind]
                .as_f64()
                .unwrap();
            assert!((actual - expected).abs() < 1e-9, "{kind}: {actual}");
        }
        assert_eq!(case["weaponStats"][0]["finalDamageTypes"]["Heat"], 10.0);
        assert_eq!(case["loadoutBonusEffects"][0]["kind"], "phoenixTalonsPct");
    }

    #[test]
    fn pinned_unmodded_braton_reference_request_reaches_the_simulator() {
        let mut request_json = json!({
            "weapon": "Braton",
            "enemy": "Lancer",
            "level": 50,
            "steelPath": false,
            "mods": [],
            "hitZone": "body",
            "critMode": "normal",
            "targetPrimed": false,
            "incarnonAdapterInstalled": false,
            "valenceElement": null,
            "valenceBonusPct": 0.0,
            "headshotMultiplier": 3.0,
            "samples": 30,
            "simulationSeconds": 10.0,
            "targetCount": 1,
            "attackMode": "default",
            "slamCapacitorCharges": 0,
            "heavyAttackComboMultiplier": 1.0,
            "loadoutBonuses": [],
            "enemyArmorReductionPct": 0.0,
            "loadoutContext": {}
        });
        let request: BuildRequest = serde_json::from_value(request_json.clone())
            .expect("deserialize the unmodded Braton UI request");

        let result = build_result_from_database(request, &pinned_release_database()).unwrap();
        assert_eq!(result["case"]["weapon"]["name"], "Braton");
        assert_eq!(result["case"]["equippedMods"].as_array().unwrap().len(), 0);
        assert_eq!(result["case"]["enemyProfile"]["name"], "Lancer");
        assert_eq!(result["case"]["enemyProfile"]["level"], 50);
        assert_eq!(result["case"]["enemyProfile"]["steelPath"], false);
        assert!(
            (result["case"]["weaponStats"][0]["moddedBaseDamage"]
                .as_f64()
                .unwrap()
                - 24.0)
                .abs()
                < 1e-8
        );
        assert!(
            (result["simulation"]["meanDps"].as_f64().unwrap() - 133.73248299603517).abs() < 1e-9
        );
        assert!(
            (result["simulation"]["runs"][0]["firstHitDamage"]
                .as_f64()
                .unwrap()
                - 27.403086269528814)
                .abs()
                < 1e-9
        );

        request_json["critMode"] = json!("noncrit");
        let request: BuildRequest = serde_json::from_value(request_json)
            .expect("deserialize the no-Focus non-critical reference case");
        let noncrit = build_result_from_database(request, &pinned_release_database()).unwrap();
        let noncrit_hit = noncrit["simulation"]["runs"][0]["firstHitDamage"]
            .as_f64()
            .unwrap();
        assert!(
            (17.0..18.0).contains(&noncrit_hit),
            "unexpected unbuffed non-critical hit: {noncrit_hit}"
        );
    }

    #[test]
    fn madurai_phoenix_talons_brings_unmodded_braton_hits_to_reference_range() {
        let mut request_json = json!({
            "weapon": "Braton",
            "enemy": "Lancer",
            "level": 50,
            "steelPath": false,
            "mods": [],
            "hitZone": "body",
            "critMode": "crit",
            "targetPrimed": false,
            "incarnonAdapterInstalled": false,
            "valenceElement": null,
            "valenceBonusPct": 0.0,
            "headshotMultiplier": 3.0,
            "samples": 1,
            "simulationSeconds": 1.0,
            "targetCount": 1,
            "attackMode": "default",
            "slamCapacitorCharges": 0,
            "heavyAttackComboMultiplier": 1.0,
            "loadoutBonuses": [{
                "source": "Madurai · Phoenix Talons Rank 4",
                "kind": "phoenixTalonsPct",
                "value": 30.0,
                "element": null,
                "chance": null
            }],
            "enemyArmorReductionPct": 0.0,
            "loadoutContext": {}
        });
        let request: BuildRequest = serde_json::from_value(request_json.clone())
            .expect("deserialize an unmodded Braton with max-rank Phoenix Talons");

        let result = build_result_from_database(request, &pinned_release_database()).unwrap();
        let crit_hit = result["simulation"]["runs"][0]["firstHitDamage"]
            .as_f64()
            .unwrap();
        assert!(
            (34.8..35.0).contains(&crit_hit),
            "unexpected first critical hit: {crit_hit}"
        );
        assert_eq!(
            result["case"]["loadoutBonusEffects"][0]["kind"],
            "phoenixTalonsPct"
        );

        request_json["critMode"] = json!("noncrit");
        let request: BuildRequest = serde_json::from_value(request_json)
            .expect("deserialize the non-critical reference case");
        let result = build_result_from_database(request, &pinned_release_database()).unwrap();
        let noncrit_hit = result["simulation"]["runs"][0]["firstHitDamage"]
            .as_f64()
            .unwrap();
        assert!(
            (21.7..22.0).contains(&noncrit_hit),
            "unexpected first non-critical hit: {noncrit_hit}"
        );
    }

    #[test]
    fn modded_braton_ember_emerald_reference_keeps_first_hit_and_status_inputs_aligned() {
        let mut request_json = json!({
            "weapon": "Braton",
            "enemy": "Lancer",
            "level": 220,
            "steelPath": false,
            "mods": [
                {"name": "Stormbringer", "rank": 5},
                {"name": "Infected Clip", "rank": 5},
                {"name": "Rifle Aptitude", "rank": 5},
                {"name": "Primed Shred", "rank": 10},
                {"name": "Hunter Track", "rank": 5},
                {"name": "Continuous Misery", "rank": 0}
            ],
            "hitZone": "body",
            "critMode": "noncrit",
            "targetPrimed": false,
            "incarnonAdapterInstalled": false,
            "valenceElement": null,
            "valenceBonusPct": 0.0,
            "headshotMultiplier": 3.0,
            "samples": 1,
            "simulationSeconds": 1.0,
            "targetCount": 1,
            "attackMode": "default",
            "slamCapacitorCharges": 0,
            "heavyAttackComboMultiplier": 1.0,
            "loadoutBonuses": [{
                "source": "Archon Shard 1 · Tauforged Emerald",
                "kind": "corrosiveStatusStackBonus",
                "value": 3.0,
                "element": null,
                "chance": null
            }],
            "enemyArmorReductionPct": 0.0,
            "loadoutContext": {"warframe": "Ember Prime"}
        });
        let request: BuildRequest = serde_json::from_value(request_json.clone())
            .expect("deserialize the recorded Braton status build");
        let noncrit = build_result_from_database(request, &pinned_release_database()).unwrap();
        let stats = &noncrit["case"]["weaponStats"][0];

        assert_eq!(noncrit["case"]["weapon"]["name"], "Braton");
        assert_eq!(noncrit["case"]["enemyProfile"]["level"], 220);
        assert_eq!(noncrit["case"]["enemyProfile"]["steelPath"], false);
        assert!((stats["finalStatusChance"].as_f64().unwrap() - 11.4).abs() < 1e-5);
        assert!(
            (stats["simulationStatusDurationMultiplier"]
                .as_f64()
                .unwrap()
                - 2.15)
                .abs()
                < 1e-5
        );
        assert!((stats["finalFireRate"].as_f64().unwrap() - 13.5625).abs() < 1e-5);
        assert!((stats["finalPunchThrough"].as_f64().unwrap() - 2.2).abs() < 1e-5);
        assert_eq!(stats["simulationCorrosiveStatusStackBonus"], 3.0);
        assert_eq!(
            noncrit["case"]["enemyConfig"]["armor"],
            noncrit["case"]["enemyProfile"]["scaledStats"]["armor"]
        );
        let noncrit_hit = noncrit["simulation"]["runs"][0]["firstHitDamage"]
            .as_f64()
            .unwrap();
        assert_eq!(noncrit_hit.round(), 15.0, "first body hit: {noncrit_hit}");

        request_json["critMode"] = json!("crit");
        let request: BuildRequest = serde_json::from_value(request_json)
            .expect("deserialize the critical Braton reference case");
        let crit = build_result_from_database(request, &pinned_release_database()).unwrap();
        let crit_hit = crit["simulation"]["runs"][0]["firstHitDamage"]
            .as_f64()
            .unwrap();
        assert_eq!(
            crit_hit.round(),
            23.0,
            "first critical body hit: {crit_hit}"
        );
    }

    #[test]
    fn build_result_command_path_builds_and_simulates_a_real_catalog_request() {
        let request: BuildRequest = serde_json::from_value(json!({
            "weapon": "Braton",
            "enemy": "Lancer",
            "level": 50,
            "steelPath": false,
            "mods": [{"name": "Serration", "rank": 10}],
            "hitZone": "body",
            "critMode": "normal",
            "targetPrimed": false,
            "incarnonAdapterInstalled": false,
            "valenceElement": null,
            "valenceBonusPct": 0.0,
            "headshotMultiplier": 2.0,
            "samples": 1,
            "simulationSeconds": 1.0,
            "attackMode": "default",
            "slamCapacitorCharges": 0,
            "heavyAttackComboMultiplier": 1.0,
            "loadoutBonuses": [
                {"source": "Emerald", "kind": "corrosiveStatusStackBonus", "value": 2.0, "element": null, "chance": null},
                {"source": "Tauforged Emerald", "kind": "corrosiveStatusStackBonus", "value": 3.0, "element": null, "chance": null}
            ],
            "enemyArmorReductionPct": 0.0,
            "loadoutContext": {}
        }))
        .expect("deserialize the same JSON shape sent by the Svelte screen");

        let result = build_result_from_database(request, indexed_database()).unwrap();
        assert_eq!(result["case"]["weapon"]["name"], "Braton");
        assert_eq!(
            result["case"]["weaponStats"][0]["simulationCorrosiveStatusStackBonus"],
            5.0
        );
        assert_eq!(result["simulation"]["runs"].as_array().unwrap().len(), 1);
        assert!(result["simulation"]["runs"][0]["debugLog"].is_array());
    }
}
