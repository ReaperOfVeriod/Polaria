<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  type ModChoice = { name: string; polarity: string; baseDrain: number; maxRank: number; kind: string };
  type Slot = { mod: string; rank: number; polarity: string };
  type WeaponSlot = 'primary' | 'secondary' | 'melee';
  type LoadoutBuff = { source: string; kind: string; value: number; element: string; active: boolean };
  type InitialData = { weapons: string[]; primaryWeapons: string[]; secondaryWeapons: string[]; meleeWeapons: string[]; enemies: string[]; warframes: string[]; companions: string[] };
  type AttackMode = { id: string; label: string; baseDamage: number; radius: number; windUp: number; isSlam: boolean; isHeavyAttack: boolean; forcedProcs?: string[] };
  type WeaponProfile = { name: string; isMelee: boolean; attackModes: AttackMode[]; slamCapacitor?: { maxCharges: number; damageBonusPerCharge: number; rangeBonusPerCharge: number; forcedStatus: string } | null; range?: number; followThrough?: number; comboDuration?: number };
  type Result = { case: any; simulation: any };
  const polarities = [
    { key: '', label: 'No polarity' }, { key: 'AP_ATTACK', label: 'Madurai (V)' },
    { key: 'AP_DEFENSE', label: 'Vazarin (D)' }, { key: 'AP_TACTIC', label: 'Naramon (-)' },
    { key: 'AP_POWER', label: 'Zenurik (••)' }, { key: 'AP_UNIVERSAL', label: 'Universal' },
  ];
  let data = $state<InitialData | null>(null);
  let mods = $state<ModChoice[]>([]);
  let weaponProfile = $state<WeaponProfile | null>(null);
  let attackMode = $state('default');
  let slamCharges = $state(0);
  let heavyComboMultiplier = $state(1);
  let weapon = $state('Braton');
  let selectedWeaponSlot = $state<WeaponSlot>('primary');
  let loadoutWeapons = $state<Record<WeaponSlot, string>>({ primary: 'Braton', secondary: 'Pyrana', melee: 'Arca Titron' });
  let weaponBuilds = $state<Record<string, Slot[]>>({});
  let warframe = $state('Nova Prime');
  let companion = $state('');
  let focusSchool = $state('Naramon');
  let parazon = $state('Standard');
  let aura = $state('none');
  let shards = $state(Array.from({ length: 5 }, () => ({ effect: 'none', tauforged: false, violetHighEnergy: false })));
  let frameArcanes = $state([{ name: 'none', active: false }, { name: 'none', active: false }]);
  let tenaciousBondActive = $state(false);
  let extraBuffs = $state<LoadoutBuff[]>([]);
  let newBuff = $state<LoadoutBuff>({ source: '', kind: 'damagePct', value: 0, element: 'Electricity', active: true });
  let enemy = $state('Lancer');
  let level = $state(50);
  let steelPath = $state(false);
  let hitZone = $state('body');
  let critMode = $state('normal');
  let headMultiplier = $state(3);
  let slots = $state<Slot[]>(Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' })));
  let result = $state<Result | null>(null);
  let loading = $state(false);
  let error = $state('');
  let search = $state('');
  let weaponRank = $state(30);
  let masteryRank = $state(0);
  let catalyst = $state(true);
  const focusSchools = ['Madurai', 'Vazarin', 'Naramon', 'Zenurik', 'Unairu'];
  const shardEffects = [
    { value: 'none', label: 'Empty' },
    { value: 'crimsonMeleeCrit', label: 'Crimson · melee critical damage' },
    { value: 'violetMeleeCrit', label: 'Violet · melee critical damage' },
    { value: 'other', label: 'Other effect · tracked only' },
  ];
  const arcaneChoices = [
    { value: 'none', label: 'Empty' },
    { value: 'arcaneFury', label: 'Arcane Fury · +180% melee damage' },
    { value: 'arcaneAvenger', label: 'Arcane Avenger · +45% critical chance' },
    { value: 'other', label: 'Other arcane · tracked only' },
  ];
  const buffKinds = [
    { value: 'damagePct', label: 'Weapon damage · additive %' },
    { value: 'factionDamagePct', label: 'Faction damage · %' },
    { value: 'critChanceFlat', label: 'Critical chance · percentage points' },
    { value: 'critDamagePct', label: 'Critical damage · %' },
    { value: 'critDamageFlat', label: 'Critical multiplier · flat ×' },
    { value: 'initialComboPoints', label: 'Initial melee combo · points' },
    { value: 'elementalPct', label: 'Elemental damage · %' },
    { value: 'statusChancePct', label: 'Status chance · %' },
    { value: 'fireRatePct', label: 'Fire / attack rate · %' },
    { value: 'multishotPct', label: 'Multishot · %' },
  ];

  onMount(async () => {
    try { data = await invoke<InitialData>('initial_data'); await loadMods(weapon); }
    catch (e) { error = String(e); }
  });
  const selectedMods = $derived(mods.filter(m => !search || m.name.toLowerCase().includes(search.toLowerCase())).sort((a, b) => a.name.localeCompare(b.name)));
  const capacity = $derived((Number(weaponRank) + Number(masteryRank)) * (catalyst ? 2 : 1));
  const totalDrain = $derived(slots.reduce((sum, slot) => {
    if (!slot.mod) return sum;
    const mod = mods.find(m => m.name === slot.mod);
    if (!mod) return sum;
    const raw = mod.baseDrain < 0 ? mod.baseDrain : mod.baseDrain + slot.rank;
    if (!slot.polarity || !mod.polarity) return sum + raw;
    return sum + (slot.polarity === mod.polarity ? Math.ceil(raw / 2) : Math.ceil(raw * 1.25));
  }, 0));
  const loadoutBonuses = $derived.by(() => {
    const bonuses: { source: string; kind: string; value: number; element?: string }[] = [];
    const melee = weaponProfile?.isMelee ?? false;
    if (aura === 'steelCharge' && melee) bonuses.push({ source: 'Steel Charge', kind: 'damagePct', value: 60 });
    if (frameArcanes.some(arcane => arcane.name === 'arcaneFury' && arcane.active) && melee) bonuses.push({ source: 'Arcane Fury (active)', kind: 'damagePct', value: 180 });
    if (frameArcanes.some(arcane => arcane.name === 'arcaneAvenger' && arcane.active)) bonuses.push({ source: 'Arcane Avenger (active)', kind: 'critChanceFlat', value: 45 });
    if (tenaciousBondActive) bonuses.push({ source: 'Tenacious Bond (active)', kind: 'critDamageFlat', value: 1.2 });
    if (melee) {
      shards.forEach((shard, index) => {
        if (shard.effect !== 'crimsonMeleeCrit' && shard.effect !== 'violetMeleeCrit') return;
        let value = shard.tauforged ? 37.5 : 25;
        if (shard.effect === 'violetMeleeCrit' && shard.violetHighEnergy) value *= 2;
        bonuses.push({ source: `Archon Shard ${index + 1}`, kind: 'critDamagePct', value });
      });
    }
    for (const buff of extraBuffs) {
      if (!buff.active || !buff.source.trim() || !Number.isFinite(Number(buff.value)) || Number(buff.value) === 0 || buff.kind === 'initialComboPoints') continue;
      bonuses.push({ source: buff.source.trim(), kind: buff.kind, value: Number(buff.value), ...(buff.kind === 'elementalPct' ? { element: buff.element } : {}) });
    }
    return bonuses;
  });
  const initialComboPoints = $derived(
    (aura === 'readySteel' ? 24 : 0) + extraBuffs.filter(buff => buff.active && buff.kind === 'initialComboPoints').reduce((sum, buff) => sum + Math.max(0, Number(buff.value) || 0), 0),
  );
  const effectiveComboMultiplier = $derived(
    Math.max(Number(heavyComboMultiplier), Math.min(12, Math.floor(initialComboPoints / 20) + 1)),
  );
  const enemyArmorReductionPct = $derived(aura === 'corrosiveProjection' ? 18 : 0);
  const totalStats = $derived(result?.case?.weaponStats?.[0] ?? null);
  const firstHit = $derived(result?.simulation?.runs?.[0]?.firstHitDamage ?? 0);
  const firstHitStatusDamage = $derived(result?.simulation?.runs?.[0]?.firstHitStatusDamage ?? 0);
  const selectedAttack = $derived(weaponProfile?.attackModes.find(mode => mode.id === attackMode) ?? null);
  const shownDamageTypes = $derived(Object.entries(totalStats?.finalDamageTypes ?? {}).map(([kind, amount]) => {
    const scale = Number(totalStats?.moddedBaseDamage ?? 0) / 32;
    const value = Number(amount);
    const quantized = scale > 0 ? Math.sign(value) * Math.floor(Math.abs(value / scale) + 0.5) * scale : value;
    const chargeMultiplier = Number(result?.case?.simulationParams?.slamCapacitorMultiplier ?? 1);
    const comboMultiplier = Number(result?.case?.simulationParams?.heavyAttackComboMultiplier ?? 1);
    return [kind, quantized * chargeMultiplier * comboMultiplier] as [string, number];
  }));
  const calculation = $derived.by(() => {
    if (!result) return null;
    const run = result.simulation?.runs?.[0] ?? {};
    const c = result.case ?? {};
    const stats = c.weaponStats?.[0] ?? {};
    const params = c.simulationParams ?? {};
    const target = c.enemyConfig ?? {};
    const attack = c.attackProfile ?? {};
    const attackBase = Number(attack.baseDamage ?? 0);
    const moddedBase = Number(stats.moddedBaseDamage ?? attackBase);
    const baseDamageFactor = attackBase > 0 ? moddedBase / attackBase : 1;
    const charges = Number(params.slamCapacitorCharges ?? 0);
    const chargeBonusPct = charges * Number(weaponProfile?.slamCapacitor?.damageBonusPerCharge ?? 250);
    const chargeFactor = Number(params.slamCapacitorMultiplier ?? 1);
    const combo = Number(params.heavyAttackComboMultiplier ?? 1);
    const critEvent = (run.debugLog ?? []).find((event: any) => event.kind === 'Projectile Hit');
    const critTier = Number(critEvent?.critTier ?? 0);
    const baseCrit = Number(stats.baseCritMultiplier ?? stats.finalCritMultiplier ?? 1);
    const critCode = Math.floor(Math.min(32, Math.max(0, baseCrit)) * (4095 / 32) + 0.5);
    const quantizedBaseCrit = critCode * (32 / 4095);
    const critMult = stats.baseCritMultiplier !== undefined
      ? quantizedBaseCrit * (1 + Number(stats.relativeCritDamageBonus ?? 0)) + Number(stats.flatCritDamageBonus ?? 0)
      : Number(stats.finalCritMultiplier ?? 1);
    const critFactor = critTier === 0 ? 1 : 1 + critTier * (critMult - 1);
    const headshot = Number(params.headshotChance ?? 0) > 0;
    const headMultiplier = headshot ? Math.max(1, Number(target.headshotMultiplier ?? 1)) : 1;
    const effectiveCritFactor = critTier > 0 && headshot
      ? 1 + critTier * (2 * critMult - 1)
      : critFactor;
    const armor = Number(target.armor ?? 0);
    const armorFactor = armor <= 0 ? 1 : armor <= 2700
      ? 1 - 0.9 * Math.sqrt(armor / 2700)
      : 300 / (300 + armor);
    const armorReductionPct = (1 - armorFactor) * 100;
    const faction = String(target.faction ?? '');
    const typeFactor = (kind: string) => {
      if (faction.toLowerCase() === 'grineer' && kind.toLowerCase() === 'impact') return 1.5;
      if (faction.toLowerCase() === 'orokin') {
        if (['puncture', 'viral'].includes(kind.toLowerCase())) return 1.5;
        if (kind.toLowerCase() === 'radiation') return 0.5;
      }
      return 1;
    };
    const globalFactor = (1 + Number(stats.simulationAdditiveDamageBonus ?? 0)) * (1 + Number(stats.simulationFactionDamageBonus ?? 0)) * Number(target.damageResistance ?? 1);
    let overguard = Number(target.overguard ?? 0);
    let shields = Number(target.shields ?? 0);
    let predictedHit = 0;
    const hitTypeRows = shownDamageTypes.map(([kind, amount]) => {
      const afterFaction = amount * typeFactor(kind) * effectiveCritFactor * headMultiplier * globalFactor;
      const over = Math.min(afterFaction, overguard);
      overguard -= over;
      let left = afterFaction - over;
      const shield = Math.min(left, shields);
      shields -= shield;
      left -= shield;
      const afterTarget = over + shield + left * armorFactor;
      predictedHit += afterTarget;
      return { kind, amount, afterFaction, afterTarget };
    });
    const slamFactor = Number(params.slamCapacitorMultiplier ?? 1);
    const electricProcBase = moddedBase * combo * slamFactor * effectiveCritFactor * headMultiplier * globalFactor * typeFactor('Electricity') * 0.5;
    const procOver = Math.min(electricProcBase, overguard);
    const procLeftAfterOverguard = electricProcBase - procOver;
    const procShield = Math.min(procLeftAfterOverguard, shields);
    const predictedProc = procOver + procShield + (procLeftAfterOverguard - procShield) * armorFactor;
    return {
      attackBase, moddedBase, baseDamageFactor, charges, chargeBonusPct, chargeFactor, combo,
      critTier, critMult, critFactor: effectiveCritFactor, headshot, headMultiplier,
      armor, armorFactor, armorReductionPct, hitTypeRows, predictedHit, electricProcBase, predictedProc,
      hasElectricProc: String(run.forcedStatus ?? '') === 'Electricity' && Number(run.firstHitStatusDamage ?? 0) > 0,
      damageBonusPct: (baseDamageFactor - 1) * 100,
    };
  });

  function chooseMod(index: number, name: string) {
    const mod = mods.find(m => m.name === name);
    slots[index] = { mod: name, rank: mod?.maxRank ?? 0, polarity: slots[index].polarity };
    saveCurrentWeaponBuild();
    result = null;
  }
  function removeMod(index: number) { slots[index] = { ...slots[index], mod: '', rank: 0 }; saveCurrentWeaponBuild(); result = null; }
  function setRank(index: number, value: string) {
    const mod = mods.find(m => m.name === slots[index].mod);
    const parsed = Number(value);
    slots[index] = { ...slots[index], rank: Math.min(mod?.maxRank ?? 0, Math.max(0, Number.isFinite(parsed) ? Math.trunc(parsed) : 0)) };
    saveCurrentWeaponBuild();
    result = null;
  }
  function saveCurrentWeaponBuild() {
    weaponBuilds = { ...weaponBuilds, [weapon]: slots.map(slot => ({ ...slot })) };
  }
  async function loadMods(forWeapon: string) {
    const [weaponMods, profile] = await Promise.all([
      invoke<ModChoice[]>('mods_for_weapon', { weapon: forWeapon }),
      invoke<WeaponProfile>('weapon_profile', { weapon: forWeapon }),
    ]);
    mods = weaponMods;
    weaponProfile = profile;
    if (!profile.attackModes.some(mode => mode.id === attackMode)) attackMode = profile.attackModes[0]?.id ?? 'default';
    if (profile.name !== 'Arca Titron') slamCharges = 0;
    heavyComboMultiplier = 1;
    const saved = weaponBuilds[forWeapon] ?? Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' }));
    slots = saved.map(slot => {
      const compatible = mods.find(mod => mod.name === slot.mod);
      return compatible
        ? { ...slot, rank: Math.min(compatible.maxRank, Math.max(0, Number(slot.rank) || 0)) }
        : { ...slot, mod: '', rank: 0 };
    });
    weaponBuilds = { ...weaponBuilds, [forWeapon]: slots.map(slot => ({ ...slot })) };
    result = null;
  }
  async function editWeaponSlot(slot: WeaponSlot) {
    error = '';
    saveCurrentWeaponBuild();
    selectedWeaponSlot = slot;
    weapon = loadoutWeapons[slot];
    try { await loadMods(weapon); }
    catch (e) { error = String(e); mods = []; }
  }
  async function setLoadoutWeapon(slot: WeaponSlot, value: string) {
    if (selectedWeaponSlot === slot) saveCurrentWeaponBuild();
    loadoutWeapons = { ...loadoutWeapons, [slot]: value };
    if (selectedWeaponSlot === slot) {
      weapon = value;
      try { await loadMods(value); }
      catch (e) { error = String(e); mods = []; }
    }
  }
  function addExtraBuff() {
    if (!newBuff.source.trim() || !Number.isFinite(Number(newBuff.value)) || Number(newBuff.value) === 0) return;
    extraBuffs = [...extraBuffs, { ...newBuff, source: newBuff.source.trim(), value: Number(newBuff.value) }];
    result = null;
  }
  async function calculate() {
    if (!data) return;
    loading = true; error = ''; result = null;
    try {
      result = await invoke<Result>('build_result', {
        request: {
          weapon, enemy, level: Number(level), steelPath, hitZone, critMode, headshotMultiplier: Number(headMultiplier), samples: 1, attackMode,
          slamCapacitorCharges: Number(slamCharges), heavyAttackComboMultiplier: Number(effectiveComboMultiplier),
          mods: slots.filter(s => s.mod).map(s => ({ name: s.mod, rank: s.rank })),
          loadoutBonuses,
          enemyArmorReductionPct: Number(enemyArmorReductionPct),
          loadoutContext: {
            warframe, weapons: loadoutWeapons, selectedWeaponSlot, companion, focusSchool, parazon,
            aura, shards, frameArcanes, tenaciousBondActive, extraBuffs,
          },
        },
      });
    } catch (e) { error = String(e); }
    finally { loading = false; }
  }
</script>

<svelte:head><title>Warframe Damage Lab</title><meta name="description" content="Local Warframe weapon build simulator" /></svelte:head>

<main>
  <header class="topbar">
    <div class="brand"><div class="mark">W</div><div><div class="eyebrow">LOCAL BUILD LAB</div><h1>Warframe Damage Lab</h1></div></div>
    <div class="status"><span class="pulse"></span> Rust simulation engine <span class="separator">/</span> Public Export data</div>
  </header>
  <div class="intro"><div><div class="eyebrow">WEAPON WORKBENCH</div><h2>Build a loadout.<br/><em>See what it does.</em></h2></div><p>Choose a weapon, set its mods, and check a first hit against a scaled enemy. Results are generated locally from the included data snapshot.</p></div>

  {#if error}<div class="error">{error}</div>{/if}
  {#if !data && !error}<div class="loading">Loading the local catalogs…</div>{/if}

  <section class="panel loadout-overview">
    <div class="panel-heading"><div><div class="eyebrow">ARSENAL / LOADOUT</div><h3>Equipment</h3></div><span class="tag">LOCAL CONFIGURATION</span></div>
    <div class="equipment-grid">
      <label class="equipment-row frame-row"><span class="equipment-icon">✦</span><span class="equipment-kind">WARFRAME</span><select bind:value={warframe} onchange={() => result = null}><option value="">Choose a Warframe</option>{#each data?.warframes ?? [] as frame}<option value={frame}>{frame}</option>{/each}</select><span class="equipment-rank">MAX RANK</span></label>
      <div class:equipment-selected={selectedWeaponSlot === 'primary'} class="equipment-row"><span class="equipment-icon">Ⅰ</span><span class="equipment-kind">PRIMARY</span><select value={loadoutWeapons.primary} onchange={(e) => setLoadoutWeapon('primary', e.currentTarget.value)}>{#each data?.primaryWeapons ?? [] as item}<option value={item}>{item}</option>{/each}</select><button class="equip-upgrade" onclick={() => editWeaponSlot('primary')}>{selectedWeaponSlot === 'primary' ? 'EDITING' : 'UPGRADE'}</button></div>
      <div class:equipment-selected={selectedWeaponSlot === 'secondary'} class="equipment-row"><span class="equipment-icon">Ⅱ</span><span class="equipment-kind">SECONDARY</span><select value={loadoutWeapons.secondary} onchange={(e) => setLoadoutWeapon('secondary', e.currentTarget.value)}>{#each data?.secondaryWeapons ?? [] as item}<option value={item}>{item}</option>{/each}</select><button class="equip-upgrade" onclick={() => editWeaponSlot('secondary')}>{selectedWeaponSlot === 'secondary' ? 'EDITING' : 'UPGRADE'}</button></div>
      <div class:equipment-selected={selectedWeaponSlot === 'melee'} class="equipment-row"><span class="equipment-icon">Ⅲ</span><span class="equipment-kind">MELEE</span><select value={loadoutWeapons.melee} onchange={(e) => setLoadoutWeapon('melee', e.currentTarget.value)}>{#each data?.meleeWeapons ?? [] as item}<option value={item}>{item}</option>{/each}</select><button class="equip-upgrade" onclick={() => editWeaponSlot('melee')}>{selectedWeaponSlot === 'melee' ? 'EDITING' : 'UPGRADE'}</button></div>
      <label class="equipment-row"><span class="equipment-icon">◇</span><span class="equipment-kind">COMPANION</span><select bind:value={companion} onchange={() => result = null}><option value="">None selected</option>{#each data?.companions ?? [] as item}<option value={item}>{item}</option>{/each}</select><span></span></label>
      <label class="equipment-row"><span class="equipment-icon">⌘</span><span class="equipment-kind">FOCUS SCHOOL</span><select bind:value={focusSchool} onchange={() => result = null}>{#each focusSchools as school}<option value={school}>{school}</option>{/each}</select><span></span></label>
      <label class="equipment-row"><span class="equipment-icon">▱</span><span class="equipment-kind">PARAZON</span><input bind:value={parazon} aria-label="Parazon configuration name" onchange={() => result = null}/><span class="equipment-rank">CONFIG</span></label>
    </div>
    <p class="loadout-caption">Choose a weapon slot to edit its independent mods and calculate its hit. This loadout is held locally in the editor; it is not saved or optimized automatically.</p>
  </section>

  <div class="layout">
    <div class="build-column">
    <section class="panel build-panel">
      <div class="panel-heading"><div><div class="eyebrow">01 / LOADOUT</div><h3>Weapon & mods</h3></div><span class="counter">{slots.filter(s => s.mod).length} / 8</span></div>
      <div class="active-weapon"><span>{selectedWeaponSlot.toUpperCase()} / SELECTED WEAPON</span><b>{weapon}</b></div>
      {#if weaponProfile?.isMelee}
        <label class="field melee-mode"><span>MELEE ATTACK</span><select bind:value={attackMode} onchange={() => result = null}>{#each weaponProfile.attackModes as mode}<option value={mode.id}>{mode.label}</option>{/each}</select></label>
        {#if selectedAttack}<div class="attack-meta">{#if selectedAttack.radius > 0}<span>RADIAL RANGE <b>{(selectedAttack.radius + ((weaponProfile.slamCapacitor && selectedAttack.isSlam) ? slamCharges * weaponProfile.slamCapacitor.rangeBonusPerCharge : 0)).toFixed(1)} m</b></span>{/if}{#if selectedAttack.windUp > 0}<span>WIND-UP <b>{selectedAttack.windUp.toFixed(2)} s</b></span>{/if}{#if weaponProfile.range}<span>WEAPON RANGE <b>{weaponProfile.range.toFixed(1)} m</b></span>{/if}{#if selectedAttack.forcedProcs?.length}<span>FORCED EFFECTS <b>{selectedAttack.forcedProcs.join(', ')}</b></span>{/if}</div>{/if}
        {#if weaponProfile.slamCapacitor && selectedAttack?.isSlam}
          <label class="field mechanic-field"><span>SLAM CAPACITOR CHARGES</span><select value={slamCharges} onchange={(e) => { slamCharges = Number(e.currentTarget.value); result = null; }}>{#each Array.from({length: weaponProfile.slamCapacitor.maxCharges + 1}, (_, i) => i) as count}<option value={count}>{count} {count === 1 ? 'charge' : 'charges'} · +{count * weaponProfile.slamCapacitor.damageBonusPerCharge}% damage</option>{/each}</select><small>Consumed by this slam · +{slamCharges * weaponProfile.slamCapacitor.rangeBonusPerCharge} m radial range</small></label>
        {/if}
        {#if selectedAttack?.isHeavyAttack}
          <label class="field mechanic-field"><span>HEAVY ATTACK COMBO MULTIPLIER</span><select value={heavyComboMultiplier} onchange={(e) => { heavyComboMultiplier = Number(e.currentTarget.value); result = null; }}>{#each Array.from({length: 12}, (_, i) => i + 1) as tier}<option value={tier}>{tier}× damage</option>{/each}</select><small>At 0 combo the multiplier is 1×. Ready Steel’s +24 initial combo starts at 2×.</small></label>
        {/if}
      {/if}
      <div class="capacity-row"><div><div class="field-label">MOD CAPACITY</div><small>Weapon rank + mastery rank{catalyst ? ' · catalyst installed' : ''}</small></div><div class="capacity-input"><b>{totalDrain} <i>/ {capacity}</i></b></div></div>
      <div class="catalyst-toggle"><label>WEAPON RANK <input type="number" min="0" max="30" bind:value={weaponRank}/></label><label>MASTERY RANK <input type="number" min="0" max="30" bind:value={masteryRank}/></label><label class="catalyst-check"><input type="checkbox" bind:checked={catalyst}/> Orokin Catalyst</label><span class="tag">CAPACITY</span></div>
      <div class="slots">
        {#each slots as slot, i}
          <div class="slot-row">
            <div class="slot-index">{String(i + 1).padStart(2, '0')}</div>
            <div class="slot-content">
              <select aria-label={`Mod in slot ${i + 1}`} value={slot.mod} onchange={(e) => chooseMod(i, e.currentTarget.value)}>
                <option value="">Empty mod slot</option>
                {#each selectedMods as mod}<option value={mod.name}>{mod.name} · {mod.polarity.replace('AP_', '')}</option>{/each}
              </select>
              <div class="slot-options">
                <select aria-label={`Polarity in slot ${i + 1}`} bind:value={slot.polarity} onchange={() => { saveCurrentWeaponBuild(); result = null; }}>
                  {#each polarities as p}<option value={p.key}>{p.label}</option>{/each}
                </select>
                {#if slot.mod}
                  <label class="rank-control">RANK <input aria-label={`Rank for ${slot.mod}`} type="number" min="0" max={mods.find(m => m.name === slot.mod)?.maxRank ?? 0} value={slot.rank} onchange={(e) => setRank(i, e.currentTarget.value)} /></label>
                  <button class="clear" aria-label="Remove mod" onclick={() => removeMod(i)}>×</button>
                {/if}
              </div>
            </div>
          </div>
        {/each}
      </div>
      <div class="search"><span>⌕</span><input placeholder="Find a mod…" bind:value={search}/><small>{selectedMods.length} available</small></div>
      <p class="fineprint">Only mods accepted by this weapon’s compatibility rules are listed. Capacity uses Public Export base drain and rank; polarity cost is a preview and special mod rules are not applied.</p>
    </section>
    <section class="panel squad-panel">
      <div class="panel-heading"><div><div class="eyebrow">02 / WARFRAME & SQUAD</div><h3>Build effects</h3></div><span class="counter">{loadoutBonuses.length} ACTIVE</span></div>
      <label class="field"><span>AURA</span><select bind:value={aura} onchange={() => result = null}><option value="none">No aura selected</option><option value="steelCharge">Steel Charge · +60% melee damage</option><option value="readySteel">Ready Steel · +24 initial melee combo</option><option value="corrosiveProjection">Corrosive Projection · −18% enemy armor</option><option value="other">Other aura · tracked only</option></select></label>
      <div class="subsection-heading"><b>ARCHON SHARDS</b><small>Five Warframe slots</small></div>
      <div class="shard-slots">
        {#each shards as shard, i}
          <div class="shard-row"><span class="slot-index">{String(i + 1).padStart(2, '0')}</span><select aria-label={`Archon shard ${i + 1}`} bind:value={shard.effect} onchange={() => result = null}>{#each shardEffects as option}<option value={option.value}>{option.label}</option>{/each}</select><label class="shard-tau"><input type="checkbox" bind:checked={shard.tauforged} disabled={shard.effect === 'none' || shard.effect === 'other'} onchange={() => result = null}/> Tauforged</label>{#if shard.effect === 'violetMeleeCrit'}<label class="shard-tau"><input type="checkbox" bind:checked={shard.violetHighEnergy} onchange={() => result = null}/> Max energy ≥500</label>{/if}</div>
        {/each}
      </div>
      <div class="subsection-heading"><b>WARFRAME ARCANES</b><small>Turn on only when the buff is active</small></div>
      <div class="arcane-slots">
        {#each frameArcanes as arcane, i}
          <div class="arcane-row"><span class="slot-index">{i + 1}</span><select aria-label={`Warframe arcane ${i + 1}`} bind:value={arcane.name} onchange={() => result = null}>{#each arcaneChoices as choice}<option value={choice.value}>{choice.label}</option>{/each}</select><label class="shard-tau"><input type="checkbox" bind:checked={arcane.active} disabled={arcane.name === 'none' || arcane.name === 'other'} onchange={() => result = null}/> Buff active</label></div>
        {/each}
      </div>
      <label class="steel-toggle bond-toggle"><input type="checkbox" bind:checked={tenaciousBondActive} onchange={() => result = null}/><span class="switch"></span><span><b>Tenacious Bond</b><small>+1.2× final crit multiplier when companion crit chance is over 50%</small></span><span class="tag">CONDITIONAL</span></label>
      <div class="subsection-heading"><b>OTHER ACTIVE BUFFS</b><small>Enter the effective in-mission value</small></div>
      <div class="extra-buffs">
        {#each extraBuffs as buff, i}
          <div class="extra-buff-row"><input aria-label="Buff source" placeholder="Source (e.g. ability)" bind:value={buff.source} onchange={() => result = null}/><select aria-label="Buff effect" bind:value={buff.kind} onchange={() => result = null}>{#each buffKinds as kind}<option value={kind.value}>{kind.label}</option>{/each}</select><input aria-label="Buff amount" type="number" step="0.1" bind:value={buff.value} onchange={() => result = null}/>{#if buff.kind === 'elementalPct'}<select aria-label="Element" bind:value={buff.element} onchange={() => result = null}>{#each ['Heat','Cold','Electricity','Toxin','Blast','Corrosive','Gas','Magnetic','Radiation','Viral'] as element}<option value={element}>{element}</option>{/each}</select>{/if}<label class="buff-active"><input type="checkbox" bind:checked={buff.active} onchange={() => result = null}/> Active</label><button class="clear" aria-label="Remove buff" onclick={() => { extraBuffs = extraBuffs.filter((_, index) => index !== i); result = null; }}>×</button></div>
        {/each}
        <div class="extra-buff-row add-buff-row"><input aria-label="New buff source" placeholder="Buff source" bind:value={newBuff.source}/><select aria-label="New buff effect" bind:value={newBuff.kind}>{#each buffKinds as kind}<option value={kind.value}>{kind.label}</option>{/each}</select><input aria-label="New buff amount" type="number" step="0.1" bind:value={newBuff.value}/>{#if newBuff.kind === 'elementalPct'}<select aria-label="New buff element" bind:value={newBuff.element}>{#each ['Heat','Cold','Electricity','Toxin','Blast','Corrosive','Gas','Magnetic','Radiation','Viral'] as element}<option value={element}>{element}</option>{/each}</select>{/if}<button class="add-buff" onclick={addExtraBuff}>Add</button></div>
      </div>
      <p class="fineprint">Supported direct effects update the hit calculation. Other shard and arcane choices can be recorded in the loadout but are not counted unless entered as an active buff above.</p>
    </section>
    </div>

    <section class="right-column">
      <section class="panel target-panel">
        <div class="panel-heading"><div><div class="eyebrow">02 / TARGET</div><h3>Enemy setup</h3></div><span class="target-icon">⌖</span></div>
        <div class="target-grid">
          <label class="field"><span>ENEMY</span><select bind:value={enemy} onchange={() => result = null}>{#each data?.enemies ?? [] as item}<option>{item}</option>{/each}</select></label>
          <label class="field"><span>BASE LEVEL</span><input type="number" min="1" max="999" bind:value={level} onchange={() => result = null}/></label>
        </div>
        <label class="steel-toggle"><input type="checkbox" bind:checked={steelPath} onchange={() => result = null}/><span class="switch"></span><span><b>Steel Path</b><small>Apply Steel Path enemy scaling</small></span><span class="tag">OPTIONAL</span></label>
        <div class="divider"></div>
        <div class="eyebrow">HIT CONDITIONS</div>
        <div class="segmented"><button class:active={hitZone === 'body'} onclick={() => { hitZone = 'body'; result = null; }}>Body</button><button class:active={hitZone === 'head'} onclick={() => { hitZone = 'head'; result = null; }}>Head</button></div>
        {#if hitZone === 'head'}<label class="field compact"><span>HEADSHOT MULTIPLIER <small>Editable assumption</small></span><input type="number" min="1" step="0.1" bind:value={headMultiplier} onchange={() => result = null}/></label>{/if}
        <label class="field compact"><span>CRITICAL HIT</span><select bind:value={critMode} onchange={() => result = null}><option value="normal">Use weapon’s normal crit chance</option><option value="noncrit">Force non-critical hit</option><option value="crit">Force a critical hit</option></select></label>
        <button class="calculate" disabled={!data || loading} onclick={calculate}>{loading ? 'Calculating…' : 'Calculate first hit'}<span>↗</span></button>
      </section>

      <section class="panel results-panel">
        <div class="panel-heading"><div><div class="eyebrow">03 / READOUT</div><h3>Damage preview</h3></div><span class="readout-dot"></span></div>
        {#if result}
          <div class="damage-number">{Math.round(firstHit).toLocaleString()}<small>damage</small></div>
          <div class="result-caption">Simulated {weaponProfile?.isMelee ? 'melee hit' : 'first hit'} · {result.case?.attackProfile?.label ?? hitZone} · {hitZone}{result.case?.simulationParams?.heavyAttackComboMultiplier > 1 ? ` · ${result.case.simulationParams.heavyAttackComboMultiplier}× combo` : ''} · {critMode === 'normal' ? 'normal crit roll' : critMode === 'crit' ? 'forced crit' : 'forced non-crit'}</div>
          {#if firstHitStatusDamage > 0}<div class="proc-readout">+ {Math.round(firstHitStatusDamage).toLocaleString()} immediate {result.simulation.runs[0].forcedStatus} proc damage</div>{/if}
          <div class="stat-grid">
            <div class="stat"><span>CRIT CHANCE</span><b>{(totalStats?.finalCritChance ?? 0).toFixed(1)}<i>%</i></b></div>
            <div class="stat"><span>CRIT MULTIPLIER</span><b>{(totalStats?.finalCritMultiplier ?? 1).toFixed(2)}<i>×</i></b></div>
            <div class="stat"><span>STATUS CHANCE</span><b>{(totalStats?.finalStatusChance ?? 0).toFixed(1)}<i>%</i></b></div>
            <div class="stat"><span>FIRE RATE</span><b>{(totalStats?.finalFireRate ?? 0).toFixed(2)}<i>/s</i></b></div>
          </div>
          <div class="damage-types"><div class="field-label">ATTACK DAMAGE / TYPE BEFORE TARGET</div>{#each shownDamageTypes as [kind, amount]}<span>{kind}<b>{amount.toFixed(2)}</b></span>{/each}</div>
          {#if calculation}
            <details class="calculation-breakdown">
              <summary>How this number was calculated</summary>
              <div class="calc-steps">
                <div class="calc-step"><b>1 · Start with the attack</b><code>{calculation.attackBase.toFixed(2)} base attack damage</code></div>
                <div class="calc-step"><b>2 · Apply damage mods</b><code>{calculation.attackBase.toFixed(2)} × {calculation.baseDamageFactor.toFixed(3)} = {calculation.moddedBase.toFixed(2)} modded base damage</code><small>{calculation.damageBonusPct >= 0 ? '+' : ''}{calculation.damageBonusPct.toFixed(1)}% base-damage bonus from equipped mods.</small></div>
                {#if calculation.charges > 0}
                  <div class="calc-step"><b>3 · Add Slam Capacitor</b><code>(1 + {calculation.damageBonusPct.toFixed(1)}% + {calculation.chargeBonusPct.toFixed(0)}%) ÷ (1 + {calculation.damageBonusPct.toFixed(1)}%) = {calculation.chargeFactor.toFixed(3)}×</code><small>{calculation.charges} charge{calculation.charges === 1 ? '' : 's'} add {calculation.chargeBonusPct.toFixed(0)}% to base damage.</small></div>
                {/if}
                {#if selectedAttack?.isHeavyAttack}
                  <div class="calc-step"><b>{calculation.charges > 0 ? '4' : '3'} · Apply heavy-attack combo</b><code>× {calculation.combo.toFixed(2)} combo multiplier</code></div>
                {/if}
                <div class="calc-step"><b>Damage types before the target</b>{#each shownDamageTypes as [kind, amount]}<code>{kind}: {amount.toFixed(2)}</code>{/each}<small>Damage types are quantized to 1/32 of modded base damage ({(calculation.moddedBase / 32).toFixed(3)} per step), then charge and combo multipliers are applied.</small></div>
                <div class="calc-step"><b>Apply critical, hit-location, and target effects</b>{#each calculation.hitTypeRows as row}<code>{row.kind}: {row.amount.toFixed(2)} × faction/crit/head factors → {row.afterTarget.toFixed(2)} after target defenses</code>{/each}<code>Armor: {calculation.armor.toFixed(2)} · {calculation.armorReductionPct.toFixed(1)}% reduction · ×{calculation.armorFactor.toFixed(4)} to health damage</code><small>Crit tier {calculation.critTier}; critical damage factor ×{calculation.critFactor.toFixed(3)}{calculation.headshot ? ` · headshot ×${calculation.headMultiplier.toFixed(2)}` : ''}. Shields and overguard absorb damage before armor applies to health.</small></div>
                <div class="calc-result"><span>Predicted direct hit</span><code>{calculation.predictedHit.toFixed(2)} → {Math.round(firstHit).toLocaleString()} displayed</code></div>
                {#if calculation.hasElectricProc}
                  <div class="calc-step"><b>Immediate Electricity proc</b><code>{calculation.moddedBase.toFixed(2)} × 0.5 × {calculation.chargeFactor.toFixed(3)} × {calculation.combo.toFixed(2)} × hit and target factors = {calculation.predictedProc.toFixed(2)}</code><small>The immediate proc starts at 50% of modded base damage and uses the same charge, combo, hit, and target factors.</small></div>
                {/if}
              </div>
            </details>
          {/if}
          <details><summary>Model notes & limitations</summary><ul>{#each result.simulation.runs[0].limitations as note}<li>{note}</li>{/each}{#if weaponProfile?.isMelee}<li>Attack totals come from Public Export. Arca Titron capacitor bonuses are additive with base-damage mods, and the guaranteed Electricity proc is shown separately. Heavy attack combo tier is configured separately. Stance-specific combo multipliers, radial multi-target/falloff, and exact attack timing remain outside this model.</li>{/if}</ul></details>
        {:else}
          <div class="empty-result"><div class="crosshair">＋</div><b>Your build, in numbers.</b><p>Set the weapon, enemy, hit location, and mods, then calculate a first hit.</p></div>
        {/if}
      </section>
    </section>
  </div>
  <footer><span>WARFRAME DAMAGE LAB <i>0.1</i></span><span>Locally calculated · Results are estimates where model limits apply</span></footer>
</main>

<style>
  :global(*){box-sizing:border-box} :global(body){margin:0;background:#0c0d0f;color:#e8e8e6;font-family:Inter,ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;font-size:14px;color-scheme:dark} :global(button),:global(input),:global(select){font:inherit;color-scheme:dark}
  main{max-width:1220px;margin:auto;padding:0 40px}.topbar{height:82px;border-bottom:1px solid #25272a;display:flex;align-items:center;justify-content:space-between}.brand{display:flex;align-items:center;gap:12px}.mark{width:34px;height:34px;border:1px solid #d5ef52;color:#d5ef52;display:grid;place-items:center;font-weight:800;font-size:18px;transform:rotate(45deg)}.mark::first-letter{transform:rotate(-45deg)}.eyebrow{font-size:10px;font-weight:800;letter-spacing:1.55px;color:#a6bd36}.brand h1{font-size:15px;margin:3px 0 0;letter-spacing:.1px}.status{color:#999c9d;font-size:11px;display:flex;align-items:center;gap:9px}.pulse,.readout-dot{height:7px;width:7px;background:#d5ef52;border-radius:50%;box-shadow:0 0 12px #d5ef5280}.separator{color:#46484b}.intro{display:flex;justify-content:space-between;align-items:end;padding:37px 0 30px}.intro h2{font-size:37px;line-height:1.08;letter-spacing:-1.6px;margin:10px 0 0;font-weight:600}.intro h2 em{font-style:normal;color:#d5ef52}.intro p{max-width:370px;color:#aeb3b1;line-height:1.65;margin:0 0 3px;font-size:12px}.layout{display:grid;grid-template-columns:1.02fr .98fr;gap:17px;align-items:start}.panel{background:#121416;border:1px solid #34383b;border-radius:5px;padding:21px}.panel-heading{display:flex;justify-content:space-between;align-items:center;margin-bottom:20px}.panel-heading h3{margin:5px 0 0;font-size:17px;font-weight:600}.counter{font-size:11px;color:#c1c5c3;border:1px solid #464a4d;padding:5px 8px;border-radius:3px}.field{display:flex;flex-direction:column;gap:8px;margin-bottom:16px}.field>span,.field-label{font-size:10px;letter-spacing:1.1px;font-weight:750;color:#a6abaa}.field select,.field input,.slot-content select,.rank-control input,.search input{color:#f0f2ed;background:#191c1e;border:1px solid #424749;border-radius:3px;padding:10px 11px;outline:none;min-width:0}.field select option,.slot-content select option{background:#191c1e;color:#f0f2ed}.field select:focus,.field input:focus,.slot-content select:focus{border-color:#bfd44a;box-shadow:0 0 0 1px #bfd44a55}.capacity-row{display:flex;justify-content:space-between;align-items:center;padding:11px 0 14px;border-bottom:1px solid #34383a}.capacity-row small,.steel-toggle small{display:block;color:#a3a8a6;font-size:11px;margin-top:4px}.capacity-input{display:flex;align-items:center;gap:12px}.capacity-input b{font-size:13px;color:#d5ef52}.capacity-input i{font-style:normal;color:#aeb3b0;font-weight:500}.catalyst-toggle{height:42px;display:flex;align-items:center;gap:9px;color:#c2c7c4;font-size:11px}.tag{border:1px solid #464b4d;border-radius:3px;color:#b3b9b6;padding:4px 6px;font-size:9px;font-weight:800;letter-spacing:.8px}.slots{display:grid;gap:7px}.slot-row{display:flex;gap:9px;align-items:stretch}.slot-index{width:28px;display:grid;place-items:center;font-size:10px;color:#a6abaa;border:1px solid #34383a;border-radius:3px}.slot-content{flex:1;min-width:0;display:grid;gap:5px}.slot-content>select{width:100%;padding:9px;font-size:12px}.slot-options{display:flex;gap:6px;align-items:center;min-height:29px}.slot-options select{padding:6px 8px;font-size:11px;color:#e0e4e0}.rank-control{margin-left:auto;color:#a6abaa;font-size:9px;letter-spacing:.7px;display:flex;align-items:center;gap:6px}.rank-control input{width:48px;padding:5px 6px;font-size:11px}.clear{background:none;border:0;color:#b0b5b3;font-size:18px;cursor:pointer;padding:0 7px}.search{margin-top:13px;border:1px solid #424749;background:#191c1e;border-radius:3px;display:flex;align-items:center;padding:0 9px;gap:8px;color:#b3b9b6}.search input{border:0;background:none;flex:1;padding:9px 0;font-size:12px}.search small{font-size:10px;color:#a3a8a6}.fineprint{font-size:10px;line-height:1.55;color:#a0a6a3;margin:12px 0 0}.right-column{display:grid;gap:17px}.target-icon{font-size:20px;color:#d5ef52}.target-grid{display:grid;grid-template-columns:1fr .45fr;gap:12px}.steel-toggle{display:flex;align-items:center;gap:9px;padding:10px;background:#191c1e;border:1px solid #34383a;border-radius:3px;cursor:pointer}.steel-toggle input{display:none}.switch{width:25px;height:14px;border-radius:10px;background:#454b4d;position:relative;transition:.15s}.switch:after{content:"";position:absolute;left:2px;top:2px;width:10px;height:10px;background:#c0c5c2;border-radius:50%;transition:.15s}.steel-toggle input:checked+.switch{background:#59651c}.steel-toggle input:checked+.switch:after{left:13px;background:#d5ef52}.steel-toggle b{font-size:12px}.steel-toggle .tag{margin-left:auto}.divider{height:1px;background:#34383a;margin:18px 0}.segmented{display:flex;background:#191c1e;padding:3px;border:1px solid #383d3f;border-radius:3px;margin:9px 0 14px}.segmented button{flex:1;background:transparent;border:0;color:#b3b9b6;padding:8px;border-radius:2px;font-size:12px;cursor:pointer}.segmented button.active{background:#2b3020;color:#e0f67c}.compact{margin:12px 0}.compact>span{display:flex;justify-content:space-between}.compact>span small{font-size:10px;letter-spacing:0;color:#a0a6a3;font-weight:500}.compact input,.compact select{padding:9px 10px}.calculate{width:100%;border:0;background:#d5ef52;color:#171a0d;border-radius:3px;padding:12px 14px;text-align:left;font-weight:750;font-size:12px;cursor:pointer;margin-top:4px}.calculate span{float:right;font-size:15px;line-height:12px}.calculate:disabled{opacity:.65;cursor:default}.results-panel{min-height:300px}.results-panel .panel-heading{margin-bottom:13px}.empty-result{min-height:210px;border:1px dashed #424749;border-radius:3px;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:20px}.crosshair{font-size:27px;color:#d5ef52;margin-bottom:9px}.empty-result b{font-size:14px}.empty-result p{max-width:230px;color:#a0a6a3;font-size:11px;line-height:1.6}.damage-number{font-size:45px;font-weight:650;letter-spacing:-2px;color:#d5ef52;display:flex;align-items:baseline;gap:9px}.damage-number small{font-size:11px;letter-spacing:.6px;text-transform:uppercase;color:#aeb4b1;font-weight:600}.result-caption{font-size:11px;color:#b3b9b6;margin-top:1px}.stat-grid{display:grid;grid-template-columns:1fr 1fr;border-top:1px solid #383d3f;border-bottom:1px solid #383d3f;margin:17px 0}.stat{padding:11px 7px;border-bottom:1px solid #303537}.stat:nth-child(odd){border-right:1px solid #303537}.stat:nth-child(n+3){border-bottom:0}.stat span{font-size:9px;letter-spacing:.9px;color:#a5aba8;font-weight:750}.stat b{display:block;font-size:17px;margin-top:4px;font-weight:550}.stat i{font-size:11px;color:#b3b9b6;font-style:normal;margin-left:3px}.damage-types{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin:14px 0}.damage-types .field-label{grid-column:1/-1}.damage-types span{display:flex;justify-content:space-between;color:#c1c6c3;font-size:11px}.damage-types b{color:#f0f2ed;font-weight:550}details{border-top:1px solid #383d3f;padding-top:12px;color:#c1c6c3;font-size:11px}summary{cursor:pointer}details ul{padding-left:17px;color:#a9afac;line-height:1.6}footer{display:flex;justify-content:space-between;padding:20px 2px 25px;color:#949a97;font-size:9px;letter-spacing:.65px}footer i{font-style:normal;color:#c0c5c2}footer span:last-child{letter-spacing:0;font-size:10px}.error{background:#351b1b;border:1px solid #704141;color:#ffc4bd;border-radius:3px;padding:11px 13px;margin:0 0 15px;font-size:11px}.loading{color:#bdc2c0;font-size:12px;padding:8px 0 18px}
  .catalyst-toggle label{display:flex;align-items:center;gap:5px;color:#818686;font-size:8px;letter-spacing:.6px}.catalyst-toggle label input[type=number]{width:38px;background:#191c1e;border:1px solid #303436;color:#eee;border-radius:3px;padding:4px;font-size:10px}.catalyst-toggle label.catalyst-check{font-size:9px;letter-spacing:0;color:#aeb2b0}.catalyst-toggle .tag{margin-left:auto}
  .calculation-breakdown{margin-top:12px}.calculation-breakdown summary{color:#d5ef52;font-weight:650}.calc-steps{display:grid;gap:10px;margin-top:12px}.calc-step{display:grid;gap:4px;padding-left:9px;border-left:2px solid #34383a}.calc-step b{font-size:10px;color:#d4d8d5}.calc-step code,.calc-result code{font:11px ui-monospace,SFMono-Regular,Consolas,monospace;color:#e5e9e5;overflow-wrap:anywhere}.calc-step small{font-size:10px;color:#a5aba8;line-height:1.45}.calc-result{display:flex;flex-direction:column;gap:5px;padding:9px;background:#1a1e17;border:1px solid #3b4422;border-radius:3px}.calc-result span{font-size:9px;letter-spacing:.8px;color:#c3d84a;font-weight:750}
  .attack-meta{display:flex;flex-wrap:wrap;gap:12px;margin:-8px 0 15px;color:#aab1ad;font-size:10px}.attack-meta span{letter-spacing:.7px}.attack-meta b{color:#d5ef52;font-weight:600;margin-left:4px}
  .mechanic-field{margin:-3px 0 15px}.mechanic-field small{color:#a6abaa;font-size:10px;margin-top:-3px}.proc-readout{font-size:11px;color:#d5ef52;margin-top:5px}
  .loadout-overview{margin-bottom:17px}.loadout-overview .panel-heading{margin-bottom:14px}.equipment-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:7px}.equipment-row{display:grid;grid-template-columns:26px minmax(84px,.33fr) minmax(100px,1fr) auto;gap:8px;align-items:center;padding:8px 10px;background:#191c1e;border:1px solid #34383a;border-radius:3px;min-width:0}.equipment-row.equipment-selected{border-color:#a9bf3e;background:#202419}.equipment-icon{font-size:16px;text-align:center;color:#8da7e4}.equipment-kind{font-size:9px;letter-spacing:.8px;font-weight:800;color:#b5bbb8}.equipment-row select,.equipment-row input{min-width:0;width:100%;padding:8px;background:#25292b;border:1px solid #454a4c;border-radius:3px;color:#eef0ec;font-size:11px}.equipment-rank{font-size:8px;letter-spacing:.6px;color:#aab1ad}.equip-upgrade{padding:7px 8px;background:#121416;border:1px solid #4a5051;border-radius:3px;color:#d2ec52;font-size:9px;font-weight:800;letter-spacing:.5px;cursor:pointer}.loadout-caption{font-size:10px;color:#a4aaa7;margin:11px 1px 0}.build-column{display:grid;gap:17px;min-width:0}.active-weapon{display:flex;justify-content:space-between;align-items:center;margin:-7px 0 16px;padding:8px 10px;background:#191c1e;border-left:2px solid #d5ef52}.active-weapon span{font-size:9px;letter-spacing:.8px;color:#aeb4b1;font-weight:750}.active-weapon b{font-size:12px}.squad-panel .panel-heading{margin-bottom:15px}.subsection-heading{display:flex;justify-content:space-between;gap:8px;margin:17px 0 8px;color:#a8afac;font-size:9px;letter-spacing:.8px}.subsection-heading small{font-size:9px;letter-spacing:0;font-weight:500;color:#989f9c}.shard-slots,.arcane-slots{display:grid;gap:6px}.shard-row,.arcane-row{display:flex;gap:7px;align-items:center;min-width:0}.shard-row>select,.arcane-row>select{flex:1;min-width:0;padding:7px;background:#191c1e;border:1px solid #424749;color:#eff1ed;border-radius:3px;font-size:10px}.shard-tau{display:flex;align-items:center;gap:4px;color:#b8bfbb;font-size:9px;white-space:nowrap}.shard-tau input,.buff-active input{accent-color:#d5ef52}.bond-toggle{margin-top:12px}.extra-buffs{display:grid;gap:6px}.extra-buff-row{display:flex;align-items:center;gap:5px;min-width:0}.extra-buff-row input,.extra-buff-row select{min-width:0;padding:7px 6px;background:#191c1e;border:1px solid #424749;color:#eff1ed;border-radius:3px;font-size:9px}.extra-buff-row input:first-child{flex:1.3}.extra-buff-row select{flex:1}.extra-buff-row input[type=number]{width:60px;flex:0 0 60px}.buff-active{display:flex;align-items:center;gap:3px;color:#adb4b0;font-size:9px;white-space:nowrap}.add-buff{border:1px solid #525b2c;background:#242a18;color:#deef75;border-radius:3px;padding:6px 8px;font-size:9px;cursor:pointer}
  @media(max-width:850px){main{padding:0 20px}.layout{grid-template-columns:1fr}.intro{align-items:start;gap:20px;flex-direction:column}.intro p{max-width:480px}.status{font-size:0}.status .pulse{font-size:initial}}
  @media(max-width:650px){.equipment-grid{grid-template-columns:1fr}.equipment-row{grid-template-columns:24px minmax(80px,.32fr) minmax(90px,1fr) auto}.shard-row,.arcane-row{flex-wrap:wrap}.extra-buff-row{flex-wrap:wrap}.extra-buff-row input:first-child{min-width:40%}}
  @media(max-width:480px){main{padding:0 12px}.topbar{height:70px}.intro h2{font-size:31px}.panel{padding:15px}.target-grid{grid-template-columns:1fr 100px}.catalyst-toggle{gap:5px}footer{gap:10px;flex-direction:column}.equipment-row{grid-template-columns:20px 75px minmax(0,1fr)}.equipment-rank,.equip-upgrade{grid-column:3;justify-self:start}}
</style>
