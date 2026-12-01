use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use tauri::{Manager, State};

struct AppState {
    data_root: PathBuf,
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
    companions: Vec<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModChoice {
    name: String,
    polarity: String,
    base_drain: i32,
    max_rank: u32,
    kind: String,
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
    headshot_multiplier: f64,
    samples: usize,
    attack_mode: String,
    slam_capacitor_charges: u8,
    heavy_attack_combo_multiplier: f64,
    loadout_bonuses: Vec<LoadoutBonus>,
    enemy_armor_reduction_pct: f64,
    loadout_context: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoadoutBonus {
    source: String,
    kind: String,
    value: f64,
    element: Option<String>,
}

#[tauri::command]
fn initial_data(state: State<'_, AppState>) -> Result<InitialData, String> {
    let root = &state.data_root;
    let weapons = native_warframe_sim::data::list_weapon_names(root)?;
    let enemies = native_warframe_sim::data::list_enemy_names(root)?;
    Ok(InitialData {
        weapons,
        primary_weapons: native_warframe_sim::data::list_weapon_names_for_slot(root, 1)?,
        secondary_weapons: native_warframe_sim::data::list_weapon_names_for_slot(root, 0)?,
        melee_weapons: native_warframe_sim::data::list_weapon_names_for_slot(root, 5)?,
        enemies,
        warframes: native_warframe_sim::data::list_warframe_names(root)?,
        companions: native_warframe_sim::data::list_companion_names(root)?,
    })
}

fn to_mod_choices(mods: Vec<Value>) -> Vec<ModChoice> {
    mods.into_iter()
        .filter_map(|m| {
            let name = m["name"].as_str()?;
            let kind = m["type"].as_str().unwrap_or("");
            let fusion = m["fusionLimit"].as_u64().unwrap_or(0) as u32;
            Some(ModChoice {
                name: name.into(),
                polarity: m["polarity"].as_str().unwrap_or("").into(),
                base_drain: m["baseDrain"].as_i64().unwrap_or(0) as i32,
                max_rank: fusion,
                kind: kind.into(),
            })
        })
        .collect()
}

#[tauri::command]
fn mods_for_weapon(weapon: String, state: State<'_, AppState>) -> Result<Vec<ModChoice>, String> {
    let mods = native_warframe_sim::data::list_mods_for_weapon(&state.data_root, &weapon)?;
    Ok(to_mod_choices(mods))
}

#[tauri::command]
fn weapon_profile(weapon: String, state: State<'_, AppState>) -> Result<Value, String> {
    native_warframe_sim::data::weapon_attack_profile(&state.data_root, &weapon)
}

#[tauri::command]
fn build_result(request: BuildRequest, state: State<'_, AppState>) -> Result<Value, String> {
    if request.level == 0 || request.level > 999 {
        return Err("Enemy level must be between 1 and 999".into());
    }
    let mod_specs = request
        .mods
        .iter()
        .map(|m| format!("{}={}", m.name, m.rank))
        .collect::<Vec<_>>();
    let mut case = native_warframe_sim::data::make_weapon_case_for_attack_with_mechanics(
        &state.data_root,
        &request.weapon,
        &request.enemy,
        request.level,
        request.steel_path,
        0.05,
        &request.attack_mode,
        request.slam_capacitor_charges,
        request.heavy_attack_combo_multiplier,
        &mod_specs,
    )?;
    apply_loadout_effects(
        &mut case,
        &request.loadout_bonuses,
        request.enemy_armor_reduction_pct,
    )?;
    case["loadoutContext"] = request.loadout_context;
    let stats = case["weaponStats"]
        .as_array_mut()
        .and_then(|a| a.first_mut())
        .ok_or("engine produced no weapon stats")?;
    match request.crit_mode.as_str() {
        "noncrit" => stats["finalCritChance"] = json!(0.0),
        "crit" => stats["finalCritChance"] = json!(100.0),
        _ => {}
    }
    let enemy = case["enemyConfig"]
        .as_object_mut()
        .ok_or("engine produced no enemy config")?;
    let is_headshot = request.hit_zone == "head";
    enemy.insert(
        "headshotMultiplier".into(),
        json!(if is_headshot {
            request.headshot_multiplier.max(1.0)
        } else {
            1.0
        }),
    );
    case["simulationParams"]["headshotChance"] = json!(if is_headshot { 1.0 } else { 0.0 });
    let simulation =
        native_warframe_sim::simulate_batch(&case, request.samples.clamp(1, 100), 20261130)?;
    Ok(json!({ "case": case, "simulation": simulation }))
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
    let mut extra_crit_damage_pct = 0.0;
    let mut extra_crit_damage_flat = 0.0;
    let mut extra_faction_damage_pct = 0.0;
    let mut extra_status_pct = 0.0;
    let mut extra_fire_rate_pct = 0.0;
    let mut extra_multishot_pct = 0.0;
    let mut elemental_bonuses = Vec::new();
    let mut sources = Vec::new();
    for bonus in bonuses {
        if !bonus.value.is_finite() || bonus.value.abs() > 10_000.0 {
            return Err(format!("{} has an invalid bonus value", bonus.source));
        }
        if bonus.value == 0.0 {
            continue;
        }
        sources.push(json!({"source":bonus.source,"kind":bonus.kind,"value":bonus.value,"element":bonus.element}));
        match bonus.kind.as_str() {
            "damagePct" => extra_damage_pct += bonus.value,
            "critChanceFlat" => extra_crit_chance += bonus.value,
            "critDamagePct" => extra_crit_damage_pct += bonus.value,
            "critDamageFlat" => extra_crit_damage_flat += bonus.value,
            "factionDamagePct" => extra_faction_damage_pct += bonus.value,
            "statusChancePct" => extra_status_pct += bonus.value,
            "fireRatePct" => extra_fire_rate_pct += bonus.value,
            "multishotPct" => extra_multishot_pct += bonus.value,
            "elementalPct" => {
                let element = bonus
                    .element
                    .as_deref()
                    .filter(|value| matches!(
                        *value,
                        "Heat" | "Cold" | "Electricity" | "Toxin" | "Blast" | "Corrosive" | "Gas" | "Magnetic" | "Radiation" | "Viral"
                    ))
                    .ok_or_else(|| format!("{} needs a valid elemental damage type", bonus.source))?;
                elemental_bonuses.push((element.to_string(), bonus.value));
            }
            _ => return Err(format!("{} uses an unknown loadout bonus type", bonus.source)),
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
    }
    stats["moddedBaseDamage"] = json!(current_base * weapon_damage_ratio);
    stats["base_damage"] = json!(stats["finalDamageTypes"]
        .as_object()
        .into_iter()
        .flat_map(|types| types.values())
        .filter_map(Value::as_f64)
        .sum::<f64>());
    stats["totalFinalDamage"] = stats["base_damage"].clone();
    stats["finalCritChance"] = json!(stats["finalCritChance"].as_f64().unwrap_or(0.0) + extra_crit_chance);
    stats["relativeCritDamageBonus"] = json!(stats["relativeCritDamageBonus"].as_f64().unwrap_or(0.0) + extra_crit_damage_pct / 100.0);
    stats["flatCritDamageBonus"] = json!(extra_crit_damage_flat);
    let base_crit = stats["baseCritMultiplier"].as_f64().unwrap_or(1.0);
    stats["finalCritMultiplier"] = json!(base_crit * (1.0 + stats["relativeCritDamageBonus"].as_f64().unwrap_or(0.0)) + extra_crit_damage_flat);
    stats["finalStatusChance"] = json!(stats["finalStatusChance"].as_f64().unwrap_or(0.0) * (1.0 + extra_status_pct / 100.0));
    stats["simulationPerProjectileStatusChance"] = stats["finalStatusChance"].clone();
    stats["finalFireRate"] = json!(stats["finalFireRate"].as_f64().unwrap_or(0.0) * (1.0 + extra_fire_rate_pct / 100.0));
    stats["finalMultishot"] = json!(stats["finalMultishot"].as_f64().unwrap_or(1.0) * (1.0 + extra_multishot_pct / 100.0));
    stats["simulationFactionDamageBonus"] = json!(extra_faction_damage_pct / 100.0);

    case["simulationParams"]["slamCapacitorMultiplier"] = json!(capacitor_ratio);
    case["attackProfile"]["slamCapacitorDamageMultiplier"] = json!(capacitor_ratio);
    case["attackProfile"]["effectiveBaseDamage"] = json!(attack_base * (damage_factor + capacitor_bonus));
    case["loadoutBonusEffects"] = json!(sources);
    let armor_ratio = 1.0 - enemy_armor_reduction_pct / 100.0;
    case["enemyConfig"]["armor"] = json!(case["enemyConfig"]["armor"].as_f64().unwrap_or(0.0) * armor_ratio);
    case["enemyProfile"]["scaledStats"]["armor"] = case["enemyConfig"]["armor"].clone();
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let bundled = app.path().resource_dir()?.join("engine-data");
            let development = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../rust-engine");
            let data_root = if bundled.join("data/normalized/catalog.json").exists() {
                bundled
            } else {
                development
            };
            app.manage(AppState { data_root });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            initial_data,
            mods_for_weapon,
            weapon_profile,
            build_result
        ])
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}
