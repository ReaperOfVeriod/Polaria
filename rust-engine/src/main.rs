use serde::Serialize;
use serde_json::Value;
use std::{env, fs, path::PathBuf, process};

pub mod data;
pub mod database;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    hit_trace: Option<HitTrace>,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct HitTrace {
    active_status_types_before_hit: Vec<String>,
    condition_overload_pct_per_status_type: f64,
    condition_overload_multiplier: f64,
    direct_damage_multiplier: f64,
    raw_per_projectile_before_target: f64,
    crit_multiplier: f64,
    headshot_multiplier: f64,
    combo_multiplier: f64,
    target_health_before_hit: f64,
    target_shields_before_hit: f64,
    target_overguard_before_hit: f64,
    target_armor_before_hit: f64,
    damage_types_before_target: Vec<HitDamageType>,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct HitDamageType {
    damage_type: String,
    amount: f64,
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
    first_attack_damage: f64,
    first_hit_status_damage: f64,
    total_healing: f64,
    forced_status: Option<String>,
    ttk: String,
    shots: u64,
    targets_killed: u32,
    kill_triggered_multishot_stacks: u32,
    debug_log: Option<Vec<Event>>,
    debug_log_truncated: bool,
    model: &'static str,
    limitations: Vec<&'static str>,
}
const MAX_DEBUG_EVENTS_PER_RUN: usize = 10_000;
const MAX_DEBUG_LOG_BATCH_RUNS: usize = 100;

fn record_debug_event(events: &mut Vec<Event>, event: Event, truncated: &mut bool) {
    if events.len() < MAX_DEBUG_EVENTS_PER_RUN {
        events.push(event);
    } else {
        *truncated = true;
    }
}
#[derive(Clone)]
struct Dot {
    status: String,
    next_tick: f64,
    end: f64,
    seed: f64,
    tick_multiplier: f64,
    fixed_per_tick: Option<f64>,
    bypass_armor: bool,
    bypass_shields: bool,
}
#[derive(Clone)]
struct Target {
    hp: f64,
    shields: f64,
    overguard: f64,
    max_shields: f64,
    max_overguard: f64,
    armor: f64,
    viral_expires: Vec<f64>,
    corrosive_expires: Vec<f64>,
    corrosive_stack_cap: usize,
    magnetic_expires: Vec<f64>,
    tau_expires: Vec<f64>,
    condition_overload_statuses: Vec<(String, f64)>,
    cold_expires: Vec<f64>,
    cold_frozen_until: Option<f64>,
    heat_started: Option<f64>,
    heat_until: Option<f64>,
    heat_armor_reduction: f64,
    pending_dots: Vec<Dot>,
}
impl Target {
    fn update_cold(&mut self, time: f64, duration_multiplier: f64) {
        if self.cold_frozen_until.is_some_and(|until| time >= until) {
            self.cold_frozen_until = None;
            self.cold_expires = vec![time + 6.0 * duration_multiplier; 3];
        }
        self.cold_expires.retain(|expires| *expires > time + 1e-9);
    }

    fn cold_critical_damage_bonus(&self, time: f64) -> f64 {
        if self.cold_frozen_until.is_some_and(|until| time < until) {
            return 1.0;
        }
        match self.cold_expires.len().min(9) {
            0 => 0.0,
            stacks => 0.10 + 0.05 * (stacks - 1) as f64,
        }
    }

    fn add_cold_proc(&mut self, time: f64, duration_multiplier: f64) {
        if self.cold_frozen_until.is_some_and(|until| time < until) {
            return;
        }
        let stack_cap = if self.overguard > 0.0 { 4 } else { 10 };
        if self.cold_expires.len() >= stack_cap {
            return;
        }
        self.cold_expires.push(time + 6.0 * duration_multiplier);
        if self.cold_expires.len() >= 10 {
            self.cold_frozen_until = Some(time + 3.0 * duration_multiplier);
        }
    }

    fn effective_armor(&self) -> f64 {
        let stacks = self.corrosive_expires.len().min(self.corrosive_stack_cap);
        let strip = if stacks == 0 {
            0.0
        } else {
            (0.20 + 0.06 * stacks as f64).min(1.0)
        };
        self.armor * (1.0 - strip) * (1.0 - self.heat_armor_reduction)
    }

    fn viral_health_multiplier(&self) -> f64 {
        match self.viral_expires.len().min(10) {
            0 => 1.0,
            stacks => 2.0 + 0.25 * (stacks - 1) as f64,
        }
    }

    fn magnetic_defense_multiplier(&self) -> f64 {
        match self.magnetic_expires.len().min(10) {
            0 => 1.0,
            stacks => 2.0 + 0.25 * (stacks - 1) as f64,
        }
    }

    fn status_chance_vulnerability(&self) -> f64 {
        1.0 + 0.10 * self.tau_expires.len().min(10) as f64
    }

    fn add_heat_proc(&mut self, time: f64, duration_multiplier: f64) {
        if self.heat_until.is_none_or(|until| time >= until) {
            self.heat_started = Some(time);
        }
        self.heat_until = Some(time + 6.0 * duration_multiplier);
    }

    fn update_heat_strip(&mut self, time: f64) {
        let Some(started) = self.heat_started else {
            self.heat_armor_reduction = 0.0;
            return;
        };
        let until = self.heat_until.unwrap_or(started);
        if time <= until + 1e-9 {
            let elapsed = (time - started).max(0.0);
            self.heat_armor_reduction = if elapsed + 1e-9 < 0.5 {
                0.0
            } else if elapsed + 1e-9 < 1.0 {
                0.15
            } else if elapsed + 1e-9 < 1.5 {
                0.30
            } else if elapsed + 1e-9 < 2.0 {
                0.40
            } else {
                0.50
            };
            return;
        }
        let elapsed = time - until;
        self.heat_armor_reduction = if elapsed + 1e-9 < 1.5 {
            0.50
        } else if elapsed + 1e-9 < 3.0 {
            0.40
        } else if elapsed + 1e-9 < 4.5 {
            0.30
        } else if elapsed + 1e-9 < 6.0 {
            0.15
        } else {
            self.heat_started = None;
            self.heat_until = None;
            0.0
        };
    }
}

fn num(v: &Value, k: &str, default: f64) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(default)
}
fn dot_element_multiplier(stats: &Value, status: &str) -> f64 {
    (1.0 + stats
        .get("simulationDotElementDamageBonuses")
        .and_then(Value::as_object)
        .and_then(|bonuses| bonuses.get(status))
        .and_then(Value::as_f64)
        .unwrap_or(0.0))
    .max(0.0)
}
fn strv<'a>(v: &'a Value, k: &str, default: &'a str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or(default)
}
fn clamp_nonnegative(x: f64) -> f64 {
    if x.is_finite() { x.max(0.0) } else { 0.0 }
}
fn armored_health_damage(amount: f64, armor: f64, bypass_armor: bool) -> f64 {
    let amount = clamp_nonnegative(amount);
    if amount <= 0.0 || bypass_armor || armor <= 0.0 {
        return amount;
    }
    let armor_mult = if armor <= 2700.0 {
        1.0 - 0.9 * (armor / 2700.0).sqrt()
    } else {
        300.0 / (300.0 + armor)
    };
    // Warframe applies a minimum of 1 health damage per damage type after armor.
    amount.mul_add(armor_mult, 0.0).max(1.0)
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
fn apply_damage(
    target: &mut Target,
    amount: f64,
    bypass_armor: bool,
    bypass_shields: bool,
    time: f64,
) -> f64 {
    let mut left = clamp_nonnegative(amount);
    let mut dealt = 0.0;
    if target.overguard > 0.0 {
        let multiplier = target.magnetic_defense_multiplier();
        let damage = left * multiplier;
        let over = damage.min(target.overguard);
        target.overguard -= over;
        dealt += over;
        left -= over / multiplier;
        if target.overguard <= 0.0 {
            queue_magnetic_break_damage(target, time, target.max_overguard);
        }
    }
    if !bypass_shields && target.shields > 0.0 && left > 0.0 {
        let multiplier = target.magnetic_defense_multiplier();
        let damage = left * multiplier;
        let shield = damage.min(target.shields);
        target.shields -= shield;
        dealt += shield;
        left -= shield / multiplier;
        if target.shields <= 0.0 {
            queue_magnetic_break_damage(target, time, target.max_shields);
        }
    }
    let hp = armored_health_damage(
        left * target.viral_health_multiplier(),
        target.effective_armor(),
        bypass_armor,
    )
    .min(target.hp);
    target.hp -= hp;
    dealt + hp
}

fn queue_magnetic_break_damage(target: &mut Target, time: f64, max_defense: f64) {
    let stacks = target.magnetic_expires.len().min(10);
    if stacks == 0 || max_defense <= 0.0 {
        return;
    }
    let total_damage = max_defense * 0.03 * stacks as f64;
    target.pending_dots.push(Dot {
        status: "Magnetic Break Electricity".into(),
        next_tick: time,
        end: time + 5.0,
        seed: 0.0,
        tick_multiplier: 0.0,
        fixed_per_tick: Some(total_damage / 6.0),
        bypass_armor: false,
        bypass_shields: false,
    });
}

fn hit_damage_number(
    target: &Target,
    components: impl IntoIterator<Item = (f64, bool, bool)>,
) -> f64 {
    let mut overguard = target.overguard;
    let mut shields = target.shields;
    let mut total = 0.0;
    for (amount, bypass_armor, bypass_shields) in components {
        let mut left = clamp_nonnegative(amount);
        let mut dealt = 0.0;
        if overguard > 0.0 {
            let multiplier = target.magnetic_defense_multiplier();
            let over = (left * multiplier).min(overguard);
            overguard -= over;
            dealt += over;
            left -= over / multiplier;
        }
        if !bypass_shields && shields > 0.0 && left > 0.0 {
            let multiplier = target.magnetic_defense_multiplier();
            let shield = (left * multiplier).min(shields);
            shields -= shield;
            dealt += shield;
            left -= shield / multiplier;
        }
        total += dealt
            + armored_health_damage(
                left * target.viral_health_multiplier(),
                target.effective_armor(),
                bypass_armor,
            );
    }
    total
}

fn type_multiplier(faction: &str, damage_type: &str) -> f64 {
    let faction = faction.trim().to_ascii_lowercase();
    let damage_type = damage_type.trim().to_ascii_lowercase();
    let (vulnerable, resistant): (&[&str], &[&str]) = match faction.as_str() {
        "grineer" => (&["impact", "corrosive"], &[]),
        "kuva grineer" => (&["impact", "corrosive"], &["heat"]),
        "corpus" => (&["puncture", "magnetic"], &[]),
        "corpus amalgam" => (&["electricity", "magnetic"], &["blast"]),
        "infested" => (&["slash", "heat"], &[]),
        "infested deimos" => (&["blast", "gas"], &["viral"]),
        "orokin" => (&["puncture", "viral"], &["radiation"]),
        "sentient" => (&["cold", "radiation"], &["corrosive"]),
        "narmer" => (&["slash", "toxin"], &["magnetic"]),
        "the murmur" | "murmur" => (&["electricity", "radiation"], &["viral"]),
        "zariman" => (&["void"], &[]),
        "scaldra" => (&["impact", "corrosive"], &["gas"]),
        "techrot" => (&["gas", "magnetic"], &["cold"]),
        "anarchs" => (&["impact", "electricity"], &["radiation"]),
        _ => (&[], &[]),
    };
    if vulnerable.iter().any(|kind| *kind == damage_type) {
        1.5
    } else if resistant.iter().any(|kind| *kind == damage_type) {
        0.5
    } else {
        1.0
    }
}

fn bypasses_shields(damage_type: &str) -> bool {
    damage_type.eq_ignore_ascii_case("Toxin")
}

fn roll_status_type(rng: &mut SplitMix64, damage_types: &[(String, f64)]) -> Option<String> {
    let total: f64 = damage_types.iter().map(|(_, damage)| damage.max(0.0)).sum();
    if total <= 0.0 {
        return None;
    }
    let mut pick = rng.unit() * total;
    for (kind, damage) in damage_types {
        pick -= damage.max(0.0);
        if pick <= 0.0 {
            return Some(kind.clone());
        }
    }
    damage_types.last().map(|(kind, _)| kind.clone())
}

fn roll_status_types(
    rng: &mut SplitMix64,
    status_chance: f64,
    damage_types: &[(String, f64)],
) -> Vec<String> {
    let chance = status_chance.clamp(0.0, 64.0);
    let guaranteed = chance.floor() as usize;
    let mut statuses = Vec::with_capacity(guaranteed + 1);
    for _ in 0..guaranteed {
        if let Some(status) = roll_status_type(rng, damage_types) {
            statuses.push(status);
        }
    }
    let fractional = chance.fract();
    if fractional > 0.0 && rng.unit() < fractional {
        if let Some(status) = roll_status_type(rng, damage_types) {
            statuses.push(status);
        }
    }
    statuses
}

fn apply_status_stack(target: &mut Target, status: &str, time: f64, duration_multiplier: f64) {
    let duration = match status {
        "Corrosive" | "Tau" => 8.0,
        _ => 6.0,
    } * duration_multiplier;
    if let Some((_, expires)) = target
        .condition_overload_statuses
        .iter_mut()
        .find(|(active, expires)| active == status && *expires > time + 1e-9)
    {
        *expires = time + duration;
    } else {
        target
            .condition_overload_statuses
            .push((status.to_string(), time + duration));
    }
    if status == "Cold" {
        target.add_cold_proc(time, duration_multiplier);
        return;
    }
    if status == "Heat" {
        target.add_heat_proc(time, duration_multiplier);
        return;
    }
    let corrosive_stack_cap = target.corrosive_stack_cap;
    let (stacks, duration, max_stacks) = match status {
        "Viral" => (&mut target.viral_expires, 6.0 * duration_multiplier, 10),
        "Corrosive" => (
            &mut target.corrosive_expires,
            8.0 * duration_multiplier,
            corrosive_stack_cap,
        ),
        "Magnetic" => (&mut target.magnetic_expires, 6.0 * duration_multiplier, 10),
        "Tau" => (&mut target.tau_expires, 8.0 * duration_multiplier, 10),
        _ => return,
    };
    if stacks.len() >= max_stacks {
        if let Some((oldest, _)) = stacks
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
        {
            stacks.remove(oldest);
        }
    }
    stacks.push(time + duration);
}

fn active_condition_overload_status_types(target: &Target, time: f64) -> Vec<String> {
    let mut active: Vec<&str> = Vec::new();
    for (status, expires) in &target.condition_overload_statuses {
        if *expires > time + 1e-9 && !active.contains(&status.as_str()) {
            active.push(status.as_str());
        }
    }
    active.into_iter().map(str::to_owned).collect()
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
    let is_continuous_beam = attack_profile
        .get("isContinuousBeam")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let is_heavy_attack = attack_profile
        .get("isHeavyAttack")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let is_slam = attack_profile
        .get("isSlam")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let exalted_heavy_wave_count = if is_heavy_attack && !is_slam {
        num(attack_profile, "exaltedHeavyWaveCount", 1.0)
            .round()
            .clamp(1.0, 8.0) as u32
    } else {
        1
    };
    let exalted_heavy_waves_ignore_combo = is_heavy_attack
        && !is_slam
        && attack_profile
            .get("exaltedHeavyWavesIgnoreCombo")
            .and_then(Value::as_bool)
            .unwrap_or(false);
    let heavy_attack_wind_up = if is_heavy_attack && !is_slam {
        num(attack_profile, "windUp", 0.0).max(0.0)
    } else {
        0.0
    };
    let forced_status = strv(params, "forcedStatus", "");
    let forced_status = if forced_status.is_empty() {
        None
    } else {
        Some(forced_status.to_string())
    };
    let mut combo_multiplier = if is_heavy_attack {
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
    let status_duration_multiplier = num(stats, "simulationStatusDurationMultiplier", 1.0).max(0.0);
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
    let noncrit_proc_chance = num(stats, "nonCritProcChance", 0.0).clamp(0.0, 1.0);
    let noncrit_proc_multiplier = 1.0 + num(stats, "nonCritProcDamagePct", 0.0).max(0.0) / 100.0;
    let heavy_attack_efficiency =
        (num(stats, "heavyAttackEfficiencyPct", 0.0) / 100.0).clamp(0.0, 0.9);
    let life_steal_on_heavy_attack = if is_heavy_attack {
        (num(stats, "lifeStealOnHeavyAttackPct", 0.0) / 100.0).max(0.0)
    } else {
        0.0
    };
    let mut damage_types = get_damage_types(stats);
    let raw_per_projectile: f64 = damage_types.iter().map(|(_, x)| *x).sum();
    let modded_base_damage = num(stats, "moddedBaseDamage", raw_per_projectile);
    if modded_base_damage > 0.0 {
        let quantization_scale = modded_base_damage / 32.0;
        for (_, amount) in &mut damage_types {
            *amount = ((*amount / quantization_scale) + 0.5).floor() * quantization_scale;
        }
    }
    let sim_scale = num(stats, "simulationAdditiveDamageBonus", 0.0);
    let enemy = input.get("enemyConfig").unwrap_or(&Value::Null);
    let faction = strv(enemy, "faction", "");
    let sentient_mod_scale = if faction.eq_ignore_ascii_case("sentient") {
        (1.0 + num(stats, "simulationSentientDamageBonus", 0.0)).max(0.0)
    } else {
        1.0
    };
    let headshot_chance = num(
        params,
        "headshotChance",
        num(enemy, "headshotAccuracy", 0.0),
    )
    .clamp(0.0, 1.0);
    let headshot_multiplier = num(enemy, "headshotMultiplier", 1.0).max(1.0);
    let global_scale = (1.0 + sim_scale).max(0.0)
        * num(enemy, "damageResistance", 1.0).max(0.0)
        * (1.0 + num(stats, "simulationFactionDamageBonus", 0.0))
        * sentient_mod_scale
        * (1.0 + num(stats, "simulationMultiplicativeDamageBonus", 0.0))
        * (1.0 + num(stats, "simulationTargetDamageVulnerability", 0.0));
    let direct_damage_scale =
        global_scale * (1.0 + num(stats, "simulationTargetStatusDamageBonus", 0.0));
    let status_damage_scale = (1.0 + num(stats, "simulationStatusDamageBonus", 0.0)).max(0.0);
    // Faction bonuses are part of Modded Base Damage and are applied again
    // to weapon-generated status damage, matching the Wiki's DoT formulas.
    let status_faction_scale =
        (1.0 + num(stats, "simulationFactionDamageBonus", 0.0)).max(0.0) * sentient_mod_scale;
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
        max_shields: clamp_nonnegative(num(
            input.get("enemyConfig").unwrap_or(&Value::Null),
            "shields",
            0.0,
        )),
        max_overguard: clamp_nonnegative(num(
            input.get("enemyConfig").unwrap_or(&Value::Null),
            "overguard",
            0.0,
        )),
        armor: clamp_nonnegative(num(
            input.get("enemyConfig").unwrap_or(&Value::Null),
            "armor",
            0.0,
        )),
        viral_expires: Vec::new(),
        corrosive_expires: Vec::new(),
        corrosive_stack_cap: 10
            + num(stats, "simulationCorrosiveStatusStackBonus", 0.0)
                .round()
                .clamp(0.0, 15.0) as usize,
        magnetic_expires: Vec::new(),
        tau_expires: Vec::new(),
        condition_overload_statuses: Vec::new(),
        cold_expires: Vec::new(),
        cold_frozen_until: None,
        heat_started: None,
        heat_until: None,
        heat_armor_reduction: 0.0,
        pending_dots: Vec::new(),
    };
    if let Some(initial_statuses) = params
        .get("initialTargetStatusTypes")
        .and_then(Value::as_array)
    {
        for status in initial_statuses.iter().filter_map(Value::as_str) {
            apply_status_stack(&mut target, status, 0.0, status_duration_multiplier);
        }
    }
    let initial_target = target.clone();
    let target_count = num(params, "targetCount", 1.0).round().clamp(1.0, 100.0) as u32;
    let kill_multishot = input
        .get("equippedMods")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|item| {
            item.get("conditionalEffects")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .find(|effect| {
            effect.get("trigger").and_then(Value::as_str) == Some("On Kill")
                && effect.get("stat").and_then(Value::as_str) == Some("Multishot")
        });
    let galvanized_per_stack = kill_multishot
        .map(|effect| num(effect, "valuePct", 0.0))
        .unwrap_or(0.0);
    let galvanized_duration = kill_multishot
        .map(|effect| num(effect, "durationSeconds", 20.0))
        .unwrap_or(20.0)
        .max(0.0);
    let galvanized_max_stacks = kill_multishot
        .map(|effect| num(effect, "maxStacks", 5.0).round().clamp(0.0, 99.0) as u32)
        .unwrap_or(0);
    let mut galvanized_stacks = 0u32;
    let mut galvanized_expires: Option<f64> = None;
    let mut targets_killed = 0u32;
    let mut rng = SplitMix64::new(seed);
    let mut dots: Vec<Dot> = Vec::new();
    let mut events = Vec::new();
    let generate_debug_log = input.get("generateDebugLog").and_then(Value::as_bool) == Some(true);
    let include_hit_trace =
        input.get("includeDeveloperTrace").and_then(Value::as_bool) == Some(true);
    let mut debug_log_truncated = false;
    let mut total_damage = 0.0;
    let mut raw_sum = 0.0;
    let mut dot_sum = 0.0;
    let mut hit_sum = 0.0;
    let mut hit_events = 0u64;
    let mut shots = 0u64;
    let mut first_hit = 0.0;
    let mut first_attack_damage = 0.0;
    let mut first_hit_status_damage = 0.0;
    let mut total_healing = 0.0;
    let mut ttk = None;
    let fps = 60.0;
    let frames = (seconds * fps).ceil() as u64;
    let mut next_shot = if heavy_attack_wind_up > 0.0 {
        heavy_attack_wind_up
    } else {
        1.0 / fps
    };
    let mut ammo = mag_size;
    let mut reload_until = 0.0;
    let mut beam_ramp_start: Option<f64> = None;
    for frame in 0..=frames {
        let time = frame as f64 / fps;
        if galvanized_expires.is_some_and(|expires| expires <= time + 1e-9) {
            galvanized_stacks = galvanized_stacks.saturating_sub(1);
            galvanized_expires = (galvanized_stacks > 0).then_some(time + galvanized_duration);
        }
        target
            .viral_expires
            .retain(|expires| *expires > time + 1e-9);
        target
            .corrosive_expires
            .retain(|expires| *expires > time + 1e-9);
        target
            .magnetic_expires
            .retain(|expires| *expires > time + 1e-9);
        target.tau_expires.retain(|expires| *expires > time + 1e-9);
        target
            .condition_overload_statuses
            .retain(|(_, expires)| *expires > time + 1e-9);
        target.update_cold(time, status_duration_multiplier);
        target.update_heat_strip(time);
        dots.append(&mut target.pending_dots);
        let mut keep = Vec::with_capacity(dots.len());
        let mut tick_groups: Vec<(String, f64, f64, f64, bool, bool, bool)> = Vec::new();
        for mut d in dots.drain(..) {
            if d.next_tick <= time + 1e-9 && d.next_tick <= d.end + 1e-9 {
                let grouped = matches!(d.status.as_str(), "Heat" | "Electricity" | "Gas");
                let formula = d.fixed_per_tick.is_none();
                let amount = d.fixed_per_tick.unwrap_or(d.seed);
                let group = if grouped {
                    tick_groups.iter_mut().find(
                        |(status, tick_time, _, multiplier, is_formula, _, _)| {
                            status == &d.status
                                && (*tick_time - d.next_tick).abs() <= 1e-9
                                && *is_formula == formula
                                && (!formula || (d.tick_multiplier - *multiplier).abs() <= 1e-9)
                        },
                    )
                } else {
                    None
                };
                if let Some((_, _, total_amount, _, _, _, _)) = group {
                    *total_amount += amount;
                } else {
                    tick_groups.push((
                        d.status.clone(),
                        d.next_tick,
                        amount,
                        d.tick_multiplier,
                        formula,
                        d.bypass_armor,
                        d.bypass_shields,
                    ));
                }
                d.next_tick += 1.0;
            }
            if d.next_tick <= d.end + 1e-9 {
                keep.push(d);
            }
        }
        dots = keep;
        for (status, tick_time, amount, multiplier, formula, bypass_armor, bypass_shields) in
            tick_groups
        {
            let damage = if formula {
                (amount + 1.0) * multiplier
            } else {
                amount
            };
            let dealt = apply_damage(&mut target, damage, bypass_armor, bypass_shields, tick_time);
            if target.hp <= 0.0 && ttk.is_none() {
                ttk = Some(tick_time);
            }
            total_damage += dealt;
            dot_sum += dealt;
            if generate_debug_log {
                record_debug_event(
                    &mut events,
                    Event {
                        time: tick_time,
                        kind: format!("{status} DoT"),
                        damage: dealt,
                        crit_tier: 0,
                        status: Some(status),
                        hit_trace: None,
                    },
                    &mut debug_log_truncated,
                );
            }
        }
        // A killed target consumes one sequence slot. Remaining targets use a
        // fresh copy of the configured enemy; target-applied statuses and DoTs
        // do not transfer. The killing weapon grants/refreshed Galvanized stacks
        // before the next target is engaged.
        if target.hp <= 0.0 && targets_killed < target_count {
            targets_killed += 1;
            if galvanized_max_stacks > 0 {
                galvanized_stacks = (galvanized_stacks + 1).min(galvanized_max_stacks);
                galvanized_expires = Some(time + galvanized_duration);
            }
            if targets_killed < target_count {
                target = initial_target.clone();
                dots.clear();
            }
        }
        if target.hp <= 0.0 {
            continue;
        }
        if time + 1e-9 < next_shot || time > seconds {
            continue;
        }
        let ammo_consumption = num(stats, "ammoConsumption", 1.0).max(0.0);
        if ammo + 1e-9 < ammo_consumption {
            if reload_until == 0.0 {
                reload_until = time + reload;
                if is_continuous_beam {
                    beam_ramp_start = None;
                }
            }
            if time + 1e-9 < reload_until {
                continue;
            }
            ammo = mag_size;
            reload_until = 0.0;
            next_shot = time;
        }
        let active_multishot =
            multishot * (1.0 + galvanized_stacks as f64 * galvanized_per_stack / 100.0);
        let pellets =
            active_multishot.floor() as u32 + u32::from(rng.unit() < active_multishot.fract());
        let mut shot_raw = 0.0;
        // Same-target copies from a continuous weapon form one damage tick.
        // Ordinary projectiles continue to resolve as independent hit groups.
        let hit_groups: Vec<u32> = if is_continuous_beam && pellets > 0 {
            vec![pellets]
        } else {
            vec![1; pellets as usize * exalted_heavy_wave_count as usize]
        };
        for copies_in_hit in hit_groups {
            let hit_combo_multiplier = if exalted_heavy_waves_ignore_combo {
                1.0
            } else {
                combo_multiplier
            };
            let merged_damage_scale = copies_in_hit as f64;
            let beam_damage_scale = if is_continuous_beam {
                let start = *beam_ramp_start.get_or_insert(time);
                let initial = num(attack_profile, "beamRampStartFactor", 0.2).clamp(0.0, 1.0);
                initial + (1.0 - initial) * ((time - start) / 0.6).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let crit_roll = rng.unit();
            let crit_tier = if crit_roll < crit_chance {
                1 + ((crit_chance - crit_roll).floor() as u32)
            } else {
                0
            };
            let noncrit_proc =
                crit_tier == 0 && noncrit_proc_chance > 0.0 && rng.unit() < noncrit_proc_chance;
            let noncrit_proc_factor = if noncrit_proc {
                noncrit_proc_multiplier
            } else {
                1.0
            };
            let is_headshot = rng.unit() < headshot_chance;
            let effective_crit_mult = crit_mult + target.cold_critical_damage_bonus(time);
            let crit_factor = if crit_tier == 0 {
                1.0
            } else if is_headshot {
                1.0 + crit_tier as f64 * (2.0 * effective_crit_mult - 1.0)
            } else {
                1.0 + crit_tier as f64 * (effective_crit_mult - 1.0)
            };
            let head_mult = if is_headshot {
                headshot_multiplier
            } else {
                1.0
            };
            let condition_overload_pct = if is_slam {
                0.0
            } else {
                num(stats, "conditionOverloadPctPerStatusType", 0.0).max(0.0)
            };
            let active_status_types_before_hit =
                active_condition_overload_status_types(&target, time);
            let condition_overload_scale =
                1.0 + condition_overload_pct * active_status_types_before_hit.len() as f64 / 100.0;
            let hit_damage_scale = direct_damage_scale * condition_overload_scale;
            let slam_multiplier = remaining_slam_capacitor;
            let raw = raw_per_projectile
                * merged_damage_scale
                * beam_damage_scale
                * hit_damage_scale
                * crit_factor
                * head_mult
                * hit_combo_multiplier
                * slam_multiplier
                * noncrit_proc_factor;
            shot_raw += raw;
            let mut dealt = 0.0;
            let mut hit_components = Vec::with_capacity(damage_types.len());
            let mut damage_types_before_target = if include_hit_trace {
                Vec::with_capacity(damage_types.len())
            } else {
                Vec::new()
            };
            for (kind, amount) in &damage_types {
                let component = amount
                    * merged_damage_scale
                    * beam_damage_scale
                    * hit_damage_scale
                    * crit_factor
                    * head_mult
                    * hit_combo_multiplier
                    * slam_multiplier
                    * noncrit_proc_factor;
                let effective_component = component * type_multiplier(&faction, kind);
                if include_hit_trace {
                    damage_types_before_target.push(HitDamageType {
                        damage_type: kind.clone(),
                        amount: effective_component,
                    });
                }
                hit_components.push((effective_component, false, bypasses_shields(kind)));
            }
            if first_hit == 0.0 {
                first_hit = hit_damage_number(&target, hit_components.iter().copied());
            }
            let hit_trace = include_hit_trace.then(|| HitTrace {
                active_status_types_before_hit: active_status_types_before_hit.clone(),
                condition_overload_pct_per_status_type: condition_overload_pct,
                condition_overload_multiplier: condition_overload_scale,
                direct_damage_multiplier: direct_damage_scale,
                raw_per_projectile_before_target: raw,
                crit_multiplier: crit_factor,
                headshot_multiplier: head_mult,
                combo_multiplier: hit_combo_multiplier,
                target_health_before_hit: target.hp,
                target_shields_before_hit: target.shields,
                target_overguard_before_hit: target.overguard,
                target_armor_before_hit: target.armor,
                damage_types_before_target,
            });
            for (effective_component, bypass_armor, bypass_shields) in hit_components {
                dealt += apply_damage(
                    &mut target,
                    effective_component,
                    bypass_armor,
                    bypass_shields,
                    time,
                );
            }
            if is_slam && slam_multiplier > 1.0 {
                remaining_slam_capacitor = 1.0;
            }
            total_damage += dealt;
            hit_sum += dealt;
            if shots == 0 {
                first_attack_damage += dealt;
            }
            hit_events += 1;
            // Life Strike heals from heavy-attack damage after target defenses.
            // apply_damage includes damage absorbed by shields and Overguard,
            // matching the game's current life-steal behavior.
            total_healing += dealt * life_steal_on_heavy_attack;
            if let Some(status) = forced_status.as_deref() {
                if status == "Electricity" && is_slam {
                    // Electricity status ticks immediately and once per second;
                    // proc damage is based on modded base damage, not elemental total.
                    let tick_seed = modded_base_damage
                        * global_scale
                        * condition_overload_scale
                        * crit_factor
                        * head_mult
                        * hit_combo_multiplier
                        * slam_multiplier;
                    let tick_multiplier = 0.5
                        * status_faction_scale
                        * status_damage_scale
                        * dot_element_multiplier(stats, "Electricity")
                        * type_multiplier(&faction, "Electricity");
                    let tick = (tick_seed + 1.0) * tick_multiplier;
                    let status_display = hit_damage_number(&target, [(tick, false, false)]);
                    let instant = apply_damage(&mut target, tick, false, false, time);
                    total_damage += instant;
                    dot_sum += instant;
                    if target.hp <= 0.0 && ttk.is_none() {
                        ttk = Some(time);
                    }
                    if first_hit_status_damage == 0.0 {
                        first_hit_status_damage = status_display;
                    }
                    if generate_debug_log {
                        record_debug_event(
                            &mut events,
                            Event {
                                time,
                                kind: "Forced Electricity proc".into(),
                                damage: instant,
                                crit_tier,
                                status: Some(status.into()),
                                hit_trace: None,
                            },
                            &mut debug_log_truncated,
                        );
                    }
                    dots.push(Dot {
                        status: status.into(),
                        next_tick: time + 1.0,
                        end: time + (6.0 * status_duration_multiplier - 1.0).max(0.0),
                        seed: tick_seed,
                        tick_multiplier,
                        fixed_per_tick: None,
                        bypass_armor: false,
                        bypass_shields: false,
                    });
                }
            }
            // Enemy Overguard blocks crowd-control effects, but allows damage
            // statuses such as Magnetic, Heat, Viral, and Corrosive.
            let incoming_status_chance = status_chance * target.status_chance_vulnerability();
            let merged_status_chance = if is_continuous_beam {
                incoming_status_chance * merged_damage_scale
            } else {
                incoming_status_chance
            };
            let mut proc_types = roll_status_types(&mut rng, merged_status_chance, &damage_types);
            if let Some(forced_procs) = attack_profile.get("forcedProcs").and_then(Value::as_array)
            {
                proc_types.extend(
                    forced_procs
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned),
                );
            }
            let first_proc = proc_types.first().cloned();
            if generate_debug_log {
                record_debug_event(
                    &mut events,
                    Event {
                        time,
                        kind: if is_continuous_beam {
                            "Continuous Beam Tick".into()
                        } else if noncrit_proc {
                            "Projectile Hit · Incarnon non-critical damage proc".into()
                        } else {
                            "Projectile Hit".into()
                        },
                        damage: dealt,
                        crit_tier,
                        status: first_proc,
                        hit_trace,
                    },
                    &mut debug_log_truncated,
                );
            }
            for status in &proc_types {
                if status == "Gas" && dots.iter().filter(|dot| dot.status == "Gas").count() >= 10 {
                    continue;
                }
                apply_status_stack(&mut target, status, time, status_duration_multiplier);
                let dot_factor = match status.as_str() {
                    "Slash" => 0.35,
                    "Heat" | "Toxin" | "Electricity" | "Gas" => 0.5,
                    _ => 0.0,
                };
                if dot_factor > 0.0 {
                    // Modded Base Damage and global hit bonuses form the
                    // stored seed; elemental, faction, status, and damage-type
                    // bonuses are applied to each status tick.
                    let tick_multiplier = dot_factor
                        * status_faction_scale
                        * status_damage_scale
                        * dot_element_multiplier(stats, status)
                        * type_multiplier(&faction, status);
                    let seed = modded_base_damage
                        * merged_damage_scale
                        * beam_damage_scale
                        * global_scale
                        * condition_overload_scale
                        * crit_factor
                        * head_mult
                        * hit_combo_multiplier
                        * slam_multiplier
                        * noncrit_proc_factor;
                    let merged_heat = if status == "Heat" {
                        if let Some(heat) = dots.iter_mut().find(|dot| dot.status == "Heat") {
                            // Heat adds each seed into the shared tick group;
                            // the fixed accumulator value of 1 remains once.
                            heat.seed += seed;
                            heat.end = time + 6.0 * status_duration_multiplier;
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    let immediate = status == "Electricity" || status == "Gas";
                    if !merged_heat {
                        dots.push(Dot {
                            status: status.clone(),
                            next_tick: if immediate { time } else { time + 1.0 },
                            end: time
                                + if immediate {
                                    (6.0 * status_duration_multiplier - 1.0).max(0.0)
                                } else {
                                    6.0 * status_duration_multiplier
                                },
                            seed,
                            tick_multiplier,
                            fixed_per_tick: None,
                            bypass_armor: status == "Slash",
                            bypass_shields: status == "Slash" || status == "Toxin",
                        });
                    }
                }
                if generate_debug_log {
                    record_debug_event(
                        &mut events,
                        Event {
                            time,
                            kind: "Status Proc".into(),
                            damage: 0.0,
                            crit_tier,
                            status: Some(status.clone()),
                            hit_trace: None,
                        },
                        &mut debug_log_truncated,
                    );
                }
            }
        }
        if pellets > 0 {
            shots += 1;
            raw_sum += shot_raw;
        }
        ammo -= ammo_consumption;
        next_shot += 1.0 / fire_rate + heavy_attack_wind_up;
        if is_heavy_attack && heavy_attack_efficiency > 0.0 {
            let combo_points = (combo_multiplier - 1.0) * 20.0;
            let retained_points = (combo_points * heavy_attack_efficiency).floor();
            combo_multiplier = (1.0 + (retained_points / 20.0).floor()).clamp(1.0, 12.0);
        }
        if target.hp <= 0.0 && ttk.is_none() {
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
        first_attack_damage,
        first_hit_status_damage,
        total_healing,
        forced_status,
        ttk: ttk
            .map(|t| format!("{t:.3}s"))
            .unwrap_or_else(|| format!("> {seconds:.3}s")),
        shots,
        targets_killed,
        kill_triggered_multishot_stacks: galvanized_stacks,
        debug_log: if generate_debug_log {
            Some(events)
        } else {
            None
        },
        debug_log_truncated,
        model: "polaria-mvp-0.1",
        limitations: vec![
            "models weapon damage quantization, current base armor reduction, per-type armored-health minimum damage, Toxin shield bypass, and the faction modifiers listed in docs/DAMAGE_MODEL.md; enemy-specific exceptions and hit-zone profiles are not modeled",
            "models Arca Titron's guaranteed Electricity proc and weapon-declared forced status types supported by the status model; Galvanized weapon-class Multishot mods are modeled across the configured sequence of identical targets, while other conditional mods, Impact control effects, proc chaining to nearby enemies, multi-target radial falloff/coverage, forced-status-specific exceptions, and armor stripping beyond Corrosive and Heat remain unsupported",
            "base critical damage quantization is modeled; crit chance above 100% and fractional multishot use a simplified roll model",
            "continuous beam same-target multishot merging, common startup ramp with selected exceptions, and Wiki ammo cost are modeled; target-switch decay, chaining, area effects, and other weapon-specific beam behavior remain incomplete",
            "status chance above 100% can roll multiple independently weighted procs; Tau status-chance vulnerability, Viral and Magnetic stacks, Emerald-extended Corrosive stacks, timed Heat armor stripping, status-duration scaling for modeled status stacks and damage-over-time, and Slash, Heat, Toxin, Electricity, and Gas damage-over-time are modeled; binary32 precision, Hydroid's Corrosive exception, Heat inheritance, Magnetic regeneration and break-trigger edge cases, Electricity/Gas area effects, and control immunities remain incomplete",
            "60 Hz event stepping is an approximation of continuous firing and status timing",
        ],
    })
}

/// Run a deterministic batch using the same simulation path as the CLI.
pub fn simulate_batch(input: &Value, count: usize, base_seed: u64) -> Result<Value, String> {
    if input.get("generateDebugLog").and_then(Value::as_bool) == Some(true)
        && count > MAX_DEBUG_LOG_BATCH_RUNS
    {
        return Err(format!(
            "Debug logging is limited to {MAX_DEBUG_LOG_BATCH_RUNS} runs per batch"
        ));
    }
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
        model: "polaria-mvp-0.1",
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
                eprintln!("Usage: polaria list-mods <weapon-name>");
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
                eprintln!("Usage: polaria list-attacks <weapon-name>");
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
        "db-index" => {
            let output = args
                .get(2)
                .map(PathBuf::from)
                .unwrap_or_else(|| database::default_db_path(&root));
            match database::sync_index(&root, &output) {
                Ok(status) => println!("{}", serde_json::to_string_pretty(&status).unwrap()),
                Err(e) => {
                    eprintln!("database index failed: {e}");
                    process::exit(1);
                }
            }
        }
        "db-search" => {
            let db = env::var_os("POLARIA_DATA_DB")
                .map(PathBuf::from)
                .unwrap_or_else(|| database::default_db_path(&root));
            let query = args.iter().skip(2).cloned().collect::<Vec<_>>().join(" ");
            match database::search(&db, &query, None, 25) {
                Ok(hits) => println!("{}", serde_json::to_string_pretty(&hits).unwrap()),
                Err(e) => {
                    eprintln!("database search failed: {e}");
                    process::exit(1);
                }
            }
        }
        "make-case" => {
            if args.len() < 3 {
                eprintln!(
                    "Usage: polaria make-case <weapon-name> --enemy NAME --level N [--attack MODE] [--valence-type TYPE --valence-bonus 25-60] [--slam-charges 0-5] [--combo-multiplier 1-12] [--mod NAME=RANK ...] [--steel-path] [--seconds N] [--output FILE]"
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
            let mut valence_type: Option<String> = None;
            let mut valence_bonus = 0.0f64;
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
                    "--valence-type" => valence_type = Some(val.clone()),
                    "--valence-bonus" => valence_bonus = parse_arg(val, key),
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
            if valence_type.is_some() != (valence_bonus > 0.0) {
                eprintln!("--valence-type and --valence-bonus must be supplied together");
                process::exit(2)
            }
            match data::make_weapon_case_for_attack_with_valence(
                &root,
                &args[2],
                &enemy_name,
                level,
                steel_path,
                seconds,
                &attack_mode,
                slam_charges,
                combo_multiplier,
                valence_type.as_deref(),
                valence_bonus,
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
        "Usage:\n  polaria update-data\n  polaria normalize-cached\n  polaria list-weapons\n  polaria list-mods <weapon-name>\n  polaria list-attacks <weapon-name>\n  polaria db-index [output-path]\n  polaria db-search <terms...>\n  polaria make-case <weapon-name> [--attack MODE] [options]\n  polaria <case-or-input.json> [sample-count] [base-seed] [output.json]"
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
        model: "polaria-mvp-0.1",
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
