use polaria_engine::{data, database, simulate_batch};
use serde_json::Value;
use std::{path::Path, path::PathBuf, sync::OnceLock};

fn indexed_db() -> &'static Path {
    static DB: OnceLock<PathBuf> = OnceLock::new();
    DB.get_or_init(|| {
        std::env::var_os("POLARIA_DATA_DB")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/release/polaria-data.sqlite3")
            })
    })
}

fn pinned_release_db() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/release/polaria-data.sqlite3")
}

fn make_case(
    weapon: &str,
    attack: &str,
    seconds: f64,
    valence: Option<(&str, f64)>,
    charges: u8,
) -> Result<Value, String> {
    make_case_with_mods(weapon, attack, seconds, valence, charges, &[])
}

fn make_case_with_mods(
    weapon: &str,
    attack: &str,
    seconds: f64,
    valence: Option<(&str, f64)>,
    charges: u8,
    mods: &[String],
) -> Result<Value, String> {
    let (element, bonus) = valence
        .map(|(element, bonus)| (Some(element), bonus))
        .unwrap_or((None, 0.0));
    data::make_weapon_case_for_attack_with_valence_db(
        indexed_db(),
        weapon,
        "Lancer",
        220,
        true,
        seconds,
        attack,
        charges,
        1.0,
        element,
        bonus,
        mods,
    )
}

fn damage_types(case: &Value) -> &serde_json::Map<String, Value> {
    case["weaponStats"][0]["finalDamageTypes"]
        .as_object()
        .expect("weapon damage profile")
}

fn status_case(
    element: &str,
    status_chance_pct: f64,
    seconds: f64,
    corrosive_stack_bonus: f64,
) -> Value {
    let mut case = make_case("Braton", "default", seconds, None, 0).unwrap();
    let stats = &mut case["weaponStats"][0];
    stats["finalDamageTypes"] = serde_json::json!({element: 1000.0});
    stats["moddedBaseDamage"] = Value::from(1000.0);
    stats["finalFireRate"] = Value::from(10.0);
    stats["realMagazineSize"] = Value::from(1000.0);
    stats["finalCritChance"] = Value::from(0.0);
    stats["simulationPerProjectileStatusChance"] = Value::from(status_chance_pct);
    stats["simulationCorrosiveStatusStackBonus"] = Value::from(corrosive_stack_bonus);
    case["enemyConfig"]["hp"] = Value::from(1_000_000_000.0);
    case["enemyConfig"]["shields"] = Value::from(0.0);
    case["enemyConfig"]["overguard"] = Value::from(0.0);
    case["enemyConfig"]["armor"] = Value::from(1000.0);
    case["simulationParams"]["maxTime"] = Value::from(seconds);
    case["generateDebugLog"] = Value::Bool(true);
    case
}

fn debug_events<'a>(simulation: &'a Value, kind: &str) -> Vec<&'a Value> {
    simulation["runs"][0]["debugLog"]
        .as_array()
        .expect("debug log is enabled")
        .iter()
        .filter(|event| event["kind"] == kind)
        .collect()
}

#[test]
fn ordinary_braton_has_no_adversary_bonus_and_builds_from_sqlite() {
    let case = make_case("Braton", "default", 10.0, None, 0).unwrap();
    assert_eq!(case["weapon"]["name"], "Braton");
    assert_eq!(case["enemyProfile"]["name"], "Lancer");
    assert_eq!(case["attackProfile"]["isContinuousBeam"], false);
    assert!((case["weaponStats"][0]["moddedBaseDamage"].as_f64().unwrap() - 24.0).abs() < 1e-5);
    assert!(make_case("Braton", "default", 10.0, Some(("Toxin", 60.0)), 0).is_err());
}

#[test]
fn primed_shred_and_status_duration_mods_do_not_block_braton_simulation() {
    let mods = [
        "Stormbringer=5",
        "Infected Clip=5",
        "Rifle Aptitude=5",
        "Primed Shred=10",
        "Hunter Track=5",
        "Continuous Misery=0",
    ]
    .map(str::to_string);
    let case = data::make_weapon_case_for_attack_with_valence_db(
        indexed_db(),
        "Braton",
        "Lancer",
        220,
        false,
        10.0,
        "default",
        0,
        1.0,
        None,
        0.0,
        &mods,
    )
    .expect("the screenshot's Braton build should produce a simulation case");

    let stats = &case["weaponStats"][0];
    assert!((stats["finalFireRate"].as_f64().unwrap() - 13.5625).abs() < 1e-6);
    assert!((stats["finalPunchThrough"].as_f64().unwrap() - 2.2).abs() < 1e-6);
    assert_eq!(stats["simulationStatusDurationMultiplier"], 2.15);

    simulate_batch(&case, 3, 20261204)
        .expect("the screenshot's Braton build should run through the damage simulator");
}

#[test]
fn sacrificial_set_mods_apply_their_set_bonus_to_exalted_umbra_blade() {
    let mods = ["Sacrificial Pressure=10", "Sacrificial Steel=10"].map(str::to_string);
    let mut case = make_case_with_mods("Exalted Umbra Blade", "combo", 1.0, None, 0, &mods)
        .expect("the Sacrificial set should be supported on Exalted Umbra Blade");
    let stats = &case["weaponStats"][0];

    assert!((stats["moddedBaseDamage"].as_f64().unwrap() - 35.0 * 2.375).abs() < 1e-6);
    let base_crit_chance = case["weapon"]["criticalChance"].as_f64().unwrap() * 100.0;
    assert!((stats["finalCritChance"].as_f64().unwrap() - base_crit_chance * 3.75).abs() < 1e-6);
    assert!((stats["simulationSentientDamageBonus"].as_f64().unwrap() - 1.325).abs() < 1e-9);

    // The Sentient-only bonus must be conditional; compare otherwise identical
    // deterministic runs with the set bonus disabled for the control.
    case["enemyConfig"]["faction"] = Value::String("Sentient".into());
    case["enemyConfig"]["armor"] = Value::from(0.0);
    case["enemyConfig"]["shields"] = Value::from(0.0);
    case["enemyConfig"]["overguard"] = Value::from(0.0);
    let mut without_sentient_bonus = case.clone();
    without_sentient_bonus["weaponStats"][0]["simulationSentientDamageBonus"] = Value::from(0.0);
    let with_bonus = simulate_batch(&case, 1, 20261204).unwrap()["runs"][0]["firstHitDamage"]
        .as_f64()
        .unwrap();
    let without_bonus =
        simulate_batch(&without_sentient_bonus, 1, 20261204).unwrap()["runs"][0]["firstHitDamage"]
            .as_f64()
            .unwrap();
    assert!((with_bonus / without_bonus - 2.325).abs() < 1e-6);
}

#[test]
fn unmodded_braton_reference_uses_the_pinned_release_and_simulates() {
    let pinned_db = pinned_release_db();
    let case = data::make_weapon_case_for_attack_with_valence_db(
        &pinned_db,
        "Braton",
        "Lancer",
        50,
        false,
        10.0,
        "default",
        0,
        1.0,
        None,
        0.0,
        &[],
    )
    .unwrap();

    assert_eq!(database::status(&pinned_db).unwrap().schema_version, 5);
    assert!(case["equippedMods"].as_array().unwrap().is_empty());
    assert_eq!(case["weapon"]["name"], "Braton");
    assert!((case["weapon"]["baseDamageTotal"].as_f64().unwrap() - 24.0).abs() < 1e-5);
    let weapon_stats = &case["weaponStats"][0];
    assert_eq!(weapon_stats["finalCritChance"], 12.0);
    assert_eq!(weapon_stats["finalCritMultiplier"], 1.6);
    assert!((weapon_stats["finalStatusChance"].as_f64().unwrap() - 6.0).abs() < 1e-5);
    assert_eq!(weapon_stats["finalFireRate"], 8.75);
    assert_eq!(weapon_stats["magazineSize"], 45.0);
    assert_eq!(weapon_stats["reloadTime"], 2.0);
    assert_eq!(case["enemyProfile"]["name"], "Lancer");
    assert_eq!(case["enemyProfile"]["level"], 50);
    assert_eq!(case["enemyProfile"]["steelPath"], false);
    assert!(
        (case["enemyProfile"]["scaledStats"]["health"]
            .as_f64()
            .unwrap()
            - 5845.220703125)
            .abs()
            < 1e-4
    );
    assert!(
        (case["enemyProfile"]["scaledStats"]["armor"]
            .as_f64()
            .unwrap()
            - 553.746337890625)
            .abs()
            < 1e-4
    );

    let simulation = simulate_batch(&case, 30, 20261130).unwrap();
    assert_eq!(simulation["runs"].as_array().unwrap().len(), 30);
    assert!((simulation["meanDps"].as_f64().unwrap() - 133.73248299603517).abs() < 1e-9);
    assert!(
        (simulation["runs"][0]["firstHitDamage"].as_f64().unwrap() - 27.403086269528814).abs()
            < 1e-9
    );
}

#[test]
fn warframe_stats_are_loaded_from_schema_v5_catalog() {
    let version = database::status(indexed_db()).unwrap().schema_version;
    let stats = data::list_warframe_stats_db(indexed_db());
    if version >= 5 {
        let stats = stats.unwrap();
        assert_eq!(stats.as_object().unwrap().len(), 119);
        assert_eq!(stats["Nova Prime"]["health"], 270);
        assert_eq!(stats["Nova Prime"]["shield"], 270);
        assert_eq!(stats["Nova Prime"]["energy"], 215);
        assert_eq!(stats["Nova Prime"]["sprintSpeed"], 1.2);
    } else {
        assert!(
            stats.is_err(),
            "pre-v5 artifacts use the compatibility fallback"
        );
    }
}

#[test]
fn galvanized_multishot_variants_stack_from_kills_and_decay_after_timeout() {
    for (weapon, mod_name, max_stacks) in [
        ("Braton", "Galvanized Chamber", 5),
        ("Lato", "Galvanized Diffusion", 4),
        ("Strun", "Galvanized Hell", 4),
    ] {
        let mod_spec = [format!("{mod_name}=10")];
        let mut case = make_case_with_mods(weapon, "default", 5.0, None, 0, &mod_spec).unwrap();
        case["enemyConfig"]["hp"] = Value::from(1.0);
        case["enemyConfig"]["armor"] = Value::from(0.0);
        case["simulationParams"]["targetCount"] = Value::from(6);

        assert_eq!(
            case["equippedMods"][0]["conditionalEffects"][0]["valuePct"],
            30.0
        );
        assert_eq!(
            case["equippedMods"][0]["conditionalEffects"][0]["maxStacks"],
            max_stacks
        );
        let built = simulate_batch(&case, 1, 20261204).unwrap();
        assert_eq!(built["runs"][0]["killTriggeredMultishotStacks"], max_stacks);
        assert_eq!(built["runs"][0]["targetsKilled"], 6);

        let mut no_kill_bonus = case.clone();
        no_kill_bonus["equippedMods"][0]["conditionalEffects"][0]["maxStacks"] = Value::from(0);
        let without_stacks = simulate_batch(&no_kill_bonus, 1, 20261204).unwrap();
        assert!(
            built["runs"][0]["avgRawPerShot"].as_f64().unwrap()
                > without_stacks["runs"][0]["avgRawPerShot"].as_f64().unwrap(),
            "{mod_name} stacks should increase raw shot damage through additional Multishot"
        );

        case["simulationParams"]["maxTime"] = Value::from(30.0);
        let expired = simulate_batch(&case, 1, 20261204).unwrap();
        assert_eq!(
            expired["runs"][0]["killTriggeredMultishotStacks"],
            max_stacks - 1
        );
    }
}

#[test]
fn compatible_mod_records_include_pinned_artwork_and_rank_details() {
    let mods = data::list_mods_for_weapon_db(indexed_db(), "Braton").unwrap();
    let serration = mods
        .iter()
        .find(|mod_record| mod_record["name"] == "Serration")
        .expect("canonical Serration is listed for Braton");
    assert_eq!(serration["rarity"], "UNCOMMON");
    assert!(serration["imageUrl"].as_str().unwrap().starts_with(
        "https://content.warframe.com/PublicExport/Lotus/Interface/Cards/Images/Rifle/"
    ));
    assert!(
        serration["imageUrl"]
            .as_str()
            .unwrap()
            .contains("RifleDamageAmountMod.jpg!")
    );
    assert_eq!(serration["rankStats"][10][0], "+165% Damage");
}

#[test]
fn elemental_mod_pairs_form_the_six_combined_damage_types() {
    let pairs = [
        ("Hellfire", "Heat", "Cryo Rounds", "Cold", "Blast"),
        (
            "Hellfire",
            "Heat",
            "Stormbringer",
            "Electricity",
            "Radiation",
        ),
        ("Hellfire", "Heat", "Infected Clip", "Toxin", "Gas"),
        (
            "Cryo Rounds",
            "Cold",
            "Stormbringer",
            "Electricity",
            "Magnetic",
        ),
        ("Cryo Rounds", "Cold", "Infected Clip", "Toxin", "Viral"),
        (
            "Stormbringer",
            "Electricity",
            "Infected Clip",
            "Toxin",
            "Corrosive",
        ),
    ];
    for (first, first_type, second, second_type, combined) in pairs {
        let case = make_case_with_mods(
            "Braton",
            "default",
            1.0,
            None,
            0,
            &[format!("{first}=0"), format!("{second}=0")],
        )
        .unwrap_or_else(|error| panic!("{first} + {second}: {error}"));
        assert!(
            damage_types(&case).contains_key(combined),
            "{first} + {second} should form {combined}"
        );
        assert!(!damage_types(&case).contains_key(first_type));
        assert!(!damage_types(&case).contains_key(second_type));
    }
}

#[test]
fn elemental_combination_order_follows_mod_slots_and_innate_elements() {
    let case = make_case_with_mods(
        "Amprex",
        "default",
        1.0,
        None,
        0,
        &[
            "Stormbringer=0".into(),
            "Cryo Rounds=0".into(),
            "Hellfire=0".into(),
        ],
    )
    .unwrap();
    let types = damage_types(&case);
    assert!(
        types.contains_key("Magnetic"),
        "Electricity is pulled to the Stormbringer slot, then combines with Cold"
    );
    assert!(types.contains_key("Heat"));
    assert!(!types.contains_key("Electricity"));
    assert!(!types.contains_key("Blast"));
}

#[test]
fn combined_damage_types_determine_status_proc_types() {
    let mut case = make_case_with_mods(
        "Braton",
        "default",
        3.0,
        None,
        0,
        &["Cryo Rounds=0".into(), "Infected Clip=0".into()],
    )
    .unwrap();
    assert!(damage_types(&case).contains_key("Viral"));
    assert!(!damage_types(&case).contains_key("Cold"));
    assert!(!damage_types(&case).contains_key("Toxin"));
    case["weaponStats"][0]["simulationPerProjectileStatusChance"] = Value::from(100.0);
    let simulation = simulate_batch(&case, 3, 8128).unwrap();
    let proc_events = simulation["runs"][0]["debugLog"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "Status Proc")
        .collect::<Vec<_>>();
    assert!(!proc_events.is_empty());
    assert!(
        proc_events
            .iter()
            .all(|event| event["status"] != "Cold" && event["status"] != "Toxin")
    );
}

#[test]
fn viral_status_doubles_health_damage_on_hits_after_first_proc() {
    let case = status_case("Viral", 100.0, 0.3, 0.0);
    let simulation = simulate_batch(&case, 1, 20261203).unwrap();
    let hits = debug_events(&simulation, "Projectile Hit");
    assert!(hits.len() >= 3);
    let first = hits[0]["damage"].as_f64().unwrap();
    let second = hits[1]["damage"].as_f64().unwrap();
    assert!(
        (second / first - 2.0).abs() < 1e-8,
        "first hit {first}, second hit {second}"
    );
}

#[test]
fn tau_status_stacks_raise_later_status_proc_count() {
    let case = status_case("Tau", 50.0, 8.0, 0.0);
    let simulation = simulate_batch(&case, 1, 8128).unwrap();
    let hits = debug_events(&simulation, "Projectile Hit");
    let procs = debug_events(&simulation, "Status Proc");
    let early = hits
        .iter()
        .filter(|event| event["time"].as_f64().unwrap() < 2.0)
        .filter(|event| event["status"] == "Tau")
        .count();
    let late = hits
        .iter()
        .filter(|event| event["time"].as_f64().unwrap() >= 4.0)
        .filter(|event| event["status"] == "Tau")
        .count();
    assert!(
        late > early,
        "Tau stacks should raise later proc probability; early={early}, late={late}"
    );
    assert!(!procs.is_empty());
}

#[test]
fn emerald_corrosive_stack_bonus_reaches_full_strip_after_fourteen_procs() {
    let ordinary_case = status_case("Corrosive", 100.0, 1.8, 0.0);
    let emerald_case = status_case("Corrosive", 100.0, 1.8, 4.0);
    let ordinary = simulate_batch(&ordinary_case, 1, 20261203).unwrap();
    let emerald = simulate_batch(&emerald_case, 1, 20261203).unwrap();
    let ordinary_hits = debug_events(&ordinary, "Projectile Hit");
    let emerald_hits = debug_events(&emerald, "Projectile Hit");
    assert!(ordinary_hits.len() >= 15 && emerald_hits.len() >= 15);
    let ordinary_last = ordinary_hits[14]["damage"].as_f64().unwrap();
    let emerald_last = emerald_hits[14]["damage"].as_f64().unwrap();
    assert!(
        emerald_last > ordinary_last * 1.3,
        "14-stack Emerald Corrosive should strip 100% armor; ordinary={ordinary_last}, Emerald={emerald_last}"
    );
    assert_eq!(
        debug_events(&emerald, "Status Proc")
            .iter()
            .filter(|event| event["status"] == "Corrosive")
            .count(),
        18
    );
}

#[test]
fn tauforged_emerald_corrosive_bonus_caps_at_thirteen_stacks_and_98_percent_strip() {
    let case = status_case("Corrosive", 100.0, 1.8, 3.0);
    let simulation = simulate_batch(&case, 1, 20261204).unwrap();
    let hits = debug_events(&simulation, "Projectile Hit");
    let procs = debug_events(&simulation, "Status Proc");

    assert!(hits.len() >= 15);
    assert_eq!(
        procs
            .iter()
            .filter(|event| event["status"] == "Corrosive")
            .count(),
        18
    );
    // A Tauforged Emerald adds three maximum Corrosive stacks: 13 stacks
    // remove 98% armor. The fourteenth proc refreshes the cap; it does not
    // grant the extra stack needed for a full strip.
    let remaining_armor = 1000.0 * 0.02;
    let armor_factor = 1.0 - 0.9 * (remaining_armor / 2700.0_f64).sqrt();
    let expected_damage = 1000.0 * 1.5 * armor_factor;
    let fourteenth_hit = hits[13]["damage"].as_f64().unwrap();
    assert!(
        (fourteenth_hit - expected_damage).abs() < 1e-6,
        "14th hit should see 98% strip: expected {expected_damage}, got {fourteenth_hit}"
    );
    assert!(
        fourteenth_hit < 1500.0,
        "13 stacks should leave armor; got damage {fourteenth_hit}"
    );
}

#[test]
fn modded_braton_tauforged_emerald_post_strip_hits_match_in_game_rounding() {
    let mods = [
        "Stormbringer=5",
        "Infected Clip=5",
        "Rifle Aptitude=5",
        "Primed Shred=10",
        "Hunter Track=5",
        "Continuous Misery=0",
    ]
    .map(str::to_string);
    let mut case = data::make_weapon_case_for_attack_with_valence_db(
        indexed_db(),
        "Braton",
        "Lancer",
        220,
        false,
        1.1,
        "default",
        0,
        1.0,
        None,
        0.0,
        &mods,
    )
    .expect("the recorded modded Braton setup should produce a simulation case");
    case["weaponStats"][0]["simulationCorrosiveStatusStackBonus"] = Value::from(3.0);
    case["weaponStats"][0]["finalCritChance"] = Value::from(0.0);
    case["attackProfile"]["forcedProcs"] = serde_json::json!(["Corrosive"]);
    case["generateDebugLog"] = Value::Bool(true);

    // The test forces one Corrosive proc per shot so the fourteenth hit sees
    // the 13-stack/98%-strip state shown in the user's recording.
    let noncrit = simulate_batch(&case, 1, 20261204).unwrap();
    let hits = debug_events(&noncrit, "Projectile Hit");
    assert!(hits.len() >= 14);
    let noncrit_post_strip = hits[13]["damage"].as_f64().unwrap();
    assert_eq!(noncrit_post_strip.round(), 83.0);

    case["weaponStats"][0]["finalCritChance"] = Value::from(100.0);
    let crit = simulate_batch(&case, 1, 20261204).unwrap();
    let hits = debug_events(&crit, "Projectile Hit");
    assert!(hits.len() >= 14);
    let crit_post_strip = hits[13]["damage"].as_f64().unwrap();
    assert_eq!(crit_post_strip.round(), 133.0);
}

#[test]
fn dot_status_family_generates_ticks_and_non_dot_statuses_do_not() {
    for element in ["Slash", "Heat", "Toxin", "Electricity", "Gas"] {
        let simulation = simulate_batch(&status_case(element, 100.0, 2.0, 0.0), 1, 1234).unwrap();
        assert!(
            !debug_events(&simulation, &format!("{element} DoT")).is_empty(),
            "{element} should produce a damage-over-time event"
        );
    }
    for element in ["Viral", "Corrosive", "Magnetic", "Tau"] {
        let simulation = simulate_batch(&status_case(element, 100.0, 2.0, 0.0), 1, 1234).unwrap();
        assert!(
            debug_events(&simulation, &format!("{element} DoT")).is_empty(),
            "{element} should not create a damage-over-time event"
        );
    }
}

#[test]
fn named_loadout_storage_roundtrips_overwrites_and_deletes() {
    let path = std::env::temp_dir().join(format!(
        "polaria-user-db-{}-{}.sqlite3",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let original = serde_json::json!({"version":1,"primary":"Braton","mods":["Serration"]});
    database::save_build(&path, "Regression Save Slot", &original).unwrap();
    assert_eq!(
        database::load_build(&path, "regression save slot").unwrap(),
        original
    );

    let updated = serde_json::json!({"version":1,"primary":"Tenet Glaxion","mods":[]});
    database::save_build(&path, "REGRESSION SAVE SLOT", &updated).unwrap();
    assert_eq!(
        database::load_build(&path, "Regression Save Slot").unwrap(),
        updated
    );
    assert!(
        database::list_saved_builds(&path)
            .unwrap()
            .iter()
            .any(|entry| entry.name == "REGRESSION SAVE SLOT")
    );
    assert!(database::delete_build(&path, "Regression Save Slot").unwrap());
    assert!(database::load_build(&path, "Regression Save Slot").is_err());
    assert!(database::save_build(&path, "   ", &original).is_err());
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(path.with_extension("sqlite3-shm"));
}

#[test]
fn weapon_arcane_records_and_rank_stats_are_loaded_from_sqlite() {
    let path = indexed_db();
    for (slot, name, expected_effect) in [
        ("primary", "Primary Merciless", "30% Damage"),
        ("secondary", "Secondary Deadhead", "120% Damage"),
        ("melee", "Melee Exposure", "60% Corrosive Damage"),
    ] {
        let options = database::weapon_arcane_options(path, slot).unwrap();
        let arcane = options
            .iter()
            .find(|arcane| arcane["name"] == name)
            .unwrap_or_else(|| panic!("{name} missing from indexed {slot} Arcanes"));
        assert!(
            arcane["rankStats"][5][0]
                .as_str()
                .unwrap()
                .contains(expected_effect)
        );
    }
    let expected_counts = [("primary", 15), ("secondary", 17), ("melee", 12)];
    for (slot, count) in expected_counts {
        let options = database::weapon_arcane_options(path, slot).unwrap();
        assert_eq!(options.len(), count, "unexpected {slot} Arcane inventory");
    }
    let primary = database::weapon_arcane_options(path, "primary").unwrap();
    let bow_arcane = primary
        .iter()
        .find(|arcane| arcane["name"] == "Longbow Sharpshot")
        .expect("Bow-only Primary Arcane is indexed");
    assert_eq!(bow_arcane["weaponCompatibility"], "bow");
    let shotgun_arcane = primary
        .iter()
        .find(|arcane| arcane["name"] == "Shotgun Vendetta")
        .expect("Shotgun-only Primary Arcane is indexed");
    assert_eq!(shotgun_arcane["weaponCompatibility"], "shotgun");
    let secondary = database::weapon_arcane_options(path, "secondary").unwrap();
    assert!(
        secondary
            .iter()
            .any(|arcane| arcane["name"] == "Cascadia Flare")
    );
    assert!(
        secondary
            .iter()
            .any(|arcane| arcane["name"] == "Conjunction Voltage")
    );
    let indexed = database::search(path, "Primary Merciless", Some("arcane"), 10).unwrap();
    assert!(
        indexed
            .iter()
            .any(|entry| entry.name == "Primary Merciless")
    );
}

#[test]
fn weapon_profiles_include_category_metadata_for_subtype_arcane_compatibility() {
    let path = indexed_db();
    let paris = data::weapon_attack_profile_db(path, "Paris Prime").unwrap();
    assert_eq!(paris["weaponClass"], "Bow");
    assert!(paris["weaponUniqueName"].as_str().unwrap().contains("Bows"));
    let cedo = data::weapon_attack_profile_db(path, "Cedo").unwrap();
    assert_eq!(cedo["weaponClass"], "Shotgun");
    let plasmor = data::weapon_attack_profile_db(path, "Tenet Arca Plasmor").unwrap();
    assert_eq!(plasmor["weaponClass"], "Shotgun");
}

#[test]
fn tenet_flux_rifle_keeps_valence_damage_as_its_own_type() {
    let case = make_case("Tenet Flux Rifle", "default", 1.0, Some(("Toxin", 60.0)), 0).unwrap();
    let types = damage_types(&case);
    assert!((types["Toxin"].as_f64().unwrap() - 13.2).abs() < 1e-4);
    assert!((case["weaponStats"][0]["moddedBaseDamage"].as_f64().unwrap() - 35.2).abs() < 1e-4);
    assert!(!types.contains_key("Viral"));
}

#[test]
fn tenet_glaxion_combines_cold_and_toxin_into_viral_and_simulates_beam_ticks() {
    let mut case = make_case("Tenet Glaxion", "default", 2.0, Some(("Toxin", 60.0)), 0).unwrap();
    let types = damage_types(&case);
    assert_eq!(types.len(), 1);
    assert!((types["Viral"].as_f64().unwrap() - 54.4).abs() < 1e-4);
    assert!(case["attackProfile"]["isContinuousBeam"].as_bool().unwrap());
    assert!((case["weaponStats"][0]["ammoConsumption"].as_f64().unwrap() - 0.5).abs() < 1e-5);
    case["weaponStats"][0]["simulationPerProjectileStatusChance"] = Value::from(100.0);
    let simulation = simulate_batch(&case, 1, 481516).unwrap();
    let run = &simulation["runs"][0];
    assert!(run["avgDps"].as_f64().unwrap() > 0.0);
    assert_eq!(run["avgDotPerShot"], 0.0);
    let proc_events = run["debugLog"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "Status Proc")
        .collect::<Vec<_>>();
    assert!(!proc_events.is_empty());
    assert!(proc_events.iter().all(|event| event["status"] == "Viral"));
}

#[test]
fn beam_multishot_mod_changes_copies_per_tick_without_changing_beam_identity() {
    let mods = ["Split Chamber=0".to_string()];
    let case = make_case_with_mods(
        "Tenet Glaxion",
        "default",
        1.0,
        Some(("Toxin", 60.0)),
        0,
        &mods,
    )
    .unwrap();
    assert!(case["attackProfile"]["isContinuousBeam"].as_bool().unwrap());
    assert!((case["weaponStats"][0]["finalMultishot"].as_f64().unwrap() - 1.15).abs() < 1e-4);
    assert!(
        (case["weaponStats"][0]["simulationPerProjectileStatusChance"]
            .as_f64()
            .unwrap()
            - 40.0)
            .abs()
            < 1e-4
    );
}

#[test]
fn kuva_karak_valence_adds_damage_without_replacing_physical_types() {
    let case = make_case("Kuva Karak", "default", 1.0, Some(("Cold", 60.0)), 0).unwrap();
    let types = damage_types(&case);
    assert!(types.contains_key("Impact"));
    assert!(types.contains_key("Puncture"));
    assert!(types.contains_key("Slash"));
    assert!((types["Cold"].as_f64().unwrap() - 13.8).abs() < 1e-4);
}

#[test]
fn coda_tysis_keeps_innate_corrosive_separate_from_toxin_bonus() {
    let case = make_case("Coda Tysis", "default", 1.0, Some(("Toxin", 60.0)), 0).unwrap();
    let types = damage_types(&case);
    assert!((types["Corrosive"].as_f64().unwrap() - 59.0).abs() < 1e-4);
    assert!((types["Toxin"].as_f64().unwrap() - 81.0).abs() < 1e-4);
}

#[test]
fn soma_prime_incarnon_profile_preserves_form_multishot_and_damage() {
    let case = make_case("Soma Prime", "incarnon_form", 1.0, None, 0).unwrap();
    assert_eq!(case["attackProfile"]["id"], "incarnon_form");
    assert_eq!(case["attackProfile"]["isIncarnon"], true);
    assert!((case["weaponStats"][0]["finalMultishot"].as_f64().unwrap() - 8.0).abs() < 1e-5);
    assert!((case["weaponStats"][0]["moddedBaseDamage"].as_f64().unwrap() - 18.0).abs() < 1e-5);
}

#[test]
fn arca_titron_heavy_slam_applies_charges_and_radius() {
    let case = make_case("Arca Titron", "heavy_slam_radial", 1.0, None, 5).unwrap();
    assert_eq!(case["attackProfile"]["isSlam"], true);
    assert_eq!(case["attackProfile"]["isHeavyAttack"], true);
    assert_eq!(
        case["weaponStats"][0]["finalDamageTypes"]["Electricity"],
        1080.0
    );
    assert!((case["attackProfile"]["effectiveRadius"].as_f64().unwrap() - 20.0).abs() < 1e-5);
    assert!(
        (case["attackProfile"]["slamCapacitorDamageMultiplier"]
            .as_f64()
            .unwrap()
            - 13.5)
            .abs()
            < 1e-5
    );
}

#[test]
fn condition_overload_rank_five_is_exposed_as_per_status_target_bonus() {
    let mods = ["Condition Overload=5".to_string()];
    let case = make_case_with_mods("Exalted Umbra Blade", "combo", 1.0, None, 0, &mods).unwrap();
    let conditional = case["equippedMods"][0]["conditionalEffects"]
        .as_array()
        .expect("Condition Overload conditional metadata");
    assert_eq!(conditional.len(), 1);
    assert_eq!(conditional[0]["kind"], "conditionOverloadPctPerStatusType");
    assert_eq!(conditional[0]["valuePct"], 80.0);
}

#[test]
fn melee_elementalist_modifies_heavy_attack_wind_up_without_blocking_preview() {
    let mods = ["Melee Elementalist=5".to_string()];
    let case = make_case_with_mods("Exalted Umbra Blade", "heavy", 1.0, None, 0, &mods).unwrap();
    assert_eq!(case["weaponStats"][0]["simulationStatusDamageBonus"], 0.9);
    assert_eq!(case["weaponStats"][0]["heavyAttackWindUpSpeedPct"], 60.0);
    assert!((case["attackProfile"]["windUp"].as_f64().unwrap() - 0.375).abs() < 1e-6);

    let simulation = simulate_batch(&case, 1, 20261204).unwrap();
    let first_hit = debug_events(&simulation, "Projectile Hit")[0];
    assert!((first_hit["time"].as_f64().unwrap() - 0.38333333333333336).abs() < 1e-6);
}

#[test]
fn galvanized_reflex_retains_combo_after_heavy_attacks() {
    let mods = ["Galvanized Reflex=10".to_string()];
    let mut case =
        make_case_with_mods("Exalted Umbra Blade", "heavy", 3.0, None, 0, &mods).unwrap();
    assert_eq!(case["weaponStats"][0]["heavyAttackEfficiencyPct"], 50.0);
    case["simulationParams"]["heavyAttackComboMultiplier"] = Value::from(12.0);
    case["enemyConfig"]["hp"] = Value::from(1_000_000.0);
    case["enemyConfig"]["armor"] = Value::from(0.0);
    case["enemyConfig"]["shields"] = Value::from(0.0);
    case["enemyConfig"]["overguard"] = Value::from(0.0);
    case["weaponStats"][0]["finalCritChance"] = Value::from(0.0);

    let simulation = simulate_batch(&case, 1, 20261204).unwrap();
    let hits = debug_events(&simulation, "Projectile Hit");
    assert!(hits.len() >= 2, "expected repeated heavy attacks: {hits:?}");
    let first = hits[0]["damage"].as_f64().unwrap();
    let second = hits[1]["damage"].as_f64().unwrap();
    assert!(
        (second / first - 0.5).abs() < 1e-6,
        "first={first}, second={second}"
    );
}

#[test]
fn life_strike_heals_for_ranked_heavy_attack_life_steal_only() {
    let mods = ["Life Strike=3".to_string()];
    let mut heavy = make_case_with_mods("Exalted Umbra Blade", "heavy", 1.0, None, 0, &mods)
        .expect("Life Strike should be a supported melee mod");
    assert_eq!(heavy["weaponStats"][0]["lifeStealOnHeavyAttackPct"], 20.0);
    heavy["enemyConfig"]["hp"] = Value::from(1_000_000.0);
    heavy["enemyConfig"]["armor"] = Value::from(0.0);
    heavy["enemyConfig"]["shields"] = Value::from(0.0);
    heavy["enemyConfig"]["overguard"] = Value::from(0.0);
    heavy["weaponStats"][0]["finalCritChance"] = Value::from(0.0);
    let heavy_sim = simulate_batch(&heavy, 1, 20261205).unwrap();
    let heavy_hit = debug_events(&heavy_sim, "Projectile Hit")[0]["damage"]
        .as_f64()
        .unwrap();
    let healing = heavy_sim["runs"][0]["totalHealing"].as_f64().unwrap();
    assert!(heavy_hit > 0.0);
    assert!((healing - heavy_hit * 0.2).abs() < 1e-6);

    let mut ordinary =
        make_case_with_mods("Exalted Umbra Blade", "combo", 1.0, None, 0, &mods).unwrap();
    ordinary["enemyConfig"]["hp"] = Value::from(1_000_000.0);
    ordinary["enemyConfig"]["armor"] = Value::from(0.0);
    ordinary["enemyConfig"]["shields"] = Value::from(0.0);
    ordinary["enemyConfig"]["overguard"] = Value::from(0.0);
    assert_eq!(ordinary["attackProfile"]["isHeavyAttack"], false);
    let ordinary_sim = simulate_batch(&ordinary, 1, 20261205).unwrap();
    assert_eq!(ordinary_sim["runs"][0]["totalHealing"], 0.0);
}

#[test]
fn condition_overload_counts_statuses_applied_during_simulation() {
    let mods = ["Condition Overload=5".to_string()];
    let mut case = make_case_with_mods("Exalted Umbra Blade", "combo", 3.0, None, 0, &mods)
        .expect("Condition Overload should be supported");
    assert_eq!(
        case["weaponStats"][0]["conditionOverloadPctPerStatusType"],
        80.0
    );
    case["enemyConfig"]["hp"] = Value::from(1_000_000.0);
    case["enemyConfig"]["armor"] = Value::from(0.0);
    case["enemyConfig"]["shields"] = Value::from(0.0);
    case["enemyConfig"]["overguard"] = Value::from(0.0);
    case["weaponStats"][0]["finalCritChance"] = Value::from(0.0);
    case["weaponStats"][0]["finalStatusChance"] = Value::from(100.0);
    case["weaponStats"][0]["simulationPerProjectileStatusChance"] = Value::from(100.0);
    case["weaponStats"][0]["finalDamageTypes"] = serde_json::json!({"Gas": 35.0});
    case["generateDebugLog"] = Value::from(true);
    case["includeDeveloperTrace"] = Value::from(true);

    let simulation = simulate_batch(&case, 1, 20261205).unwrap();
    let hits = debug_events(&simulation, "Projectile Hit");
    assert!(hits.len() >= 2, "expected repeated hits: {hits:?}");
    let first = hits[0]["damage"].as_f64().unwrap();
    let second = hits[1]["damage"].as_f64().unwrap();
    assert_eq!(
        hits[0]["hitTrace"]["activeStatusTypesBeforeHit"],
        serde_json::json!([])
    );
    assert_eq!(
        hits[1]["hitTrace"]["activeStatusTypesBeforeHit"],
        serde_json::json!(["Gas"])
    );
    assert_eq!(hits[0]["hitTrace"]["conditionOverloadMultiplier"], 1.0);
    assert_eq!(hits[1]["hitTrace"]["conditionOverloadMultiplier"], 1.8);
    assert!(first > 0.0);
    assert!(
        (second / first - 1.8).abs() < 1e-6,
        "one active status type should add 80% to later hits: first={first}, second={second}"
    );
}
