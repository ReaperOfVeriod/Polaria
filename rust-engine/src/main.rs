use serde::Serialize;
use serde_json::Value;
use std::{env, fs, process};

pub mod data;

#[derive(Clone, Copy)]
struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Event {
    time: f64,
    kind: String,
    damage: f64,
    crit_tier: u32,
    status: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RunResult {
    seed: u64,
    avg_dps: f64,
    avg_raw_per_shot: f64,
    avg_dot_per_shot: f64,
    avg_hit: f64,
    first_hit_damage: f64,
    first_hit_status_damage: f64,
    forced_status: Option<String>,
    ttk: String,
    shots: u64,
    debug_log: Option<Vec<Event>>,
    model: &'static str,
    limitations: Vec<&'static str>,
}
#[derive(Clone)]
struct Dot {
    status: String,
    next_tick: f64,
    end: f64,
    per_tick: f64,
}
struct Target {
    hp: f64,
    shields: f64,
    overguard: f64,
    armor: f64,
}

fn num(v: &Value, k: &str, default: f64) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(default)
}
fn strv<'a>(v: &'a Value, k: &str, default: &'a str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or(default)
}
fn clamp_nonnegative(x: f64) -> f64 {
    if x.is_finite() { x.max(0.0) } else { 0.0 }
}
fn quantized_base_crit_multiplier(value: f64) -> f64 {
    let value = (value as f32).clamp(0.0, 32.0);
    let code = (value * (4095.0f32 / 32.0) + 0.5).floor();
    (code * (32.0f32 / 4095.0f32)) as f64
}
fn get_damage_types(stats: &Value) -> Vec<(String, f64)> {
    let mut result = Vec::new();
    if let Some(map) = stats.get("finalDamageTypes").and_then(Value::as_object) {
        for (kind, value) in map {
            if let Some(n) = value.as_f64() {
                if n > 0.0 {
                    result.push((kind.clone(), n));
                }
            }
        }
    }
    if result.is_empty() {
        let fallback = clamp_nonnegative(num(
            stats,
            "totalFinalDamage",
            num(stats, "base_damage", 0.0),
        ));
        if fallback > 0.0 {
            result.push(("Generic".into(), fallback));
        }
    }
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result
}
fn apply_damage(target: &mut Target, amount: f64, bypass_armor: bool) -> f64 {
    let armor_mult = if bypass_armor || target.armor <= 0.0 {
        1.0
    } else if target.armor <= 2700.0 {
        1.0 - 0.9 * (target.armor / 2700.0).sqrt()
    } else {
        300.0 / (300.0 + target.armor)
    };
    let mut left = clamp_nonnegative(amount);
    let over = left.min(target.overguard);
    target.overguard -= over;
    left -= over;
    let shield = left.min(target.shields);
    target.shields -= shield;
    left -= shield;
    let hp = (left * armor_mult).min(target.hp);
    target.hp -= hp;
    over + shield + hp
}

fn hit_damage_number(target: &Target, components: impl IntoIterator<Item = (f64, bool)>) -> f64 {
    let mut overguard = target.overguard;
    let mut shields = target.shields;
    let mut total = 0.0;
    for (amount, bypass_armor) in components {
        let mut left = clamp_nonnegative(amount);
        let over = left.min(overguard);
        overguard -= over;
        left -= over;
        let shield = left.min(shields);
        shields -= shield;
        left -= shield;
        let armor_mult = if bypass_armor || target.armor <= 0.0 {
            1.0
        } else if target.armor <= 2700.0 {
            1.0 - 0.9 * (target.armor / 2700.0).sqrt()
        } else {
            300.0 / (300.0 + target.armor)
        };
        total += over + shield + left * armor_mult;
    }
    total
}

fn type_multiplier(faction: &str, damage_type: &str) -> f64 {
    if faction.eq_ignore_ascii_case("Grineer") && damage_type.eq_ignore_ascii_case("Impact") {
        return 1.5;
    }
    if faction.eq_ignore_ascii_case("Orokin") {
        if damage_type.eq_ignore_ascii_case("Puncture") || damage_type.eq_ignore_ascii_case("Viral")
        {
            return 1.5;
        }
        if damage_type.eq_ignore_ascii_case("Radiation") {
            return 0.5;
        }
    }
    1.0
}

fn simulate(input: &Value, seed: u64) -> Result<RunResult, String> {
    let modes = input
        .get("weaponStats")
        .and_then(Value::as_array)
        .ok_or("missing weaponStats array")?;
    let params = input.get("simulationParams").unwrap_or(&Value::Null);
    let selected = strv(params, "selectedModeName", "");
    let stats = modes
        .iter()
        .find(|m| strv(m, "mode_name", "") == selected)
        .or_else(|| modes.first())
        .ok_or("weaponStats is empty")?;
    let attack_profile = input.get("attackProfile").unwrap_or(&Value::Null);
    let is_slam = attack_profile
        .get("isSlam")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let is_heavy_attack = attack_profile
        .get("isHeavyAttack")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let forced_status = strv(params, "forcedStatus", "");
    let forced_status = if forced_status.is_empty() {
        None
    } else {
        Some(forced_status.to_string())
    };
    let combo_multiplier = if is_heavy_attack {
        num(params, "heavyAttackComboMultiplier", 1.0).clamp(1.0, 12.0)
    } else {
        1.0
    };
    let mut remaining_slam_capacitor = if is_slam {
        num(params, "slamCapacitorMultiplier", 1.0).max(1.0)
    } else {
        1.0
    };
    let seconds = num(params, "maxTime", 5.0).clamp(0.05, 3600.0);
    let fire_rate = num(stats, "finalFireRate", num(stats, "baseFireRate", 1.0)).max(0.01);
    let reload = clamp_nonnegative(num(stats, "reloadTime", 0.0));
    let mag_size = num(
        stats,
        "realMagazineSize",
        num(stats, "magazineSize", f64::INFINITY),
    )
    .max(1.0);
    let multishot = num(stats, "finalMultishot", 1.0).max(0.0);
    let crit_chance = (num(stats, "finalCritChance", 0.0) / 100.0).max(0.0);
    let crit_mult = if stats.get("baseCritMultiplier").is_some() {
        quantized_base_crit_multiplier(num(stats, "baseCritMultiplier", 1.0))
            * (1.0 + num(stats, "relativeCritDamageBonus", 0.0))
            + num(stats, "flatCritDamageBonus", 0.0)
    } else {
        quantized_base_crit_multiplier(num(stats, "finalCritMultiplier", 1.0))
    }
    .max(1.0);
    let mut damage_types = get_damage_types(stats);
    let raw_per_projectile: f64 = damage_types.iter().map(|(_, x)| *x).sum();
    let modded_base_damage = num(stats, "moddedBaseDamage", raw_per_projectile);
    if modded_base_damage > 0.0 {
        let quantization_scale = modded_base_damage / 32.0;
        for (_, amount) in &mut damage_types {
            *amount = ((*amount / quantization_scale) + 0.5).floor() * quantization_scale;
        }
    }
    let base_damage = num(stats, "base_damage", raw_per_projectile);
    let sim_scale = num(stats, "simulationAdditiveDamageBonus", 0.0);
    let enemy = input.get("enemyConfig").unwrap_or(&Value::Null);
    let faction = strv(enemy, "faction", "");
    let headshot_chance = num(
        params,
        "headshotChance",
        num(enemy, "headshotAccuracy", 0.0),
    )
    .clamp(0.0, 1.0);
    let headshot_multiplier = num(enemy, "headshotMultiplier", 1.0).max(1.0);
    let global_scale = (1.0 + sim_scale).max(0.0)
        * num(enemy, "damageResistance", 1.0).max(0.0)
        * (1.0 + num(stats, "simulationFactionDamageBonus", 0.0));
    let status_chance = (num(
        stats,
        "simulationPerProjectileStatusChance",
        num(stats, "finalStatusChance", 0.0),
    ) / 100.0)
        .max(0.0);
    let mut target = Target {
        hp: clamp_nonnegative(num(
            input.get("enemyConfig").unwrap_or(&Value::Null),
            "hp",
            1_000_000.0,
        )),
        shields: clamp_nonnegative(num(
            input.get("enemyConfig").unwrap_or(&Value::Null),
            "shields",
            0.0,
        )),
        overguard: clamp_nonnegative(num(
            input.get("enemyConfig").unwrap_or(&Value::Null),
            "overguard",
            0.0,
        )),
        armor: clamp_nonnegative(num(
            input.get("enemyConfig").unwrap_or(&Value::Null),
            "armor",
            0.0,
        )),
    };
    let mut rng = SplitMix64::new(seed);
    let mut dots: Vec<Dot> = Vec::new();
    let mut events = Vec::new();
    let mut total_damage = 0.0;
    let mut raw_sum = 0.0;
    let mut dot_sum = 0.0;
    let mut hit_sum = 0.0;
    let mut hit_events = 0u64;
    let mut shots = 0u64;
    let mut first_hit = 0.0;
    let mut first_hit_status_damage = 0.0;
    let mut ttk = None;
    let fps = 60.0;
    let frames = (seconds * fps).ceil() as u64;
    let mut next_shot = 1.0 / fps;
    let mut ammo = mag_size;
    let mut reload_until = 0.0;
    for frame in 0..=frames {
        let time = frame as f64 / fps;
        let mut keep = Vec::with_capacity(dots.len());
        for mut d in dots.drain(..) {
            if d.next_tick <= time + 1e-9 && d.next_tick <= d.end + 1e-9 {
                let bypass = d.status == "Slash";
                let dealt = if d.status == "Slash" {
                    let hp_hit = d.per_tick.min(target.hp);
                    target.hp -= hp_hit;
                    hp_hit
                } else {
                    apply_damage(&mut target, d.per_tick, bypass)
                };
                total_damage += dealt;
                dot_sum += dealt;
                events.push(Event {
                    time: d.next_tick,
                    kind: format!("{} DoT", d.status),
                    damage: dealt,
                    crit_tier: 0,
                    status: Some(d.status.clone()),
                });
                d.next_tick += 1.0;
            }
            if d.next_tick <= d.end + 1e-9 {
                keep.push(d);
            }
        }
        dots = keep;
        if time + 1e-9 < next_shot || time > seconds {
            continue;
        }
        if ammo < 1.0 {
            if reload_until == 0.0 {
                reload_until = time + reload;
            }
            if time + 1e-9 < reload_until {
                continue;
            }
            ammo = mag_size;
            reload_until = 0.0;
        }
        let pellets = multishot.floor() as u32 + u32::from(rng.unit() < multishot.fract());
        let mut shot_raw = 0.0;
        for _ in 0..pellets {
            let crit_roll = rng.unit();
            let crit_tier = if crit_roll < crit_chance {
                1 + ((crit_chance - crit_roll).floor() as u32)
            } else {
                0
            };
            let is_headshot = rng.unit() < headshot_chance;
            let crit_factor = if crit_tier == 0 {
                1.0
            } else if is_headshot {
                1.0 + crit_tier as f64 * (2.0 * crit_mult - 1.0)
            } else {
                1.0 + crit_tier as f64 * (crit_mult - 1.0)
            };
            let head_mult = if is_headshot {
                headshot_multiplier
            } else {
                1.0
            };
            let slam_multiplier = remaining_slam_capacitor;
            let raw = raw_per_projectile
                * global_scale
                * crit_factor
                * head_mult
                * combo_multiplier
                * slam_multiplier;
            shot_raw += raw;
            let mut dealt = 0.0;
            let mut hit_components = Vec::with_capacity(damage_types.len());
            for (kind, amount) in &damage_types {
                let component = amount
                    * global_scale
                    * crit_factor
                    * head_mult
                    * combo_multiplier
                    * slam_multiplier;
                hit_components.push((component * type_multiplier(&faction, kind), false));
            }
            if first_hit == 0.0 {
                first_hit = hit_damage_number(&target, hit_components.iter().copied());
            }
            for (effective_component, bypass_armor) in hit_components {
                dealt += apply_damage(&mut target, effective_component, bypass_armor);
            }
            if is_slam && slam_multiplier > 1.0 {
                remaining_slam_capacitor = 1.0;
            }
            total_damage += dealt;
            hit_sum += dealt;
            hit_events += 1;
            if let Some(status) = forced_status.as_deref() {
                if status == "Electricity" && is_slam {
                    // Electricity status ticks immediately and once per second;
                    // proc damage is based on modded base damage, not elemental total.
                    let tick = modded_base_damage
                        * global_scale
                        * crit_factor
                        * head_mult
                        * combo_multiplier
                        * slam_multiplier
                        * type_multiplier(&faction, "Electricity")
                        * 0.5;
                    let status_display = hit_damage_number(&target, [(tick, false)]);
                    let instant = apply_damage(&mut target, tick, false);
                    total_damage += instant;
                    dot_sum += instant;
                    if first_hit_status_damage == 0.0 {
                        first_hit_status_damage = status_display;
                    }
                    events.push(Event {
                        time,
                        kind: "Forced Electricity proc".into(),
                        damage: instant,
                        crit_tier,
                        status: Some(status.into()),
                    });
                    dots.push(Dot {
                        status: status.into(),
                        next_tick: time + 1.0,
                        end: time + 5.0,
                        per_tick: tick,
                    });
                }
            }
            let mut proc = None;
            if rng.unit() < status_chance {
                let weight_sum: f64 = damage_types.iter().map(|(_, v)| *v).sum();
                if weight_sum > 0.0 {
                    let mut pick = rng.unit() * weight_sum;
                    for (kind, weight) in &damage_types {
                        pick -= *weight;
                        if pick <= 0.0 {
                            proc = Some(kind.clone());
                            break;
                        }
                    }
                }
            }
            if let Some(status) = proc.as_deref() {
                let dot_factor = match status {
                    "Slash" => 0.35,
                    "Heat" => 0.5,
                    _ => 0.0,
                };
                if dot_factor > 0.0 {
                    // MVP: slash and heat periodic damage only; other proc mechanics are not modeled yet.
                    let adjusted = base_damage
                        * global_scale
                        * dot_factor
                        * combo_multiplier
                        * slam_multiplier;
                    dots.push(Dot {
                        status: status.to_string(),
                        next_tick: time + 1.0,
                        end: time + 6.0,
                        per_tick: adjusted,
                    });
                }
            }
            if input.get("generateDebugLog").and_then(Value::as_bool) == Some(true) {
                events.push(Event {
                    time,
                    kind: "Projectile Hit".into(),
                    damage: dealt,
                    crit_tier,
                    status: proc,
                });
            }
        }
        if pellets > 0 {
            shots += 1;
            raw_sum += shot_raw;
        }
        ammo -= num(stats, "ammoConsumption", 1.0).max(0.0);
        next_shot += 1.0 / fire_rate;
        if target.hp + target.shields + target.overguard <= 0.0 && ttk.is_none() {
            ttk = Some(time);
        }
    }
    let hit_avg = if hit_events > 0 {
        hit_sum / hit_events as f64
    } else {
        0.0
    };
    Ok(RunResult {
        seed,
        avg_dps: total_damage / seconds,
        avg_raw_per_shot: if shots > 0 {
            raw_sum / shots as f64
        } else {
            0.0
        },
        avg_dot_per_shot: if shots > 0 {
            dot_sum / shots as f64
        } else {
            0.0
        },
        avg_hit: hit_avg,
        first_hit_damage: first_hit,
        first_hit_status_damage,
        forced_status,
        ttk: ttk
            .map(|t| format!("{t:.3}s"))
            .unwrap_or_else(|| format!("> {seconds:.3}s")),
        shots,
        debug_log: if input.get("generateDebugLog").and_then(Value::as_bool) == Some(true) {
            Some(events)
        } else {
            None
        },
        model: "native-warframe-sim-mvp-0.1",
        limitations: vec![
            "models basic current armor reduction, weapon damage quantization, Grineer Impact vulnerability, and Orokin Puncture/Viral vulnerability and Radiation resistance; other enemy damage-type modifiers and hit-zone profiles are not modeled",
            "models Arca Titron's guaranteed Electricity proc and its direct-target ticks; proc chaining to nearby enemies, multi-target radial falloff/coverage, other forced procs, stacking interactions, armor stripping, and buff/conditional semantics remain unsupported",
            "base critical damage quantization is modeled; crit chance above 100% and fractional multishot use a simplified roll model",
            "60 Hz event stepping is an approximation of continuous firing and status timing",
        ],
    })
}

/// Run a deterministic batch using the same simulation path as the CLI.
pub fn simulate_batch(input: &Value, count: usize, base_seed: u64) -> Result<Value, String> {
    let n = count.clamp(1, 10000);
    let runs = (0..n)
        .map(|i| simulate(input, base_seed.wrapping_add(i as u64)))
        .collect::<Result<Vec<_>, _>>()?;
    let mean = runs.iter().map(|r| r.avg_dps).sum::<f64>() / runs.len() as f64;
    let variance = if runs.len() > 1 {
        runs.iter().map(|r| (r.avg_dps - mean).powi(2)).sum::<f64>() / (runs.len() - 1) as f64
    } else {
        0.0
    };
    serde_json::to_value(Batch {
        model: "native-warframe-sim-mvp-0.1",
        runs,
        mean_dps: mean,
        sample_std_dev_dps: variance.sqrt(),
    })
    .map_err(|e| e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Batch {
    model: &'static str,
    runs: Vec<RunResult>,
    mean_dps: f64,
    sample_std_dev_dps: f64,
}
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
        process::exit(2)
    }
    let root = data::root_from_executable();
    match args[1].as_str() {
        "update-data" => match data::update_and_normalize(&root) {
            Ok(manifest) => println!(
                "Public Export refreshed and normalized.\n{}",
                serde_json::to_string_pretty(&manifest).unwrap()
            ),
            Err(e) => {
                eprintln!("update data: {e}");
                process::exit(1)
            }
        },
        "normalize-cached" => match data::normalize_public_export(&root) {
            Ok(manifest) => println!(
                "Cached Public Export normalized.\n{}",
                serde_json::to_string_pretty(&manifest).unwrap()
            ),
            Err(e) => {
                eprintln!("normalize cached data: {e}");
                process::exit(1)
            }
        },
        "list-weapons" => match data::list_weapon_names(&root) {
            Ok(names) => {
                for name in names {
                    println!("{name}");
                }
            }
            Err(e) => {
                eprintln!("list weapons: {e}");
                process::exit(1)
            }
        },
        "list-enemies" => match data::list_enemy_names(&root) {
            Ok(names) => {
                for name in names {
                    println!("{name}");
                }
            }
            Err(e) => {
                eprintln!("list enemies: {e}");
                process::exit(1)
            }
        },
        "list-mods" => {
            if args.len() < 3 {
                eprintln!("Usage: native-warframe-sim list-mods <weapon-name>");
                process::exit(2)
            }
            match data::list_mods_for_weapon(&root, &args[2]) {
                Ok(mods) => {
                    for item in mods {
                        println!("{}", item["name"].as_str().unwrap_or(""));
                    }
                }
                Err(e) => {
                    eprintln!("list mods: {e}");
                    process::exit(1)
                }
            }
        }
        "list-attacks" => {
            if args.len() < 3 {
                eprintln!("Usage: native-warframe-sim list-attacks <weapon-name>");
                process::exit(2)
            }
            match data::weapon_attack_profile(&root, &args[2]) {
                Ok(profile) => println!("{}", serde_json::to_string_pretty(&profile).unwrap()),
                Err(e) => {
                    eprintln!("list attacks: {e}");
                    process::exit(1)
                }
            }
        }
        "make-case" => {
            if args.len() < 3 {
                eprintln!(
                    "Usage: native-warframe-sim make-case <weapon-name> --enemy NAME --level N [--attack MODE] [--slam-charges 0-5] [--combo-multiplier 1-12] [--mod NAME=RANK ...] [--steel-path] [--seconds N] [--output FILE]"
                );
                process::exit(2)
            }
            let mut enemy_name = None;
            let mut level = None;
            let mut steel_path = false;
            let mut seconds = 10.0;
            let mut output = None;
            let mut attack_mode = String::new();
            let mut slam_charges = 0u8;
            let mut combo_multiplier = 1.0f64;
            let mut mod_specifications = Vec::new();
            let mut i = 3;
            while i < args.len() {
                let key = &args[i];
                if key == "--steel-path" {
                    steel_path = true;
                    i += 1;
                    continue;
                }
                if i + 1 >= args.len() {
                    eprintln!("missing value for {key}");
                    process::exit(2)
                }
                let val = &args[i + 1];
                match key.as_str() {
                    "--enemy" => enemy_name = Some(val.clone()),
                    "--level" => level = Some(parse_arg::<u32>(val, key)),
                    "--mod" => mod_specifications.push(val.clone()),
                    "--attack" => attack_mode = val.clone(),
                    "--slam-charges" => slam_charges = parse_arg(val, key),
                    "--combo-multiplier" => combo_multiplier = parse_arg(val, key),
                    "--seconds" => seconds = parse_arg(val, key),
                    "--output" => output = Some(val.clone()),
                    _ => {
                        eprintln!("unknown option {key}");
                        process::exit(2)
                    }
                }
                i += 2;
            }
            let Some(enemy_name) = enemy_name else {
                eprintln!("--enemy is required");
                process::exit(2)
            };
            let Some(level) = level else {
                eprintln!("--level is required");
                process::exit(2)
            };
            match data::make_weapon_case_for_attack_with_mechanics(
                &root,
                &args[2],
                &enemy_name,
                level,
                steel_path,
                seconds,
                &attack_mode,
                slam_charges,
                combo_multiplier,
                &mod_specifications,
            ) {
                Ok(case) => {
                    let text = serde_json::to_string_pretty(&case).unwrap();
                    if let Some(path) = output {
                        if let Err(e) = fs::write(&path, &text) {
                            eprintln!("write {path}: {e}");
                            process::exit(1)
                        }
                    } else {
                        println!("{text}")
                    }
                }
                Err(e) => {
                    eprintln!("make case: {e}");
                    process::exit(1)
                }
            }
        }
        _ => run_simulation(&args),
    }
}
fn parse_arg<T: std::str::FromStr>(value: &str, key: &str) -> T {
    value.parse().unwrap_or_else(|_| {
        eprintln!("invalid value for {key}: {value}");
        process::exit(2)
    })
}
fn usage() {
    eprintln!(
        "Usage:\n  native-warframe-sim update-data\n  native-warframe-sim normalize-cached\n  native-warframe-sim list-weapons\n  native-warframe-sim list-mods <weapon-name>\n  native-warframe-sim list-attacks <weapon-name>\n  native-warframe-sim make-case <weapon-name> [--attack MODE] [options]\n  native-warframe-sim <case-or-input.json> [sample-count] [base-seed] [output.json]"
    );
}
fn run_simulation(args: &[String]) {
    let source = match fs::read_to_string(&args[1]) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read input: {e}");
            process::exit(1)
        }
    };
    let outer: Value = match serde_json::from_str(&source) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("parse JSON: {e}");
            process::exit(1)
        }
    };
    let input = &outer;
    let n = args
        .get(2)
        .and_then(|x| x.parse::<usize>().ok())
        .unwrap_or(3)
        .clamp(1, 10000);
    let base = args
        .get(3)
        .and_then(|x| x.parse::<u64>().ok())
        .unwrap_or(20261130);
    let mut runs = Vec::new();
    for i in 0..n {
        match simulate(input, base.wrapping_add(i as u64)) {
            Ok(r) => runs.push(r),
            Err(e) => {
                eprintln!("simulation: {e}");
                process::exit(1)
            }
        }
    }
    let mean = runs.iter().map(|r| r.avg_dps).sum::<f64>() / runs.len() as f64;
    let variance = if runs.len() > 1 {
        runs.iter().map(|r| (r.avg_dps - mean).powi(2)).sum::<f64>() / (runs.len() - 1) as f64
    } else {
        0.0
    };
    let batch = Batch {
        model: "native-warframe-sim-mvp-0.1",
        runs,
        mean_dps: mean,
        sample_std_dev_dps: variance.sqrt(),
    };
    let text = serde_json::to_string_pretty(&batch).unwrap();
    if let Some(path) = args.get(4) {
        if let Err(e) = fs::write(path, &text) {
            eprintln!("write output: {e}");
            process::exit(1)
        }
    } else {
        println!("{text}")
    }
}
