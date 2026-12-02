<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { weaponArcaneEffects, weaponArcaneFitsWeapon, type WeaponArcaneDefinition, type WeaponArcaneEffect } from '$lib/weapon-arcanes';

  type ModChoice = { name: string; imageUrl: string; rarity: string; polarity: string; baseDrain: number; maxRank: number; kind: string; isUtility: boolean; rankStats: string[][]; compatibility: string };
  type Slot = { mod: string; rank: number; polarity: string };
  type WeaponArcaneConfig = { adapterInstalled: boolean; name: string; rank: number; stacks: number; conditionActive?: boolean };
  type WeaponSlot = 'primary' | 'secondary' | 'melee';
  type SavedLoadout = { name: string; updatedAt: string };
  type LoadoutBuff = { source: string; kind: string; value: number; element: string; active: boolean };
  type RivenStat = { id: string; name: string; kind: string; element?: string; valueUnit: string; supported: boolean; negativeAllowed?: boolean };
  type RivenTrait = { statId: string; value: number; negative: boolean };
  type RivenBuild = { enabled: boolean; rank: number; modPolarity: string; slotPolarity: string; traits: RivenTrait[] };
  type ActiveAbility = { kind: string; active: boolean; subsumed: boolean; stacks: number };
  type WarframeAbility = { abilityName: string; abilityUniqueName: string; description: string };
  type IncarnonConfig = { adapterInstalled: boolean; evolution2: string; evolution3: string; evolution4: string; evolution5: string; freshHavocStacks: number; activeConditions: string[]; conditionStacks: Record<string, number>; statusTypes: string[] };
  type IncarnonEffect = { kind: string; value: number; chance?: number; condition?: string | null; sourceText: string; stackMax?: number };
  type EvolutionOption = { evolution: string; name: string; description: string; effects: IncarnonEffect[] };
  type AdversaryWeaponProfile = { family: 'Kuva' | 'Tenet' | 'Coda'; bonusSource: string; bonusTypes: string[]; minimumBonusPct: number; maximumBonusPct: number; maximumRank: number; valenceFusion: boolean; elementalVice: boolean };
  type AdversaryWeaponConfig = { element: string; bonusPct: number };
  type InitialData = { weapons: string[]; primaryWeapons: string[]; secondaryWeapons: string[]; meleeWeapons: string[]; enemies: string[]; warframes: string[]; warframeAbilities: Record<string, WarframeAbility[]>; companions: string[]; indexedRecords: number };
  type CatalogHit = { id: string; category: string; name: string; summary: string; source: string; payload: Record<string, any>; score: number };
  type AttackMode = { id: string; label: string; baseDamage: number; radius: number; windUp: number; isSlam: boolean; isHeavyAttack: boolean; isIncarnon?: boolean; isContinuousBeam?: boolean; forcedProcs?: string[]; shotType?: string; isArea?: boolean };
  type WeaponProfile = { name: string; isMelee: boolean; weaponCategory?: string; weaponClass?: string; weaponUniqueName?: string; attackModes: AttackMode[]; baseDamageTotal?: number; baseDamageByType?: Record<string, number>; adversary?: AdversaryWeaponProfile | null; incarnon?: { adapterName: string; requiresAdapter: boolean; naturalIncarnon: boolean; evolutions: Record<string, string[]>; evolutionOptions: Record<string, EvolutionOption[]>; notes: string[]; sourceUrls: string[]; hasFormModes?: boolean } | null; slamCapacitor?: { maxCharges: number; damageBonusPerCharge: number; rangeBonusPerCharge: number; forcedStatus: string } | null; range?: number; followThrough?: number; comboDuration?: number };
  type Result = { case: any; simulation: any; critComparison?: { nonCrit: number; critical: number } };
  const polarities = [
    { key: '', label: 'No polarity' }, { key: 'AP_ATTACK', label: 'Madurai (V)' },
    { key: 'AP_DEFENSE', label: 'Vazarin (D)' }, { key: 'AP_TACTIC', label: 'Naramon (-)' },
    { key: 'AP_POWER', label: 'Zenurik (••)' }, { key: 'AP_UNIVERSAL', label: 'Universal' },
  ];
  let data = $state<InitialData | null>(null);
  let mods = $state<ModChoice[]>([]);
  let rivenStats = $state<RivenStat[]>([]);
  let rivenBuilds = $state<Record<string, RivenBuild>>({});
  let weaponProfile = $state<WeaponProfile | null>(null);
  let attackMode = $state('default');
  let weaponModes = $state<Record<string, string>>({});
  let incarnonConfigs = $state<Record<string, IncarnonConfig>>({});
  let adversaryWeaponConfigs = $state<Record<string, AdversaryWeaponConfig>>({});
  let slamCharges = $state(0);
  let heavyComboMultiplier = $state(1);
  let weapon = $state('Braton');
  let selectedWeaponSlot = $state<WeaponSlot>('primary');
  let activeScreen = $state('simulation');
  let railCollapsed = $state(true);
  let loadoutWeapons = $state<Record<WeaponSlot, string>>({ primary: 'Braton', secondary: 'Pyrana', melee: 'Arca Titron' });
  let weaponBuilds = $state<Record<string, Slot[]>>({});
  let weaponExilusBuilds = $state<Record<string, Slot>>({});
  let weaponExilusAdapters = $state<Record<string, boolean>>({});
  let weaponArcaneConfigs = $state<Record<string, WeaponArcaneConfig>>({});
  let weaponArcaneDefinitions = $state<WeaponArcaneDefinition[]>([]);
  const defaultWeaponArcane: WeaponArcaneConfig = { adapterInstalled: false, name: 'none', rank: 5, stacks: 0, conditionActive: false };
  const currentWeaponExilus = $derived(weaponExilusBuilds[weapon] ?? { mod: '', rank: 0, polarity: '' });
  const currentWeaponArcane = $derived(weaponArcaneConfigs[weapon] ?? defaultWeaponArcane);
  let warframe = $state('Nova Prime');
  let companion = $state('');
  let focusSchool = $state('Naramon');
  let parazon = $state('Standard');
  let shards = $state(Array.from({ length: 5 }, () => ({ effect: 'none', tauforged: false, violetHighEnergy: false })));
  let frameArcanes = $state([{ name: 'none', active: false }, { name: 'none', active: false }]);
  let tenaciousBondActive = $state(false);
  let extraBuffs = $state<LoadoutBuff[]>([]);
  let newBuff = $state<LoadoutBuff>({ source: '', kind: 'damagePct', value: 0, element: 'Electricity', active: true });
  let enemy = $state('Lancer');
  let level = $state(50);
  let steelPath = $state(false);
  let targetPrimed = $state(false);
  let hitZone = $state('body');
  let critMode = $state('normal');
  let simulationSeconds = $state(10);
  let headMultiplier = $state(3);
  let slots = $state<Slot[]>(Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' })));
  const defaultRivenBuild: RivenBuild = { enabled: false, rank: 8, modPolarity: '', slotPolarity: '', traits: [] };
  const currentRiven = $derived(rivenBuilds[weapon] ?? defaultRivenBuild);
  let result = $state<Result | null>(null);
  let savedLoadouts = $state<SavedLoadout[]>([]);
  let selectedSavedLoadout = $state('');
  let savedLoadoutName = $state('');
  let savedLoadoutMessage = $state('');
  const simulationReadout = $derived.by(() => {
    if (!result) return null;
    const runs = result.simulation?.runs ?? [];
    const duration = Math.max(1, Math.ceil(Number(result.case?.simulationParams?.maxTime ?? simulationSeconds)));
    const perRun = runs.map((run: any) => {
      const buckets = Array.from({ length: duration }, () => 0);
      for (const event of run.debugLog ?? []) {
        if (Number(event.damage) > 0) {
          const index = Math.min(duration - 1, Math.max(0, Math.floor(Number(event.time))));
          buckets[index] += Number(event.damage);
        }
      }
      return buckets;
    });
    let cumulative = 0;
    const timeline = Array.from({ length: duration }, (_, index) => {
      const damage = perRun.length ? perRun.reduce((sum: number, buckets: number[]) => sum + buckets[index], 0) / perRun.length : 0;
      cumulative += damage;
      return { second: index + 1, damage, cumulative };
    });
    const dps = Number(result.simulation?.meanDps ?? runs[0]?.avgDps ?? 0);
    const kills = runs.filter((run: any) => !String(run.ttk).startsWith('>')).length;
    return { duration, timeline, dps, total: dps * duration, kills, samples: runs.length, ttk: runs[0]?.ttk ?? `> ${duration}s` };
  });
  let loading = $state(false);
  let error = $state('');
  let search = $state('');
  let draggedModName = $state('');
  let catalogQuery = $state('');
  let catalogCategory = $state('');
  let catalogHits = $state<CatalogHit[]>([]);
  let selectedCatalogHit = $state<CatalogHit | null>(null);
  let catalogSearchTimer: ReturnType<typeof setTimeout> | undefined;
  let catalogSearchSequence = 0;
  let weaponRank = $state(30);
  let masteryRank = $state(0);
  let catalyst = $state(true);
  let warframeMods = $state<ModChoice[]>([]);
  let warframeBuilds = $state<Record<string, { slots: Slot[]; exilus: Slot; aura: Slot; abilities: ActiveAbility[] }>>({});
  let warframeSlots = $state<Slot[]>(Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' })));
  let warframeExilus = $state<Slot>({ mod: '', rank: 0, polarity: '' });
  let warframeRank = $state(30);
  let warframeForma = $state(0);
  let auraSlot = $state<Slot>({ mod: '', rank: 0, polarity: '' });
  let aura = $derived(auraSlot.mod === 'Steel Charge' ? 'steelCharge' : auraSlot.mod === 'Ready Steel' ? 'readySteel' : auraSlot.mod === 'Corrosive Projection' ? 'corrosiveProjection' : 'none');
  let activeAbilities = $state<ActiveAbility[]>(Array.from({ length: 4 }, () => ({ kind: 'none', active: false, subsumed: false, stacks: 275 })));
  let activeWarframeAugments = $state<Record<string, boolean>>({});
  let includeFrameMods = $state(true);
  let includeAbilities = $state(true);
  let includeAuras = $state(true);
  let includeShards = $state(true);
  let includeArcanes = $state(true);
  let includeCompanionEffects = $state(true);
  let growingPowerActive = $state(false);
  let abilityStrength = $derived(100 + (includeFrameMods ? warframeSlots.reduce((sum, slot) => sum + frameModStat(slot, 'Ability Strength'), 0) + frameModStat(warframeExilus, 'Ability Strength') : 0) + (includeAuras && auraSlot.mod === 'Growing Power' && growingPowerActive ? auraPercent('Ability Strength') : 0));
  const focusSchools = ['Madurai', 'Vazarin', 'Naramon', 'Zenurik', 'Unairu'];
  const damageStatusTypes = ['Impact', 'Puncture', 'Slash', 'Heat', 'Cold', 'Electricity', 'Toxin', 'Blast', 'Corrosive', 'Gas', 'Magnetic', 'Radiation', 'Viral', 'Void'];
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
  const compatibleWeaponArcanes = $derived(weaponArcaneDefinitions.filter(arcane => arcane.weaponSlot === selectedWeaponSlot && weaponArcaneFitsWeapon(arcane, weaponProfile?.weaponClass, weaponProfile?.weaponUniqueName)));
  const currentWeaponArcaneDefinition = $derived(weaponArcaneDefinitions.find(arcane => arcane.name === currentWeaponArcane.name));
  const buffKinds = [
    { value: 'damagePct', label: 'Weapon damage · additive %' },
    { value: 'factionDamagePct', label: 'Faction damage · %' },
    { value: 'targetDamageVulnerabilityPct', label: 'Target damage vulnerability · %' },
    { value: 'multiplicativeDamagePct', label: 'Weapon damage · multiplicative %' },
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
    try { data = await invoke<InitialData>('initial_data'); rivenStats = await invoke<RivenStat[]>('riven_stat_options'); weaponArcaneDefinitions = (await Promise.all((['primary', 'secondary', 'melee'] as const).map(slot => invoke<WeaponArcaneDefinition[]>('weapon_arcane_options', { slot })))).flat(); activeAbilities = createAbilitySlots(warframe); await loadMods(weapon); warframeMods = await invoke<ModChoice[]>('mods_for_warframe'); savedLoadouts = await invoke<SavedLoadout[]>('saved_loadouts'); }
    catch (e) { error = String(e); }
  });
  const selectedMods = $derived(mods.filter(m => !search || m.name.toLowerCase().includes(search.toLowerCase())).sort((a, b) => a.name.localeCompare(b.name)));
  const availableMods = $derived(selectedMods.filter(mod => !slots.some(slot => slot.mod === mod.name) && currentWeaponExilus.mod !== mod.name));
  const weaponExilusMods = $derived(mods.filter(m => m.isUtility).sort((a, b) => a.name.localeCompare(b.name)));
  const filteredWeaponExilusMods = $derived(weaponExilusMods.filter(m => m.name === currentWeaponExilus.mod || !search || m.name.toLowerCase().includes(search.toLowerCase())));
  const normalFrameMods = $derived(warframeMods.filter(m => m.kind === 'WARFRAME' && compatibleWithWarframe(m)));
  const baseAbilitySlots = $derived(data?.warframeAbilities?.[warframe] ?? []);
  const canPrimeSelectedTarget = $derived(
    warframe.toLowerCase().replace(/ (prime|umbra)$/i, '') === 'nova'
      && activeAbilities.some(effect => effect.kind === 'molecularPrime' && !effect.subsumed),
  );
  const helminthChoices = [
    { kind: 'roar', name: 'Roar', from: 'Rhino' },
    { kind: 'eclipse', name: 'Eclipse', from: 'Mirage' },
    { kind: 'nourish', name: 'Nourish', from: 'Grendel' },
    { kind: 'xata', name: "Xata's Whisper", from: 'Xaku' },
  ];
  const currentPassive = $derived(passiveForWarframe(warframe));
  const auraMods = $derived(warframeMods.filter(m => m.kind === 'AURA'));
  const exilusMods = $derived(warframeMods.filter(m => m.kind === 'WARFRAME' && m.isUtility && compatibleWithWarframe(m)));
  const framePickerMods = $derived([...normalFrameMods, ...exilusMods, ...auraMods].filter((mod, index, catalog) => catalog.findIndex(item => item.name === mod.name) === index && (!search || mod.name.toLowerCase().includes(search.toLowerCase()))).sort((a, b) => a.name.localeCompare(b.name)));
  const availableFrameMods = $derived(framePickerMods.filter(mod => !warframeSlots.some(slot => slot.mod === mod.name) && warframeExilus.mod !== mod.name && auraSlot.mod !== mod.name));
  const weaponAugments = $derived([...warframeSlots, warframeExilus].map(slot => ({ slot, element: augmentElement(slot.mod) })).filter(item => item.element));
  const warframeCapacity = $derived(30 + Number(warframeRank) + auraCapacityBonus(auraSlot, auraMods));
  const warframeDrain = $derived(warframeSlots.reduce((sum, slot) => sum + frameSlotDrain(slot, normalFrameMods), 0) + frameSlotDrain(warframeExilus, exilusMods));
  const capacity = $derived((Number(weaponRank) + Number(masteryRank)) * (catalyst ? 2 : 1));
  const weaponExilusDrain = $derived.by(() => {
    const mod = weaponExilusMods.find(item => item.name === currentWeaponExilus.mod);
    if (!mod) return 0;
    const raw = mod.baseDrain < 0 ? mod.baseDrain : mod.baseDrain + currentWeaponExilus.rank;
    if (!currentWeaponExilus.polarity || !mod.polarity) return Math.max(0, raw);
    return Math.max(0, currentWeaponExilus.polarity === mod.polarity ? Math.ceil(raw / 2) : Math.ceil(raw * 1.25));
  });
  const totalDrain = $derived(slots.slice(0, currentRiven.enabled ? 7 : 8).reduce((sum, slot) => {
    if (!slot.mod) return sum;
    const mod = mods.find(m => m.name === slot.mod);
    if (!mod) return sum;
    const raw = mod.baseDrain < 0 ? mod.baseDrain : mod.baseDrain + slot.rank;
    if (!slot.polarity || !mod.polarity) return sum + raw;
    return sum + (slot.polarity === mod.polarity ? Math.ceil(raw / 2) : Math.ceil(raw * 1.25));
  }, 0) + (currentRiven.enabled ? rivenDrain(currentRiven) : 0) + (weaponExilusAdapters[weapon] ? weaponExilusDrain : 0));
  const equippedModCount = $derived(slots.slice(0, currentRiven.enabled ? 7 : 8).filter(slot => slot.mod).length + (currentRiven.enabled ? 1 : 0));
  const loadoutBonuses = $derived.by(() => {
    const bonuses: { source: string; kind: string; value: number; element?: string; chance?: number }[] = [];
    const melee = weaponProfile?.isMelee ?? false;
    if (includeAuras && auraSlot.mod === 'Steel Charge' && melee) bonuses.push({ source: 'Steel Charge', kind: 'damagePct', value: auraPercent('Melee Damage') });
    if (includeAbilities && includeFrameMods) for (const slot of [...warframeSlots, warframeExilus]) {
      const element = augmentElement(slot.mod);
      if (element && activeWarframeAugments[slot.mod]) bonuses.push({ source: `${slot.mod} (active augment)`, kind: 'elementalPct', element, value: frameModStat(slot, `${element} Damage`) * abilityStrength / 100 });
    }
    if (includeArcanes && frameArcanes.some(arcane => arcane.name === 'arcaneFury' && arcane.active) && melee) bonuses.push({ source: 'Arcane Fury (active)', kind: 'damagePct', value: 180 });
    if (includeArcanes && frameArcanes.some(arcane => arcane.name === 'arcaneAvenger' && arcane.active)) bonuses.push({ source: 'Arcane Avenger (active)', kind: 'critChanceFlat', value: 45 });
    if (includeArcanes && currentWeaponArcane.adapterInstalled && currentWeaponArcaneDefinition) {
      const arcane = currentWeaponArcaneDefinition;
      const maxRank = Math.max(0, arcane.rankStats.length - 1);
      const rank = Math.max(0, Math.min(maxRank, Number(currentWeaponArcane.rank) || 0));
      const effects = weaponArcaneEffects(arcane, rank);
      for (const effect of effects) {
        const stacks = effect.requiresActive
          ? (currentWeaponArcane.conditionActive ? 1 : 0)
          : Math.max(0, Math.min(effect.maxStacks, Number(currentWeaponArcane.stacks) || 0));
        const conditionMatches = (!effect.heavyAttackOnly || selectedAttack?.isHeavyAttack)
          && (!effect.headshotOnly || hitZone === 'head');
        if (conditionMatches && stacks > 0) {
          const value = effect.perStack * stacks;
          if (value > 0) bonuses.push({ source: `${arcane.name} · ${stacks} active ${effect.requiresActive ? 'condition' : 'stacks'}`, kind: effect.kind, value, element: effect.element });
        }
      }
      const passiveEffect = effects[0];
      if (passiveEffect?.reloadSpeedPct && rank === maxRank) bonuses.push({ source: `${arcane.name} (passive)`, kind: 'reloadSpeedPct', value: passiveEffect.reloadSpeedPct });
      if (passiveEffect?.headshotDamagePct && rank === maxRank && hitZone === 'head') bonuses.push({ source: `${arcane.name} (headshot bonus)`, kind: 'headshotDamagePct', value: passiveEffect.headshotDamagePct });
    }
    if (includeCompanionEffects && tenaciousBondActive) bonuses.push({ source: 'Tenacious Bond (active)', kind: 'critDamageFlat', value: 1.2 });
    if (includeAbilities) for (const effect of activeAbilities) {
      if (!effect.active || effect.kind === 'none') continue;
      const base = abilityStrength / 100;
      const sourceType = effect.subsumed ? 'Helminth' : 'native';
      if (effect.kind === 'roar') bonuses.push({ source: `Roar (${sourceType} active)`, kind: 'factionDamagePct', value: (effect.subsumed ? 30 : 50) * base });
      if (effect.kind === 'eclipse') bonuses.push({ source: `Eclipse (${sourceType} active)`, kind: 'multiplicativeDamagePct', value: (effect.subsumed ? 30 : 200) * base });
      if (effect.kind === 'vexArmor') bonuses.push({ source: `Vex Armor (${sourceType} · current Fury stacks)`, kind: 'damagePct', value: Math.min(effect.subsumed ? 137.5 : 275, Math.max(0, Number(effect.stacks))) * base });
      if (effect.kind === 'nourish') bonuses.push({ source: `Nourish (${sourceType} active)`, kind: 'elementalPct', element: 'Viral', value: (effect.subsumed ? 45 : 75) * base });
      if (effect.kind === 'xata') bonuses.push({ source: `Xata's Whisper (${sourceType} active)`, kind: 'extraHitPct', value: 26 * base });
    }
    if (weaponProfile?.incarnon && (!weaponProfile.incarnon.requiresAdapter || currentIncarnonConfig.adapterInstalled)) {
      const base = Number(selectedAttack?.baseDamage ?? 0);
      for (const { option, effect, id } of selectedIncarnonEffects) {
        const conditionIsIntrinsic = effect.condition === 'nonCrit';
        if (effect.condition && !conditionIsIntrinsic && !currentIncarnonConfig.activeConditions.includes(id)) continue;
        const stackCount = effect.stackMax ? Math.max(0, Math.min(effect.stackMax, Number(currentIncarnonConfig.conditionStacks[id] ?? 0))) : 1;
        const value = effect.value * stackCount;
        const source = `${option.name} · Evolution ${effect.evolution}`;
        if (effect.kind === 'baseDamageFlat' && base > 0 && value) bonuses.push({ source, kind: 'damagePct', value: value / base * 100 });
        else if (effect.kind === 'targetStatusDamagePctPerType' && currentIncarnonConfig.statusTypes.length) bonuses.push({ source: `${option.name} (${currentIncarnonConfig.statusTypes.length} target status types)`, kind: 'targetStatusDamagePct', value: value * currentIncarnonConfig.statusTypes.length });
        else if (effect.kind === 'nonCritDamageProc') bonuses.push({ source, kind: effect.kind, value, chance: effect.chance });
        else if (effect.kind === 'baseCritChanceFlat' || effect.kind === 'critChanceFlat' || effect.kind === 'baseCritDamageFlat' || effect.kind === 'critDamageFlat' || effect.kind === 'baseStatusChanceFlat' || effect.kind === 'statusChanceFlat' || effect.kind === 'multishotFlat' || effect.kind === 'multishotPct' || effect.kind === 'fireRatePct' || effect.kind === 'reloadSpeedPct' || effect.kind === 'headshotDamagePct' || effect.kind === 'damagePct') bonuses.push({ source, kind: effect.kind, value });
      }
    }
    if (includeShards && melee) {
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
    if (currentRiven.enabled) for (const trait of currentRiven.traits) {
      const stat = rivenStats.find(item => item.id === trait.statId);
      const value = Number(trait.value) * (trait.negative ? -1 : 1);
      if (!stat?.supported || !Number.isFinite(value) || value === 0) continue;
      bonuses.push({ source: `Riven · ${stat.name}`, kind: stat.kind, value, ...(stat.element ? { element: stat.element } : {}) });
    }
    return bonuses;
  });
  const initialComboPoints = $derived(
    (includeAuras ? auraComboPoints() : 0) + extraBuffs.filter(buff => buff.active && buff.kind === 'initialComboPoints').reduce((sum, buff) => sum + Math.max(0, Number(buff.value) || 0), 0),
  );
  const effectiveComboMultiplier = $derived(
    Math.max(Number(heavyComboMultiplier), Math.min(12, Math.floor(initialComboPoints / 20) + 1)),
  );
  const enemyArmorReductionPct = $derived(includeAuras && auraSlot.mod === 'Corrosive Projection' ? Math.abs(auraPercent('Armor')) : 0);
  const totalStats = $derived(result?.case?.weaponStats?.[0] ?? null);
  const firstHit = $derived(result?.simulation?.runs?.[0]?.firstHitDamage ?? 0);
  const firstHitStatusDamage = $derived(result?.simulation?.runs?.[0]?.firstHitStatusDamage ?? 0);
  const selectedAttack = $derived(weaponProfile?.attackModes.find(mode => mode.id === attackMode) ?? null);
  const defaultIncarnonConfig: IncarnonConfig = { adapterInstalled: false, evolution2: '', evolution3: '', evolution4: '', evolution5: '', freshHavocStacks: 0, activeConditions: [], conditionStacks: {}, statusTypes: [] };
  const currentIncarnonConfig = $derived(incarnonConfigs[weapon] ?? defaultIncarnonConfig);
  const defaultAdversaryWeaponConfig: AdversaryWeaponConfig = { element: '', bonusPct: 25 };
  const currentAdversaryWeaponConfig = $derived(adversaryWeaponConfigs[weapon] ?? defaultAdversaryWeaponConfig);
  const selectedIncarnonEffects = $derived.by(() => {
    if (!weaponProfile?.incarnon) return [] as { option: EvolutionOption; effect: IncarnonEffect & { evolution: string }; id: string }[];
    const selected: { option: EvolutionOption; effect: IncarnonEffect & { evolution: string }; id: string }[] = [];
    for (const [evolution, options] of Object.entries(weaponProfile.incarnon.evolutionOptions ?? {})) {
      let perkName = '';
      if (evolution === '1') {
        if (selectedAttack?.isIncarnon) perkName = options[0]?.name ?? '';
      } else {
        perkName = currentIncarnonConfig[`evolution${evolution}` as 'evolution2' | 'evolution3' | 'evolution4' | 'evolution5'] ?? '';
      }
      const option = options.find(item => item.name === perkName);
      if (!option) continue;
      option.effects.forEach((effect, index) => {
        const id = `e${evolution}:${option.name}:${index}`;
        selected.push({ option, effect: { ...effect, evolution }, id });
      });
    }
    return selected;
  });
  const selectedEvolutionOptions = $derived.by(() => {
    if (!weaponProfile?.incarnon) return [] as EvolutionOption[];
    return Object.entries(weaponProfile.incarnon.evolutionOptions ?? {}).flatMap(([tier, options]) => {
      if (tier === '1') return [];
      const selectedName = currentIncarnonConfig[`evolution${tier}` as 'evolution2' | 'evolution3' | 'evolution4' | 'evolution5'];
      return options.filter(option => option.name === selectedName);
    });
  });
  const conditionalIncarnonEffects = $derived(selectedIncarnonEffects.filter(item => item.effect.condition && item.effect.condition !== 'nonCrit'));
  const hasFatalAffliction = $derived(selectedIncarnonEffects.some(item => item.effect.kind === 'targetStatusDamagePctPerType'));
  const supportedIncarnonEffectKinds = new Set(['baseDamageFlat', 'baseCritChanceFlat', 'critChanceFlat', 'baseCritDamageFlat', 'critDamageFlat', 'baseStatusChanceFlat', 'statusChanceFlat', 'multishotFlat', 'multishotPct', 'fireRatePct', 'reloadSpeedPct', 'headshotDamagePct', 'damagePct', 'targetStatusDamagePctPerType', 'nonCritDamageProc']);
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
    const valenceElement = String(attack.valenceElement ?? '');
    const valenceBonusPct = Number(attack.valenceBonusPct ?? 0);
    const valenceBaseDamage = valenceElement ? attackBase * valenceBonusPct / 100 : 0;
    const unmoddedWithValence = attackBase + valenceBaseDamage;
    const baseDamageFactor = unmoddedWithValence > 0 ? moddedBase / unmoddedWithValence : 1;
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
      const f = faction.trim().toLowerCase();
      const t = kind.trim().toLowerCase();
      const [vulnerable, resistant]: [string[], string[]] = ({
        'grineer': [['impact', 'corrosive'], []],
        'kuva grineer': [['impact', 'corrosive'], ['heat']],
        'corpus': [['puncture', 'magnetic'], []],
        'corpus amalgam': [['electricity', 'magnetic'], ['blast']],
        'infested': [['slash', 'heat'], []],
        'infested deimos': [['blast', 'gas'], ['viral']],
        'orokin': [['puncture', 'viral'], ['radiation']],
        'sentient': [['cold', 'radiation'], ['corrosive']],
        'narmer': [['slash', 'toxin'], ['magnetic']],
        'the murmur': [['electricity', 'radiation'], ['viral']],
        'zariman': [['void'], []],
        'scaldra': [['impact', 'corrosive'], ['gas']],
        'techrot': [['gas', 'magnetic'], ['cold']],
        'anarchs': [['impact', 'electricity'], ['radiation']],
      } as Record<string, [string[], string[]]>)[f] ?? [[], []];
      return vulnerable.includes(t) ? 1.5 : resistant.includes(t) ? 0.5 : 1;
    };
    const vulnerabilityMultiplier = 1 + Number(stats.simulationTargetDamageVulnerability ?? 0);
    const targetStatusDamageMultiplier = 1 + Number(stats.simulationTargetStatusDamageBonus ?? 0);
    const globalFactor = (1 + Number(stats.simulationAdditiveDamageBonus ?? 0)) * (1 + Number(stats.simulationFactionDamageBonus ?? 0)) * (1 + Number(stats.simulationMultiplicativeDamageBonus ?? 0)) * vulnerabilityMultiplier * Number(target.damageResistance ?? 1);
    const directDamageFactor = globalFactor * (1 + Number(stats.simulationTargetStatusDamageBonus ?? 0));
    let overguard = Number(target.overguard ?? 0);
    let shields = Number(target.shields ?? 0);
    let predictedHit = 0;
    const hitTypeRows = shownDamageTypes.map(([kind, amount]) => {
      const afterFaction = amount * typeFactor(kind) * effectiveCritFactor * headMultiplier * directDamageFactor;
      const over = Math.min(afterFaction, overguard);
      overguard -= over;
      let left = afterFaction - over;
      const bypassShields = kind.toLowerCase() === 'toxin';
      const shield = bypassShields ? 0 : Math.min(left, shields);
      shields -= shield;
      left -= shield;
      const healthDamage = left > 0 && armor > 0 ? Math.max(1, left * armorFactor) : left;
      const afterTarget = over + shield + healthDamage;
      predictedHit += afterTarget;
      return { kind, amount, afterFaction, afterTarget, factionMultiplier: typeFactor(kind), bypassShields, armorMinimumApplied: left > 0 && armor > 0 && left * armorFactor < 1 };
    });
    const slamFactor = Number(params.slamCapacitorMultiplier ?? 1);
    const electricProcBase = moddedBase * combo * slamFactor * effectiveCritFactor * headMultiplier * globalFactor * typeFactor('Electricity') * 0.5;
    const procOver = Math.min(electricProcBase, overguard);
    const procLeftAfterOverguard = electricProcBase - procOver;
    const procShield = Math.min(procLeftAfterOverguard, shields);
    const predictedProc = procOver + procShield + (procLeftAfterOverguard - procShield) * armorFactor;
    return {
      attackBase, moddedBase, baseDamageFactor, valenceElement, valenceBonusPct, valenceBaseDamage, charges, chargeBonusPct, chargeFactor, combo,
      critTier, critMult, critFactor: effectiveCritFactor, headshot, headMultiplier,
      armor, armorFactor, armorReductionPct, hitTypeRows, predictedHit, electricProcBase, predictedProc, vulnerabilityMultiplier, targetStatusDamageMultiplier,
      hasElectricProc: String(run.forcedStatus ?? '') === 'Electricity' && Number(run.firstHitStatusDamage ?? 0) > 0,
      damageBonusPct: (baseDamageFactor - 1) * 100,
    };
  });

  function chooseMod(index: number, name: string) {
    if (name && (slots.some((slot, slotIndex) => slotIndex !== index && slot.mod === name) || currentWeaponExilus.mod === name)) return;
    const mod = mods.find(m => m.name === name);
    slots[index] = { mod: name, rank: mod?.maxRank ?? 0, polarity: slots[index].polarity };
    saveCurrentWeaponBuild();
    result = null;
  }
  function modPolarityGlyph(polarity: string) {
    return ({ AP_ATTACK: 'V', AP_DEFENSE: '▽', AP_TACTIC: '—', AP_POWER: '••', AP_PRECEPT: '＝', AP_UNIVERSAL: '◇' } as Record<string, string>)[polarity] ?? '·';
  }
  function modRarityClass(rarity: string) {
    return `rarity-${rarity.toLowerCase().replace(/[^a-z]+/g, '-') || 'common'}`;
  }
  function equipFirstOpenSlot(name: string) {
    if (slots.some(slot => slot.mod === name) || currentWeaponExilus.mod === name) return;
    const index = slots.slice(0, currentRiven.enabled ? 7 : 8).findIndex(slot => !slot.mod);
    if (index >= 0) chooseMod(index, name);
  }
  function hideBrokenModImage(event: Event) {
    (event.currentTarget as HTMLImageElement).hidden = true;
  }
  function startModDrag(event: DragEvent, name: string) {
    draggedModName = name;
    event.dataTransfer?.setData('text/plain', name);
    if (event.dataTransfer) event.dataTransfer.effectAllowed = 'copy';
  }
  function dropMod(event: DragEvent, index: number) {
    event.preventDefault();
    const name = event.dataTransfer?.getData('text/plain') || draggedModName;
    if (name) chooseMod(index, name);
    draggedModName = '';
  }
  function dropWeaponExilusMod(event: DragEvent) {
    event.preventDefault();
    const name = event.dataTransfer?.getData('text/plain') || draggedModName;
    if (weaponExilusAdapters[weapon] && weaponExilusMods.some(mod => mod.name === name)) updateWeaponExilusMod(name);
    draggedModName = '';
  }
  function updateRiven(patch: Partial<RivenBuild>) {
    rivenBuilds = { ...rivenBuilds, [weapon]: { ...currentRiven, ...patch } };
    result = null;
  }
  function addRivenTrait(negative = false) {
    const count = currentRiven.traits.filter(trait => trait.negative === negative).length;
    if (count >= (negative ? 1 : 3)) return;
    const first = rivenStats.find(stat => rivenStatCanRoll(stat, negative) && !currentRiven.traits.some(trait => trait.statId === stat.id))?.id ?? '';
    updateRiven({ traits: [...currentRiven.traits, { statId: first, value: 0, negative }] });
  }
  function rivenStatCanRoll(stat: RivenStat, negative = false) {
    if (!stat.supported || (negative && stat.negativeAllowed === false)) return false;
    if (weaponProfile?.isMelee && stat.id === 'multishot') return false;
    if (['Impact', 'Puncture', 'Slash'].includes(stat.element ?? '')) {
      const base = Number(weaponProfile?.baseDamageByType?.[stat.element!] ?? 0);
      const total = Number(weaponProfile?.baseDamageTotal ?? 0);
      return total > 0 && base / total >= 0.25;
    }
    return true;
  }
  function updateRivenTrait(index: number, patch: Partial<RivenTrait>) {
    updateRiven({ traits: currentRiven.traits.map((trait, i) => i === index ? { ...trait, ...patch } : trait) });
  }
  function rivenDrain(build: RivenBuild) {
    const raw = 10 + Math.max(0, Math.min(8, Number(build.rank) || 0));
    if (!build.slotPolarity || !build.modPolarity) return raw;
    return build.slotPolarity === build.modPolarity ? Math.ceil(raw / 2) : Math.ceil(raw * 1.25);
  }
  function frameModStat(slot: Slot, statName: string) {
    const mod = warframeMods.find(item => item.name === slot.mod);
    const text = mod?.rankStats?.[Math.min(slot.rank, (mod.rankStats?.length ?? 1) - 1)] ?? [];
    const escaped = statName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const match = text.map(line => line.replace(/<[^>]*>/g, '').replaceAll('−', '-').match(new RegExp(`([+-]?[0-9.]+)%\\s*${escaped}`, 'i'))).find(Boolean);
    return match ? Number(match[1]) : 0;
  }
  function augmentElement(name: string) {
    return ({ 'Shock Trooper': 'Electricity', 'Venom Dose': 'Corrosive', 'Smite Infusion': 'Radiation', 'Freeze Force': 'Cold', 'Fireball Frenzy': 'Heat' } as Record<string, string>)[name] ?? '';
  }
  function abilityEffectKind(name: string) {
    const key = name.toLowerCase().replace(/[^a-z]/g, '');
    return ({ roar: 'roar', eclipse: 'eclipse', vexarmor: 'vexArmor', nourish: 'nourish', xataswhisper: 'xata', molecularprime: 'molecularPrime' } as Record<string, string>)[key] ?? 'none';
  }
  function passiveForWarframe(name: string) {
    const baseName = name.toLowerCase().replace(/ (prime|umbra)$/i, '');
    if (baseName === 'nova') return 'Enemies killed while slowed have a 15% chance to drop a Health Orb; enemies killed while sped up have a 15% chance to drop an Energy Orb.';
    return 'Passive description is not included in the local Public Export data.';
  }
  function createAbilitySlots(frameName: string) {
    const abilities = data?.warframeAbilities?.[frameName] ?? [];
    return Array.from({ length: 4 }, (_, i) => ({ kind: abilityEffectKind(abilities[i]?.abilityName ?? ''), active: false, subsumed: false, stacks: 275 }));
  }
  function canInfuseInSlot(kind: string, index: number) {
    if (!['roar', 'eclipse', 'xata'].includes(kind)) return true;
    const frame = warframe.toLowerCase().replace(/ (prime|umbra)$/i, '');
    const restrictedSlot = ({
      chroma: 'Vex Armor',
      'cyte-09': 'Resupply',
      mirage: 'Eclipse',
      octavia: 'Amp',
      oraxia: 'Silken Stride',
      rhino: 'Roar',
      temple: "Ripper's Wail",
      uriel: 'Demonium',
      xaku: "Xata's Whisper",
    } as Record<string, string>)[frame];
    return !restrictedSlot || (baseAbilitySlots[index]?.abilityName ?? '').toLowerCase() === restrictedSlot.toLowerCase();
  }
  function setAbilityReplacement(index: number, selected: string) {
    if (selected !== 'native' && !canInfuseInSlot(selected, index)) return;
    const baseSlots = data?.warframeAbilities?.[warframe] ?? [];
    if (activeAbilities[index]?.kind === 'molecularPrime' && selected !== 'native') targetPrimed = false;
    activeAbilities = activeAbilities.map((effect, i) => {
      const baseKind = abilityEffectKind(baseSlots[i]?.abilityName ?? '');
      if (i === index) {
        if (selected === 'native') return { ...effect, kind: baseKind, active: false, subsumed: false, stacks: 275 };
        return { ...effect, kind: selected, active: false, subsumed: true, stacks: 275 };
      }
      if (selected !== 'native' && effect.subsumed) return { ...effect, kind: baseKind, active: false, subsumed: false, stacks: 275 };
      return effect;
    });
    result = null;
  }
  function compatibleWithWarframe(mod: ModChoice) {
    const compatibility = (mod.compatibility ?? '').toLowerCase();
    const equipped = warframe.toLowerCase().replace(/ (prime|umbra)$/i, '');
    return !compatibility || compatibility === 'warframe' || compatibility === equipped;
  }
  function auraPercent(term: string) {
    const mod = auraMods.find(item => item.name === auraSlot.mod);
    const text = mod?.rankStats?.[Math.min(auraSlot.rank, (mod.rankStats?.length ?? 1) - 1)] ?? [];
    const escaped = term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const match = text.map(line => line.match(new RegExp(`([+-]?[0-9.]+)%[^\\n]*${escaped}`, 'i'))).find(Boolean);
    return match ? Number(match[1]) : 0;
  }
  function auraComboPoints() {
    const mod = auraMods.find(item => item.name === auraSlot.mod);
    const text = mod?.rankStats?.[Math.min(auraSlot.rank, (mod.rankStats?.length ?? 1) - 1)]?.join(' ') ?? '';
    if (auraSlot.mod !== 'Ready Steel') return 0;
    return Number(text.match(/([0-9]+)\s+Initial Combo/i)?.[1] ?? 0);
  }
  function frameSlotDrain(slot: Slot, catalog: ModChoice[]) {
    if (!slot.mod) return 0;
    const mod = catalog.find(item => item.name === slot.mod);
    if (!mod) return 0;
    const raw = mod.baseDrain < 0 ? mod.baseDrain : mod.baseDrain + slot.rank;
    if (!slot.polarity || !mod.polarity) return Math.max(0, raw);
    return Math.max(0, slot.polarity === mod.polarity ? Math.ceil(raw / 2) : Math.ceil(raw * 1.25));
  }
  function auraCapacityBonus(slot: Slot, catalog: ModChoice[]) {
    if (!slot.mod) return 0;
    const mod = catalog.find(item => item.name === slot.mod);
    if (!mod) return 0;
    const value = Math.max(0, Math.abs(mod.baseDrain) + 2 * slot.rank);
    return slot.polarity && mod.polarity && slot.polarity === mod.polarity ? value * 2 : value;
  }
  function setWarframeMod(index: number, name: string) {
    if (name && (warframeSlots.some((slot, slotIndex) => slotIndex !== index && slot.mod === name) || warframeExilus.mod === name || auraSlot.mod === name)) return;
    const mod = normalFrameMods.find(item => item.name === name);
    if (name && !mod) return;
    warframeSlots[index] = { ...warframeSlots[index], mod: name, rank: mod?.maxRank ?? 0 };
    saveCurrentWarframeBuild();
    result = null;
  }
  function setExilusMod(name: string) {
    if (name && (warframeSlots.some(slot => slot.mod === name) || auraSlot.mod === name)) return;
    const mod = exilusMods.find(item => item.name === name);
    if (name && !mod) return;
    warframeExilus = { ...warframeExilus, mod: name, rank: mod?.maxRank ?? 0 };
    saveCurrentWarframeBuild();
    result = null;
  }
  function setAuraMod(name: string) {
    if (name && (warframeSlots.some(slot => slot.mod === name) || warframeExilus.mod === name)) return;
    const mod = auraMods.find(item => item.name === name);
    if (name && !mod) return;
    auraSlot = { ...auraSlot, mod: name, rank: mod?.maxRank ?? 0 };
    saveCurrentWarframeBuild();
    result = null;
  }
  function isFrameModEquipped(name: string) {
    return warframeSlots.some(slot => slot.mod === name) || warframeExilus.mod === name || auraSlot.mod === name;
  }
  function equipFrameMod(name: string) {
    if (isFrameModEquipped(name)) return;
    const mod = framePickerMods.find(item => item.name === name);
    if (!mod) return;
    if (mod.kind === 'AURA') { setAuraMod(name); return; }
    if (mod.isUtility) { setExilusMod(name); return; }
    const index = warframeSlots.findIndex(slot => !slot.mod);
    if (index >= 0) setWarframeMod(index, name);
  }
  function dropFrameMod(event: DragEvent, slot: 'aura' | 'exilus' | number) {
    event.preventDefault();
    const name = event.dataTransfer?.getData('text/plain') || draggedModName;
    if (name === draggedModName || framePickerMods.some(mod => mod.name === name)) {
      if (slot === 'aura') setAuraMod(name);
      else if (slot === 'exilus') setExilusMod(name);
      else setWarframeMod(slot, name);
    }
    draggedModName = '';
  }
  function saveCurrentWarframeBuild() {
    warframeBuilds = { ...warframeBuilds, [warframe]: { slots: warframeSlots.map(slot => ({ ...slot })), exilus: { ...warframeExilus }, aura: { ...auraSlot }, abilities: activeAbilities.map(effect => ({ ...effect })) } };
  }
  function changeWarframe(name: string) {
    saveCurrentWarframeBuild();
    targetPrimed = false;
    warframe = name;
    const saved = warframeBuilds[name];
    warframeSlots = saved?.slots.map(slot => ({ ...slot })) ?? Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' }));
    warframeExilus = saved ? { ...saved.exilus } : { mod: '', rank: 0, polarity: '' };
    auraSlot = saved ? { ...saved.aura } : { mod: '', rank: 0, polarity: '' };
    activeAbilities = saved?.abilities.map(effect => ({ ...effect })) ?? createAbilitySlots(name);
    result = null;
  }
  async function chooseSimulationWeapon(slot: WeaponSlot) {
    saveCurrentWeaponBuild();
    selectedWeaponSlot = slot;
    weapon = loadoutWeapons[slot];
    try { await loadMods(weapon); activeScreen = 'simulation'; }
    catch (e) { error = String(e); mods = []; }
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
  function updateWeaponExilus(patch: Partial<Slot>) {
    const next = { ...currentWeaponExilus, ...patch };
    weaponExilusBuilds = { ...weaponExilusBuilds, [weapon]: next };
    result = null;
  }
  function updateWeaponExilusMod(name: string) {
    const mod = weaponExilusMods.find(item => item.name === name);
    updateWeaponExilus({ mod: name, rank: mod?.maxRank ?? 0 });
  }
  function isWeaponExilusDamageSupported(slot = currentWeaponExilus) {
    const mod = weaponExilusMods.find(item => item.name === slot.mod);
    if (!mod) return false;
    const effects = mod.rankStats[Math.min(slot.rank, mod.rankStats.length - 1)] ?? [];
    return effects.length > 0 && effects.every(effect => {
      const clean = effect.replace(/<[^>]*>/g, '').trim();
      return /(?:damage|critical chance|critical damage|status chance|multishot|fire rate|melee attack speed|heat|cold|electricity|toxin|blast|corrosive|gas|magnetic|radiation|viral)\s*$/i.test(clean);
    });
  }
  function updateWeaponArcane(patch: Partial<WeaponArcaneConfig>) {
    const next = { ...currentWeaponArcane, ...patch };
    const definition = weaponArcaneDefinitions.find(arcane => arcane.name === next.name);
    if (definition) next.stacks = Math.min(weaponArcaneStackLimit(definition, next.rank), Math.max(0, Math.trunc(Number(next.stacks) || 0)));
    weaponArcaneConfigs = { ...weaponArcaneConfigs, [weapon]: next };
    result = null;
  }
  function weaponArcaneStackLimit(arcane: typeof weaponArcaneDefinitions[number], rankValue: number) {
    return weaponArcaneEffects(arcane, rankValue)[0]?.maxStacks ?? 0;
  }
  function isSupportedWeaponArcane(arcane: WeaponArcaneDefinition) {
    return weaponArcaneEffects(arcane, arcane.rankStats.length - 1).length > 0;
  }
  function weaponArcaneModeled(arcane: WeaponArcaneDefinition) {
    return isSupportedWeaponArcane(arcane);
  }
  function weaponArcaneRequiresCondition(arcane: WeaponArcaneDefinition, rankValue: number) {
    return weaponArcaneEffects(arcane, rankValue)[0]?.requiresActive ?? false;
  }
  function weaponArcaneConditionLabel(name: string) {
    if (name === 'Cascadia Overcharge') return 'Player Overshields are active';
    if (name === 'Cascadia Accuracy') return 'Cascadia Accuracy buff is active';
    if (name === 'Melee Careen') return 'Target is Frozen';
    if (name === 'Melee Assimilation') return 'Melee Assimilation buff is active';
    return 'Arcane condition is active';
  }
  function weaponArcaneStackLabel(name: string) {
    if (name === 'Secondary Shiver') return 'TARGET COLD STACKS';
    if (name === 'Melee Retaliation') return 'ACTIVE 200-SHIELD STEPS';
    return 'ACTIVE STACKS';
  }
  async function loadMods(forWeapon: string) {
    const [weaponMods, profile] = await Promise.all([
      invoke<ModChoice[]>('mods_for_weapon', { weapon: forWeapon }),
      invoke<WeaponProfile>('weapon_profile', { weapon: forWeapon }),
    ]);
    mods = weaponMods;
    weaponProfile = profile;
    if (weaponExilusBuilds[forWeapon] && !weaponMods.some(mod => mod.isUtility && mod.name === weaponExilusBuilds[forWeapon].mod)) {
      weaponExilusBuilds = { ...weaponExilusBuilds, [forWeapon]: { mod: '', rank: 0, polarity: '' } };
    }
    if (!profile.adversary && Number(weaponRank) > 30) weaponRank = 30;
    const savedMode = weaponModes[forWeapon] ?? 'default';
    const adapterAvailable = !profile.incarnon?.requiresAdapter || (incarnonConfigs[forWeapon] ?? defaultIncarnonConfig).adapterInstalled;
    const modeAvailable = profile.attackModes.some(mode => mode.id === savedMode && (!mode.isIncarnon || adapterAvailable));
    attackMode = modeAvailable ? savedMode : profile.attackModes.find(mode => !mode.isIncarnon)?.id ?? profile.attackModes[0]?.id ?? 'default';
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
  function setAttackMode(mode: string) {
    attackMode = mode;
    weaponModes = { ...weaponModes, [weapon]: mode };
    result = null;
  }
  function updateIncarnonConfig(patch: Partial<IncarnonConfig>) {
    const next = { ...currentIncarnonConfig, ...patch };
    incarnonConfigs = { ...incarnonConfigs, [weapon]: next };
    if (next.adapterInstalled && !currentIncarnonConfig.adapterInstalled) {
      const incarnonMode = weaponProfile?.attackModes.find(mode => mode.isIncarnon);
      if (incarnonMode) setAttackMode(incarnonMode.id);
    } else if (!next.adapterInstalled && weaponProfile?.incarnon?.requiresAdapter && weaponProfile.attackModes.find(mode => mode.id === attackMode)?.isIncarnon) {
      const standardMode = weaponProfile?.attackModes.find(mode => !mode.isIncarnon);
      setAttackMode(standardMode?.id ?? 'default');
    }
    result = null;
  }
  function updateAdversaryWeaponConfig(patch: Partial<AdversaryWeaponConfig>) {
    adversaryWeaponConfigs = { ...adversaryWeaponConfigs, [weapon]: { ...currentAdversaryWeaponConfig, ...patch } };
    result = null;
  }
  function evolutionSelection(tier: string) {
    return currentIncarnonConfig[`evolution${tier}` as 'evolution2' | 'evolution3' | 'evolution4' | 'evolution5'] ?? '';
  }
  function setEvolutionSelection(tier: string, value: string) {
    const key = `evolution${tier}` as 'evolution2' | 'evolution3' | 'evolution4' | 'evolution5';
    updateIncarnonConfig({ [key]: value, statusTypes: value === 'Fatal Affliction' ? currentIncarnonConfig.statusTypes : [] });
  }
  function setIncarnonCondition(id: string, active: boolean) {
    const activeConditions = active
      ? [...new Set([...currentIncarnonConfig.activeConditions, id])]
      : currentIncarnonConfig.activeConditions.filter(item => item !== id);
    updateIncarnonConfig({ activeConditions });
    recalculateVisibleResult();
  }
  function setIncarnonConditionStacks(id: string, value: number, max: number) {
    updateIncarnonConfig({ conditionStacks: { ...currentIncarnonConfig.conditionStacks, [id]: Math.min(max, Math.max(0, Math.trunc(value) || 0)) } });
    recalculateVisibleResult();
  }
  function setIncarnonTargetStatus(status: string, active: boolean) {
    const hadResult = Boolean(result);
    const statusTypes = active
      ? [...new Set([...currentIncarnonConfig.statusTypes, status])]
      : currentIncarnonConfig.statusTypes.filter(item => item !== status);
    updateIncarnonConfig({ statusTypes });
    if (hadResult) void calculate();
  }
  function updateCatalogSearch(query: string) {
    catalogQuery = query;
    selectedCatalogHit = null;
    if (catalogSearchTimer) clearTimeout(catalogSearchTimer);
    const sequence = ++catalogSearchSequence;
    if (query.trim().length < 2) { catalogHits = []; return; }
    catalogSearchTimer = setTimeout(async () => {
      try {
        const hits = await invoke<CatalogHit[]>('search_game_data', { query, category: catalogCategory || null });
        if (sequence === catalogSearchSequence) catalogHits = hits;
      } catch (e) { error = `Catalog search failed: ${String(e)}`; }
    }, 180);
  }
  function setCatalogCategory(category: string) {
    catalogCategory = category;
    if (catalogQuery.trim().length >= 2) updateCatalogSearch(catalogQuery);
  }
  async function editWeaponSlot(slot: WeaponSlot) {
    error = '';
    saveCurrentWeaponBuild();
    selectedWeaponSlot = slot;
    activeScreen = slot;
    weapon = loadoutWeapons[slot];
    try { await loadMods(weapon); }
    catch (e) { error = String(e); mods = []; }
  }
  async function setLoadoutWeapon(slot: WeaponSlot, value: string) {
    error = '';
    if (selectedWeaponSlot === slot) saveCurrentWeaponBuild();
    loadoutWeapons = { ...loadoutWeapons, [slot]: value };
    if (selectedWeaponSlot === slot) {
      weapon = value;
      try { await loadMods(value); }
      catch (e) { error = String(e); mods = []; }
    }
  }
  function currentLoadoutSnapshot() {
    saveCurrentWeaponBuild();
    saveCurrentWarframeBuild();
    return JSON.parse(JSON.stringify({
      version: 1, weapon, selectedWeaponSlot, loadoutWeapons, weaponBuilds, weaponModes,
      weaponExilusBuilds, weaponExilusAdapters, weaponArcaneConfigs,
      incarnonConfigs, adversaryWeaponConfigs, slamCharges, heavyComboMultiplier,
      warframe, warframeBuilds, warframeSlots, warframeExilus, warframeRank, warframeForma,
      auraSlot, activeAbilities, activeWarframeAugments, companion, focusSchool, parazon,
      shards, frameArcanes, tenaciousBondActive, extraBuffs, enemy, level, steelPath,
      targetPrimed, hitZone, critMode, simulationSeconds, headMultiplier, slots, rivenBuilds,
      weaponRank, masteryRank, catalyst, includeFrameMods, includeAbilities, includeAuras,
      includeShards, includeArcanes, includeCompanionEffects, growingPowerActive,
    }));
  }
  async function refreshSavedLoadouts() {
    savedLoadouts = await invoke<SavedLoadout[]>('saved_loadouts');
  }
  async function saveNamedLoadout() {
    const name = savedLoadoutName.trim();
    if (!name) { savedLoadoutMessage = 'Enter a name first.'; return; }
    try {
      await invoke('save_loadout', { name, loadout: currentLoadoutSnapshot() });
      await refreshSavedLoadouts();
      selectedSavedLoadout = name;
      savedLoadoutName = name;
      savedLoadoutMessage = `Saved “${name}”.`;
    } catch (e) { savedLoadoutMessage = String(e); }
  }
  async function loadNamedLoadout(name: string) {
    if (!name) return;
    try {
      const build = await invoke<Record<string, any>>('load_loadout', { name });
      if (build.version !== 1) throw new Error('This saved loadout version is not supported.');
      weapon = build.weapon; selectedWeaponSlot = build.selectedWeaponSlot; activeScreen = 'simulation';
      loadoutWeapons = build.loadoutWeapons; weaponBuilds = build.weaponBuilds; weaponModes = build.weaponModes;
      weaponExilusBuilds = build.weaponExilusBuilds ?? {}; weaponExilusAdapters = build.weaponExilusAdapters ?? {}; weaponArcaneConfigs = build.weaponArcaneConfigs ?? {};
      incarnonConfigs = build.incarnonConfigs; adversaryWeaponConfigs = build.adversaryWeaponConfigs;
      slamCharges = build.slamCharges; heavyComboMultiplier = build.heavyComboMultiplier;
      warframe = build.warframe; warframeBuilds = build.warframeBuilds; warframeSlots = build.warframeSlots;
      warframeExilus = build.warframeExilus; warframeRank = build.warframeRank; warframeForma = build.warframeForma;
      auraSlot = build.auraSlot; activeAbilities = build.activeAbilities; activeWarframeAugments = build.activeWarframeAugments;
      companion = build.companion; focusSchool = build.focusSchool; parazon = build.parazon;
      shards = build.shards; frameArcanes = build.frameArcanes; tenaciousBondActive = build.tenaciousBondActive;
      extraBuffs = build.extraBuffs; enemy = build.enemy; level = build.level; steelPath = build.steelPath;
      targetPrimed = build.targetPrimed; hitZone = build.hitZone; critMode = build.critMode;
      simulationSeconds = build.simulationSeconds; headMultiplier = build.headMultiplier; slots = build.slots;
      rivenBuilds = build.rivenBuilds; weaponRank = build.weaponRank; masteryRank = build.masteryRank;
      catalyst = build.catalyst; includeFrameMods = build.includeFrameMods; includeAbilities = build.includeAbilities;
      includeAuras = build.includeAuras; includeShards = build.includeShards; includeArcanes = build.includeArcanes;
      includeCompanionEffects = build.includeCompanionEffects; growingPowerActive = build.growingPowerActive;
      await loadMods(weapon);
      selectedSavedLoadout = name; savedLoadoutName = name; result = null;
      savedLoadoutMessage = `Loaded “${name}”.`;
    } catch (e) { savedLoadoutMessage = String(e); }
  }
  async function deleteNamedLoadout(name = selectedSavedLoadout) {
    if (!name || !window.confirm(`Delete “${name}”?`)) return;
    try {
      await invoke('delete_loadout', { name });
      savedLoadoutMessage = `Deleted “${name}”.`;
      savedLoadouts = await invoke<SavedLoadout[]>('saved_loadouts');
      if (selectedSavedLoadout.toLowerCase() === name.toLowerCase()) selectedSavedLoadout = '';
      if (savedLoadoutName.toLowerCase() === name.toLowerCase()) savedLoadoutName = '';
    } catch (e) { savedLoadoutMessage = String(e); }
  }
  function addExtraBuff() {
    if (!newBuff.source.trim() || !Number.isFinite(Number(newBuff.value)) || Number(newBuff.value) === 0) return;
    extraBuffs = [...extraBuffs, { ...newBuff, source: newBuff.source.trim(), value: Number(newBuff.value) }];
    result = null;
  }
  async function calculate() {
    if (!data) return;
    if (weaponProfile?.adversary && !currentAdversaryWeaponConfig.element) {
      error = `Set the ${weaponProfile.adversary.family} weapon's bonus element before calculating.`;
      return;
    }
    loading = true; error = ''; result = null;
    try {
      const request = {
          weapon, enemy, level: Number(level), steelPath, hitZone, critMode: critMode === 'both' ? 'noncrit' : critMode, targetPrimed, headshotMultiplier: Number(headMultiplier), samples: 30, simulationSeconds: Number(simulationSeconds), attackMode,
          incarnonAdapterInstalled: currentIncarnonConfig.adapterInstalled,
          valenceElement: currentAdversaryWeaponConfig.element || null,
          valenceBonusPct: weaponProfile?.adversary ? Number(currentAdversaryWeaponConfig.bonusPct) : 0,
          slamCapacitorCharges: Number(slamCharges), heavyAttackComboMultiplier: Number(effectiveComboMultiplier),
          mods: [...slots.slice(0, currentRiven.enabled ? 7 : 8).filter(s => s.mod).map(s => ({ name: s.mod, rank: s.rank })), ...(weaponExilusAdapters[weapon] && isWeaponExilusDamageSupported() ? [{ name: currentWeaponExilus.mod, rank: currentWeaponExilus.rank }] : [])],
          loadoutBonuses,
          enemyArmorReductionPct: Number(enemyArmorReductionPct),
          loadoutContext: {
      warframe, warframeRank, warframeForma, warframeCapacity, warframeDrain,
      warframeMods: [...warframeSlots, warframeExilus, auraSlot], abilityStrength, activeAbilities, activeWarframeAugments, targetPrimed, incarnonConfig: currentIncarnonConfig,
      weapons: loadoutWeapons, selectedWeaponSlot, companion, focusSchool, parazon, adversaryWeapon: currentAdversaryWeaponConfig,
            aura, shards, frameArcanes, tenaciousBondActive, extraBuffs, riven: currentRiven,
            includeFrameMods, includeAbilities, includeAuras, includeShards, includeArcanes, includeCompanionEffects,
          },
        };
      if (critMode === 'both') {
        const nonCrit = await invoke<Result>('build_result', { request });
        const critical = await invoke<Result>('build_result', { request: { ...request, critMode: 'crit' } });
        result = { ...nonCrit, critComparison: {
          nonCrit: Number(nonCrit.simulation?.runs?.[0]?.firstHitDamage ?? 0),
          critical: Number(critical.simulation?.runs?.[0]?.firstHitDamage ?? 0),
        } };
      } else {
        result = await invoke<Result>('build_result', { request });
      }
    } catch (e) { error = String(e); }
    finally { loading = false; }
  }
  function recalculateVisibleResult() {
    if (result) void calculate();
  }
</script>

<svelte:head><title>Polaria</title><meta name="description" content="Local Warframe weapon build simulator" /></svelte:head>

<main>
  <header class="topbar">
    <div class="brand"><div class="mark">P</div><div><h1>Polaria</h1></div></div>
    <div class="catalog-search">
      <div class="catalog-search-row"><input aria-label="Search all game data" type="search" value={catalogQuery} oninput={(event) => updateCatalogSearch(event.currentTarget.value)} placeholder="Search weapons, mods, frames, abilities…"/><select aria-label="Filter catalog category" value={catalogCategory} onchange={(event) => setCatalogCategory(event.currentTarget.value)}><option value="">All</option>{#each [['weapon','Weapons'],['mod','Mods'],['warframe','Warframes'],['ability','Abilities'],['enemy','Enemies'],['companion','Companions'],['companion_item','Companion items'],['arcane','Arcanes'],['focus_upgrade','Focus'],['incarnon','Incarnons'],['incarnon_perk','Evolution perks']] as [value,label]}<option {value}>{label}</option>{/each}</select></div>
      {#if catalogQuery.trim().length >= 2}<div class="catalog-results" role="listbox" aria-label="Catalog search results">
        {#if catalogHits.length === 0}<p class="catalog-empty">No matching records yet…</p>{/if}
        {#each catalogHits as hit}<button class="catalog-result" class:catalog-result-active={selectedCatalogHit?.id === hit.id} onclick={() => selectedCatalogHit = selectedCatalogHit?.id === hit.id ? null : hit}><span class="catalog-kind">{hit.category.replaceAll('_',' ')}</span><b>{hit.name}</b><small>{hit.summary || 'Open record for indexed source data.'}</small></button>{/each}
        {#if selectedCatalogHit}<div class="catalog-detail"><div><b>{selectedCatalogHit.name}</b><span>{selectedCatalogHit.source} snapshot</span></div><p>{selectedCatalogHit.summary}</p><pre>{JSON.stringify(selectedCatalogHit.payload, null, 2)}</pre></div>{/if}
      </div>{/if}
    </div>
    <div class="status"><span class="pulse"></span> {data?.indexedRecords?.toLocaleString() ?? '…'} indexed records <span class="separator">/</span> local SQLite</div>
  </header>
  {#if error}<div class="error">{error}</div>{/if}
  {#if !data && !error}<div class="loading">Loading the local catalogs…</div>{/if}

  <div class="workbench" class:rail-collapsed={railCollapsed}>
  <aside class="loadout-rail" aria-label="Loadout navigation">
    <div class="rail-heading"><button class="rail-toggle ui-icon-control ui-icon-button" aria-label={railCollapsed ? 'Expand loadout menu' : 'Collapse loadout menu'} aria-expanded={!railCollapsed} title={railCollapsed ? 'Expand menu' : 'Collapse menu'} onclick={() => railCollapsed = !railCollapsed}>{railCollapsed ? '›' : '‹'}</button>{#if !railCollapsed}<div class="eyebrow">LOADOUT</div><span>CONFIG 1</span>{/if}</div>
    <button aria-label="Warframe" title={`Warframe · ${warframe || 'Select frame'}`} class:rail-active={activeScreen === 'warframe'} class="rail-item" onclick={() => activeScreen = 'warframe'}><span class="rail-icon frame-icon">✦</span><span class="rail-copy"><b>WARFRAME</b><small>{warframe || 'Select frame'}</small></span><i>›</i></button>
    <button aria-label="Primary" title={`Primary · ${loadoutWeapons.primary}`} class:rail-active={activeScreen === 'primary'} class="rail-item" onclick={() => editWeaponSlot('primary')}><span class="rail-icon">Ⅰ</span><span class="rail-copy"><b>PRIMARY</b><small>{loadoutWeapons.primary}</small></span><i>›</i></button>
    <button aria-label="Secondary" title={`Secondary · ${loadoutWeapons.secondary}`} class:rail-active={activeScreen === 'secondary'} class="rail-item" onclick={() => editWeaponSlot('secondary')}><span class="rail-icon">Ⅱ</span><span class="rail-copy"><b>SECONDARY</b><small>{loadoutWeapons.secondary}</small></span><i>›</i></button>
    <button aria-label="Melee" title={`Melee · ${loadoutWeapons.melee}`} class:rail-active={activeScreen === 'melee'} class="rail-item" onclick={() => editWeaponSlot('melee')}><span class="rail-icon">Ⅲ</span><span class="rail-copy"><b>MELEE</b><small>{loadoutWeapons.melee}</small></span><i>›</i></button>
    <button aria-label="Companion" title={`Companion · ${companion || 'None equipped'}`} class:rail-active={activeScreen === 'companion'} class="rail-item" onclick={() => activeScreen = 'companion'}><span class="rail-icon">◇</span><span class="rail-copy"><b>COMPANION</b><small>{companion || 'None equipped'}</small></span><i>›</i></button>
    <button aria-label="Focus" title={`Focus · ${focusSchool}`} class:rail-active={activeScreen === 'focus'} class="rail-item" onclick={() => activeScreen = 'focus'}><span class="rail-icon">⌘</span><span class="rail-copy"><b>FOCUS</b><small>{focusSchool}</small></span><i>›</i></button>
    <button aria-label="Parazon" title={`Parazon · ${parazon}`} class:rail-active={activeScreen === 'parazon'} class="rail-item" onclick={() => activeScreen = 'parazon'}><span class="rail-icon">▱</span><span class="rail-copy"><b>PARAZON</b><small>{parazon}</small></span><i>›</i></button>
    <div class="rail-divider"></div>
    <button aria-label="Damage simulation" title="Damage simulation" class:rail-active={activeScreen === 'simulation'} class="rail-simulate" onclick={() => activeScreen = 'simulation'}><span>⌖</span><span class="rail-sim-label">DAMAGE SIMULATION</span><i>↗</i></button>
    <button aria-label="Saved loadouts" title="Saved loadouts" class:rail-active={activeScreen === 'loadouts'} class="rail-item saved-loadouts-nav" onclick={() => activeScreen = 'loadouts'}><span class="rail-icon">▤</span><span class="rail-copy"><b>SAVED LOADOUTS</b><small>{savedLoadouts.length} saved</small></span><i>›</i></button>
  </aside>

  <div class="layout" class:sim-layout={activeScreen === 'simulation'}>
    {#if ['primary', 'secondary', 'melee'].includes(activeScreen)}
    <div class="build-column">
    <section class="panel build-panel">
      <div class="panel-heading"><div><div class="eyebrow">LOADOUT / {selectedWeaponSlot.toUpperCase()}</div><h3>Weapon & mods</h3></div><span class="counter">{equippedModCount} / 8</span></div>
      <div class="weapon-select-row"><span>{selectedWeaponSlot.toUpperCase()}</span><select value={weapon} onchange={(e) => setLoadoutWeapon(selectedWeaponSlot, e.currentTarget.value)}>{#each (selectedWeaponSlot === 'primary' ? data?.primaryWeapons : selectedWeaponSlot === 'secondary' ? data?.secondaryWeapons : data?.meleeWeapons) ?? [] as item}<option value={item}>{item}</option>{/each}</select></div>
      {#if weaponProfile?.incarnon}
        {#if weaponProfile.incarnon.requiresAdapter}
          <label class="steel-toggle"><input type="checkbox" checked={currentIncarnonConfig.adapterInstalled} onchange={(event) => updateIncarnonConfig({ adapterInstalled: event.currentTarget.checked })}/><span class="switch"></span><span><b>{weaponProfile.incarnon.adapterName} installed</b><small>Unlock this weapon’s Incarnon form and evolution selections</small></span><span class="tag">GENESIS</span></label>
        {:else}
          <div class="steel-toggle"><span class="switch" aria-hidden="true"></span><span><b>Native Incarnon weapon</b><small>Incarnon evolution selections are available without a Genesis adapter</small></span><span class="tag">INCARNON</span></div>
        {/if}
        {#if !weaponProfile.incarnon.requiresAdapter || currentIncarnonConfig.adapterInstalled}
          <div class="subsection-heading"><b>INCARNON EVOLUTIONS</b><small>Choose one installed perk in each unlocked tier</small></div>
          {#each ['2', '3', '4', '5'] as tier}
            {#if (weaponProfile.incarnon.evolutions[tier] ?? []).length > 0}
              <label class="field compact"><span>EVOLUTION {['', 'I', 'II', 'III', 'IV', 'V'][Number(tier)]}</span><select value={evolutionSelection(tier)} onchange={(event) => setEvolutionSelection(tier, event.currentTarget.value)}><option value="">No perk selected</option>{#each weaponProfile.incarnon.evolutions[tier] as perk}<option value={perk}>{perk}</option>{/each}</select></label>
            {/if}
          {/each}
          {#if !weaponProfile.incarnon.hasFormModes}<p class="fineprint">The current Wiki weapon module has no transformed attack profile for this melee weapon. Evolution options are listed, but Incarnon-form damage cannot be calculated from this snapshot.</p>{/if}
          {#if selectedEvolutionOptions.length > 0}<details class="calculation-breakdown"><summary>Selected evolution effects</summary>{#each selectedEvolutionOptions as option}<p class="fineprint"><b>{option.name}</b> · {option.description}</p>{#each option.effects as effect}<p class="fineprint">{#if supportedIncarnonEffectKinds.has(effect.kind)}Applied by simulator: {effect.sourceText}{:else}Cataloged only: {effect.sourceText}{/if}</p>{/each}{/each}</details>{/if}
          {#each weaponProfile.incarnon.notes as note}<p class="fineprint">{note}</p>{/each}
        {/if}
      {/if}
      {#if weaponProfile?.adversary}
        {@const innateTypes = Object.keys(weaponProfile.baseDamageByType ?? {}).join(' · ')}
        <section class="adversary-config" aria-label={`${weaponProfile.adversary.family} weapon bonus`}>
          <div class="subsection-heading"><b>{weaponProfile.adversary.family.toUpperCase()} WEAPON BONUS</b><small>Variant-specific damage and rank cap</small></div>
          <div class="adversary-fields">
            <label class="field compact"><span>VALENCE BONUS ELEMENT</span><select value={currentAdversaryWeaponConfig.element} onchange={(event) => updateAdversaryWeaponConfig({ element: event.currentTarget.value })}><option value="">Choose element</option>{#each weaponProfile.adversary.bonusTypes as element}<option value={element}>{element}</option>{/each}</select></label>
            <label class="field compact"><span>BONUS DAMAGE <small>25–60%</small></span><input type="number" min={weaponProfile.adversary.minimumBonusPct} max={weaponProfile.adversary.maximumBonusPct} step="0.1" value={currentAdversaryWeaponConfig.bonusPct} onchange={(event) => updateAdversaryWeaponConfig({ bonusPct: Math.max(weaponProfile!.adversary!.minimumBonusPct, Math.min(weaponProfile!.adversary!.maximumBonusPct, Number(event.currentTarget.value))) })}/></label>
          </div>
          <p class="fineprint">Enter the bonus shown on your weapon. {weaponProfile.adversary.family === 'Coda' ? 'Coda rolls this bonus from the shop rotation.' : 'Kuva and Tenet bonuses come from the progenitor, except shop-offered Tenet weapons.'} The bonus is added to base damage before weapon elemental mods. This weapon can reach rank {weaponProfile.adversary.maximumRank} after five Forma.</p>
          {#if innateTypes}<p class="fineprint">Public Export innate damage: {innateTypes}. These types are already included in the weapon profile.</p>{/if}
        </section>
      {/if}
      {#if weaponProfile && weaponProfile.isMelee}
        <label class="field melee-mode"><span>MELEE ATTACK</span><select value={attackMode} onchange={(event) => setAttackMode(event.currentTarget.value)}>{#each weaponProfile.attackModes.filter(mode => !mode.isIncarnon || !weaponProfile?.incarnon?.requiresAdapter || currentIncarnonConfig.adapterInstalled) as mode}<option value={mode.id}>{mode.label}</option>{/each}</select></label>
        {#if selectedAttack}<div class="attack-meta">{#if selectedAttack.radius > 0}<span>RADIAL RANGE <b>{(selectedAttack.radius + ((weaponProfile.slamCapacitor && selectedAttack.isSlam) ? slamCharges * weaponProfile.slamCapacitor.rangeBonusPerCharge : 0)).toFixed(1)} m</b></span>{/if}{#if selectedAttack.windUp > 0}<span>WIND-UP <b>{selectedAttack.windUp.toFixed(2)} s</b></span>{/if}{#if weaponProfile.range}<span>WEAPON RANGE <b>{weaponProfile.range.toFixed(1)} m</b></span>{/if}{#if selectedAttack.forcedProcs?.length}<span>FORCED EFFECTS <b>{selectedAttack.forcedProcs.join(', ')}</b></span>{/if}</div>{/if}
        {#if weaponProfile.slamCapacitor && selectedAttack?.isSlam}
          <label class="field mechanic-field"><span>SLAM CAPACITOR CHARGES</span><select value={slamCharges} onchange={(e) => { slamCharges = Number(e.currentTarget.value); result = null; }}>{#each Array.from({length: weaponProfile.slamCapacitor.maxCharges + 1}, (_, i) => i) as count}<option value={count}>{count} {count === 1 ? 'charge' : 'charges'} · +{count * weaponProfile.slamCapacitor.damageBonusPerCharge}% damage</option>{/each}</select><small>Consumed by this slam · +{slamCharges * weaponProfile.slamCapacitor.rangeBonusPerCharge} m radial range</small></label>
        {/if}
        {#if selectedAttack?.isHeavyAttack}
          <label class="field mechanic-field"><span>HEAVY ATTACK COMBO MULTIPLIER</span><select value={heavyComboMultiplier} onchange={(e) => { heavyComboMultiplier = Number(e.currentTarget.value); result = null; }}>{#each Array.from({length: 12}, (_, i) => i + 1) as tier}<option value={tier}>{tier}× damage</option>{/each}</select><small>At 0 combo the multiplier is 1×. Ready Steel’s +24 initial combo starts at 2×.</small></label>
        {/if}
      {:else if weaponProfile?.incarnon && (!weaponProfile.incarnon.requiresAdapter || currentIncarnonConfig.adapterInstalled)}
        <label class="field melee-mode"><span>FIRE MODE</span><select value={attackMode} onchange={(event) => setAttackMode(event.currentTarget.value)}>{#each weaponProfile.attackModes.filter(mode => !mode.isIncarnon || !weaponProfile?.incarnon?.requiresAdapter || currentIncarnonConfig.adapterInstalled) as mode}<option value={mode.id}>{mode.label}</option>{/each}</select></label>
      {/if}
      <div class="capacity-row"><div><div class="field-label">MOD CAPACITY</div><small>Weapon rank + mastery rank{catalyst ? ' · catalyst installed' : ''}</small></div><div class="capacity-input"><b>{totalDrain} <i>/ {capacity}</i></b></div></div>
      <div class="catalyst-toggle"><label>WEAPON RANK <input type="number" min="0" max={weaponProfile?.adversary?.maximumRank ?? 30} bind:value={weaponRank}/></label><label>MASTERY RANK <input type="number" min="0" max="30" bind:value={masteryRank}/></label><label class="catalyst-check"><input type="checkbox" bind:checked={catalyst}/> Orokin Catalyst</label><span class="tag">CAPACITY</span></div>
      <div class="weapon-slot-layout">
        <div class="slots weapon-slots-grid">
          {#each slots.slice(0, currentRiven.enabled ? 7 : 8) as slot, i}
            <div class="slot-row" class:slot-filled={Boolean(slot.mod)} role="group" aria-label={`Mod slot ${i + 1}; drop a mod here`} ondragover={(event) => event.preventDefault()} ondrop={(event) => dropMod(event, i)}>
              <div class="slot-index">{String(i + 1).padStart(2, '0')}</div>
              <div class="slot-content">
                {#if slot.mod}
                  {@const equippedMod = mods.find(mod => mod.name === slot.mod)}
                  <article class={`equipped-mod-card ${modRarityClass(equippedMod?.rarity ?? '')}`}>
                    <div class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(equippedMod?.polarity ?? '')}</span><img src={equippedMod?.imageUrl ?? ''} alt="" onerror={hideBrokenModImage}/></div>
                    <div class="equipped-mod-copy"><b>{slot.mod}</b>{#each equippedMod?.rankStats?.[Math.min(slot.rank, (equippedMod?.rankStats?.length ?? 1) - 1)] ?? [] as stat}<span>{stat}</span>{/each}<small>RANK {slot.rank}/{equippedMod?.maxRank ?? 0}</small></div>
                    <button class="mod-remove" aria-label={`Remove ${slot.mod}`} onclick={() => removeMod(i)}>×</button>
                    {#if equippedMod}<div class="mod-hover-preview" aria-hidden="true"><div class="preview-head"><div class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(equippedMod.polarity)}</span><img src={equippedMod.imageUrl} alt="" onerror={hideBrokenModImage}/></div><div><b>{equippedMod.name}</b><small>{equippedMod.rarity} · {equippedMod.compatibility}</small></div></div><div class="preview-ranks">{#each equippedMod.rankStats as rankStats, rank}<div class:rank-current={rank === slot.rank}><small>{rank === 0 ? 'UNRANKED' : `RANK ${rank}`}</small><span>{rankStats.join(' · ') || 'No listed stat'}</span></div>{/each}</div><footer><span>{modPolarityGlyph(equippedMod.polarity)} {equippedMod.polarity.replace('AP_', '')}</span><span>DRAIN {equippedMod.baseDrain + slot.rank}</span></footer></div>{/if}
                  </article>
                {:else}
                  <div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty mod slot</b><small>Drop a mod here</small></div>
                {/if}
                <div class="slot-options">
                  <select aria-label={`Polarity in slot ${i + 1}`} bind:value={slot.polarity} onchange={() => { saveCurrentWeaponBuild(); result = null; }}>
                    {#each polarities as p}<option value={p.key}>{p.label}</option>{/each}
                  </select>
                  {#if slot.mod}
                    <label class="rank-control">RANK <input aria-label={`Rank for ${slot.mod}`} type="number" min="0" max={mods.find(m => m.name === slot.mod)?.maxRank ?? 0} value={slot.rank} onchange={(e) => setRank(i, e.currentTarget.value)} /></label>
                  {/if}
                </div>
              </div>
            </div>
          {/each}
        </div>
        <aside class="weapon-special-slots">
          <section class="weapon-addon">
            <div class="subsection-heading"><b>WEAPON ARCANE</b><small>One slot</small></div>
            <label class="steel-toggle"><input type="checkbox" checked={currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ adapterInstalled: e.currentTarget.checked })}/><span class="switch"></span><span><b>Arcane Adapter installed</b><small>Unlock this weapon’s Arcane slot</small></span><span class="tag">ARCANE</span></label>
            <label class="field compact"><span>ARCANE</span><select value={currentWeaponArcane.name} disabled={!currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ name: e.currentTarget.value, stacks: 0 })}><option value="none">Empty Arcane slot</option>{#each compatibleWeaponArcanes as arcane}<option value={arcane.name}>{arcane.name}{weaponArcaneModeled(arcane) ? '' : ' · not modeled'}</option>{/each}</select></label>
            {#if currentWeaponArcane.name !== 'none'}
              <label class="field compact"><span>RANK</span><input type="number" min="0" max={Math.max(0, (currentWeaponArcaneDefinition?.rankStats.length ?? 1) - 1)} value={currentWeaponArcane.rank} disabled={!currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ rank: Math.min(Math.max(0, (currentWeaponArcaneDefinition?.rankStats.length ?? 1) - 1), Math.max(0, Number(e.currentTarget.value) || 0)) })}/></label>
              {#if currentWeaponArcaneDefinition && weaponArcaneModeled(currentWeaponArcaneDefinition)}
                {#if weaponArcaneRequiresCondition(currentWeaponArcaneDefinition, currentWeaponArcane.rank)}<label class="steel-toggle arcane-condition-toggle"><input type="checkbox" checked={Boolean(currentWeaponArcane.conditionActive)} disabled={!currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ conditionActive: e.currentTarget.checked })}/><span class="switch"></span><span><b>{weaponArcaneConditionLabel(currentWeaponArcane.name)}</b><small>Scenario snapshot; activation and expiration are not simulated.</small></span></label>{:else}<label class="field compact"><span>{weaponArcaneStackLabel(currentWeaponArcane.name)} · 0–{weaponArcaneStackLimit(currentWeaponArcaneDefinition, currentWeaponArcane.rank)}</span><input type="number" min="0" max={weaponArcaneStackLimit(currentWeaponArcaneDefinition, currentWeaponArcane.rank)} value={currentWeaponArcane.stacks} disabled={!currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ stacks: Number(e.currentTarget.value) || 0 })}/></label>{/if}
                {#if currentWeaponArcane.name.endsWith('Animosity')}<p class="fineprint">Configured stacks are spent on the next Heavy Attack in-game; the calculator treats them as active for the selected attack.</p>{:else if weaponArcaneRequiresCondition(currentWeaponArcaneDefinition, currentWeaponArcane.rank)}<p class="fineprint">This condition is applied only to the selected calculation. Its game trigger, duration, and expiration are not simulated.</p>{:else}<p class="fineprint">Configured stacks are held for the whole simulation. Their game triggers, timers, and decay are not simulated yet.</p>{/if}
              {:else if currentWeaponArcaneDefinition}
                <p class="fineprint arcane-model-gap">{currentWeaponArcaneDefinition.rankStats[Math.min(currentWeaponArcane.rank, currentWeaponArcaneDefinition.rankStats.length - 1)]?.join(' ')} This Arcane is saved in the loadout, but its effect is not yet applied to damage results.</p>
              {/if}
            {/if}
          </section>
          <section class="weapon-addon" role="group" aria-label="Weapon Exilus mod slot; drop a compatible mod here" ondragover={(event) => event.preventDefault()} ondrop={dropWeaponExilusMod}>
            <div class="subsection-heading"><b>EXILUS · SLOT 9</b><small>{weaponExilusDrain} capacity</small></div>
            <label class="steel-toggle"><input type="checkbox" checked={Boolean(weaponExilusAdapters[weapon])} onchange={(e) => { weaponExilusAdapters = { ...weaponExilusAdapters, [weapon]: e.currentTarget.checked }; result = null; }}/><span class="switch"></span><span><b>Exilus Weapon Adapter installed</b><small>Unlock the final mod slot</small></span><span class="tag">EXILUS</span></label>
            <select class="weapon-exilus-select" aria-label="Weapon Exilus mod" value={currentWeaponExilus.mod} disabled={!weaponExilusAdapters[weapon]} onchange={(e) => updateWeaponExilusMod(e.currentTarget.value)}><option value="">Empty Exilus slot</option>{#each filteredWeaponExilusMods as mod}<option value={mod.name} disabled={slots.some(slot => slot.mod === mod.name)}>{mod.name} · {mod.polarity.replace('AP_', '')}</option>{/each}</select>
            <div class="slot-options"><select aria-label="Weapon Exilus polarity" value={currentWeaponExilus.polarity} disabled={!weaponExilusAdapters[weapon]} onchange={(e) => updateWeaponExilus({ polarity: e.currentTarget.value })}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select>{#if currentWeaponExilus.mod}<label class="rank-control">RANK <input type="number" min="0" max={weaponExilusMods.find(m => m.name === currentWeaponExilus.mod)?.maxRank ?? 0} value={currentWeaponExilus.rank} onchange={(e) => updateWeaponExilus({ rank: Math.max(0, Math.min(weaponExilusMods.find(m => m.name === currentWeaponExilus.mod)?.maxRank ?? 0, Number(e.currentTarget.value) || 0)) })}/></label>{/if}</div>
            {#if currentWeaponExilus.mod && !isWeaponExilusDamageSupported()}<p class="fineprint">This Exilus mod is saved and its capacity is counted, but its effect is not supported by the damage model yet.</p>{/if}
          </section>
        </aside>
      </div>
      <div class="subsection-heading"><b>RIVEN MOD</b><small>Enter the values shown on your equipped Riven</small></div>
      <label class="steel-toggle"><input type="checkbox" checked={currentRiven.enabled} onchange={(e) => updateRiven({ enabled: e.currentTarget.checked })}/><span class="switch"></span><span><b>Equip a Riven for {weapon}</b><small>Uses the eighth weapon slot. The regular mod list is database-backed.</small></span><span class="tag">RIVEN</span></label>
      {#if currentRiven.enabled}
        <div class="riven-meta">
          <label>RIVEN RANK <input aria-label="Riven rank" type="number" min="0" max="8" value={currentRiven.rank} onchange={(e) => updateRiven({ rank: Math.max(0, Math.min(8, Number(e.currentTarget.value) || 0)) })}/></label>
          <label>RIVEN POLARITY <select value={currentRiven.modPolarity} onchange={(e) => updateRiven({ modPolarity: e.currentTarget.value })}><option value="">Select polarity</option><option value="AP_ATTACK">Madurai (V)</option><option value="AP_DEFENSE">Vazarin (D)</option><option value="AP_TACTIC">Naramon (-)</option></select></label>
          <label>SLOT POLARITY <select value={currentRiven.slotPolarity} onchange={(e) => updateRiven({ slotPolarity: e.currentTarget.value })}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select></label>
          <span class="riven-drain">Capacity drain <b>{rivenDrain(currentRiven)}</b></span>
        </div>
        {#each currentRiven.traits as trait, i}
          {@const stat = rivenStats.find(item => item.id === trait.statId)}
          <div class="riven-trait">
            <label><span>ATTRIBUTE</span><select aria-label={`Riven attribute ${i + 1}`} value={trait.statId} onchange={(e) => updateRivenTrait(i, { statId: e.currentTarget.value })}>{#each rivenStats as option}<option value={option.id} disabled={!rivenStatCanRoll(option, trait.negative) || currentRiven.traits.some((other, j) => j !== i && other.statId === option.id)}>{option.name}{!rivenStatCanRoll(option, trait.negative) ? (option.supported ? ' · not available on this weapon' : ' · not calculated') : ''}</option>{/each}</select></label>
            <label><span>DISPLAYED VALUE</span><input aria-label={`Riven value ${i + 1}`} type="number" step="0.1" value={trait.value} onchange={(e) => updateRivenTrait(i, { value: Number(e.currentTarget.value) || 0 })}/></label>
            <span class="riven-sign">{trait.negative ? 'Negative stat' : 'Positive stat'}</span>
            <button class="clear" aria-label="Remove Riven attribute" onclick={() => updateRiven({ traits: currentRiven.traits.filter((_, index) => index !== i) })}>×</button>
          </div>
          {#if stat && !stat.supported}<p class="fineprint">{stat.name} is recorded, but this attribute does not change the current damage simulation.</p>{/if}
        {/each}
        <div class="riven-actions"><button class="add-buff" onclick={() => addRivenTrait(false)} disabled={currentRiven.traits.filter(t => !t.negative).length >= 3}>Add positive attribute</button><button class="add-buff" onclick={() => addRivenTrait(true)} disabled={currentRiven.traits.some(t => t.negative)}>Add negative attribute</button></div>
        <p class="fineprint">Enter the Riven’s displayed values directly. Weapon-specific disposition was removed in Update 44.1.3; values are not randomly generated. Supported damage effects apply to the simulation; utility attributes remain visible but are not yet modeled.</p>
      {/if}
      <section class="mod-library" aria-label="Available mods">
        <div class="subsection-heading"><b>MOD COLLECTION</b><small>{availableMods.length} available · drag onto a slot or click to equip</small></div>
        <div class="search"><span>⌕</span><input aria-label="Search compatible mods" placeholder="Find a mod…" bind:value={search}/><small>{availableMods.length} available</small></div>
        <div class="mod-library-grid">
          {#each selectedMods as mod (mod.name)}
            {@const alreadyEquipped = slots.some(slot => slot.mod === mod.name) || currentWeaponExilus.mod === mod.name}
            <button class={`mod-library-card ${modRarityClass(mod.rarity)}`} class:mod-equipped={alreadyEquipped} aria-disabled={alreadyEquipped} draggable={!alreadyEquipped} ondragstart={(event) => startModDrag(event, mod.name)} onclick={() => equipFirstOpenSlot(mod.name)} title={alreadyEquipped ? `${mod.name} is already installed` : `Click or drag ${mod.name} into an open slot`}>
              <span class="library-mod-image"><span class="polarity-glyph">{modPolarityGlyph(mod.polarity)}</span>{#if mod.imageUrl}<img src={mod.imageUrl} alt="" loading="lazy" onerror={hideBrokenModImage}/>{:else}<span class="missing-mod-art">◇</span>{/if}</span>
              <b class="library-mod-name">{mod.name}</b>
              <span class="library-mod-stat">{mod.rankStats[mod.maxRank]?.join(' · ') || 'No listed stat'}</span>
              <span class="library-mod-meta"><i>{modPolarityGlyph(mod.polarity)} {mod.polarity.replace('AP_', '')}</i><i>MAX {mod.maxRank}</i></span>
              {#if alreadyEquipped}<span class="equipped-chip">EQUIPPED</span>{/if}
              <span class="mod-hover-preview library-preview" aria-hidden="true"><span class="preview-head"><span class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(mod.polarity)}</span>{#if mod.imageUrl}<img src={mod.imageUrl} alt="" loading="lazy" onerror={hideBrokenModImage}/>{/if}</span><span><b>{mod.name}</b><small>{mod.rarity} · {mod.compatibility}</small></span></span><span class="preview-ranks">{#each mod.rankStats as rankStats, rank}<span><small>{rank === 0 ? 'UNRANKED' : `RANK ${rank}`}</small><span>{rankStats.join(' · ') || 'No listed stat'}</span></span>{/each}</span><span class="library-preview-foot"><span>{modPolarityGlyph(mod.polarity)} {mod.polarity.replace('AP_', '')}</span><span>DRAIN {mod.baseDrain + mod.maxRank}</span></span></span>
            </button>
          {/each}
        </div>
      </section>
      <p class="fineprint">Only mods accepted by this weapon’s compatibility rules are listed. Capacity uses Public Export base drain and rank; polarity cost is a preview and special mod rules are not applied.</p>
    </section>
    </div>
    {:else if activeScreen === 'warframe'}
    <div class="build-column">
    <section class="panel squad-panel">
      <div class="panel-heading"><div><div class="eyebrow">LOADOUT / WARFRAME</div><h3>Warframe configuration</h3></div><span class="counter">{loadoutBonuses.length} ACTIVE EFFECTS</span></div>
      <label class="field"><span>WARFRAME</span><select value={warframe} onchange={(e) => changeWarframe(e.currentTarget.value)}><option value="">Choose a Warframe</option>{#each data?.warframes ?? [] as frame}<option value={frame}>{frame}</option>{/each}</select></label>
      <div class="frame-rank-row"><label>FRAME RANK <input type="number" min="0" max="30" bind:value={warframeRank} onchange={() => result = null}/></label><label>FORMA COUNT <input type="number" min="0" max="100" bind:value={warframeForma} onchange={() => result = null}/></label><b>ABILITY STRENGTH <strong>{abilityStrength}%</strong></b></div>
      <div class="frame-capacity"><span>MOD CAPACITY</span><b>{warframeDrain} / {warframeCapacity}</b><small>Aura mod polarity changes available capacity. Slot polarity cost is shown as a preview.</small></div>
      <div class="subsection-heading"><b>AURA</b><small>One aura slot</small></div>
      <div class="frame-special-mod" role="group" aria-label="Aura mod slot; drop an Aura mod here" ondragover={(event) => event.preventDefault()} ondrop={(event) => dropFrameMod(event, 'aura')}>
        <span class="slot-index">A</span>
        {#if auraSlot.mod}
          {@const auraMod = auraMods.find(mod => mod.name === auraSlot.mod)}
          <article class={`equipped-mod-card ${modRarityClass(auraMod?.rarity ?? '')}`}><div class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(auraMod?.polarity ?? '')}</span>{#if auraMod?.imageUrl}<img src={auraMod.imageUrl} alt="" onerror={hideBrokenModImage}/>{/if}</div><div class="equipped-mod-copy"><b>{auraSlot.mod}</b>{#each auraMod?.rankStats?.[Math.min(auraSlot.rank, (auraMod?.rankStats?.length ?? 1) - 1)] ?? [] as stat}<span>{stat}</span>{/each}<small>RANK {auraSlot.rank}/{auraMod?.maxRank ?? 0}</small></div><button class="mod-remove" aria-label="Remove Aura mod" onclick={() => setAuraMod('')}>×</button>{#if auraMod}<div class="mod-hover-preview" aria-hidden="true"><div class="preview-head"><div class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(auraMod.polarity)}</span><img src={auraMod.imageUrl} alt="" onerror={hideBrokenModImage}/></div><div><b>{auraMod.name}</b><small>{auraMod.rarity} · Aura</small></div></div><div class="preview-ranks">{#each auraMod.rankStats as rankStats, rank}<div class:rank-current={rank === auraSlot.rank}><small>RANK {rank}</small><span>{rankStats.join(' · ') || 'No listed stat'}</span></div>{/each}</div></div>{/if}</article>
        {:else}<div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty aura slot</b><small>Drop an Aura mod</small></div>{/if}
        <div class="slot-options"><select aria-label="Aura polarity" bind:value={auraSlot.polarity} onchange={() => { saveCurrentWarframeBuild(); result = null; }}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select>{#if auraSlot.mod}<label class="rank-control">RANK <input aria-label="Aura mod rank" type="number" min="0" max={auraMods.find(m => m.name === auraSlot.mod)?.maxRank ?? 0} value={auraSlot.rank} onchange={(e) => { auraSlot = { ...auraSlot, rank: Math.max(0, Math.min(auraMods.find(m => m.name === auraSlot.mod)?.maxRank ?? 0, Number(e.currentTarget.value) || 0)) }; saveCurrentWarframeBuild(); result = null; }}/></label>{/if}</div>
      </div>
      {#if auraSlot.mod === 'Growing Power'}<label class="steel-toggle"><input type="checkbox" bind:checked={growingPowerActive} onchange={() => result = null}/><span class="switch"></span><span><b>Growing Power active</b><small>Enable after a weapon status effect.</small></span><span class="tag">CONDITIONAL</span></label>{/if}
      <div class="subsection-heading"><b>WARFRAME MODS</b><small>Eight standard slots</small></div>
      <div class="slots weapon-slots-grid frame-slots-grid">
        {#each warframeSlots as slot, i}
          <div class="slot-row" role="group" aria-label={`Warframe mod slot ${i + 1}; drop a mod here`} ondragover={(event) => event.preventDefault()} ondrop={(event) => dropFrameMod(event, i)}>
            <div class="slot-index">{String(i + 1).padStart(2, '0')}</div><div class="slot-content">
              {#if slot.mod}
                {@const frameMod = normalFrameMods.find(mod => mod.name === slot.mod)}
                <article class={`equipped-mod-card ${modRarityClass(frameMod?.rarity ?? '')}`}><div class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(frameMod?.polarity ?? '')}</span>{#if frameMod?.imageUrl}<img src={frameMod.imageUrl} alt="" onerror={hideBrokenModImage}/>{/if}</div><div class="equipped-mod-copy"><b>{slot.mod}</b>{#each frameMod?.rankStats?.[Math.min(slot.rank, (frameMod?.rankStats?.length ?? 1) - 1)] ?? [] as stat}<span>{stat}</span>{/each}<small>RANK {slot.rank}/{frameMod?.maxRank ?? 0}</small></div><button class="mod-remove" aria-label={`Remove ${slot.mod}`} onclick={() => setWarframeMod(i, '')}>×</button>{#if frameMod}<div class="mod-hover-preview" aria-hidden="true"><div class="preview-head"><div class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(frameMod.polarity)}</span><img src={frameMod.imageUrl} alt="" onerror={hideBrokenModImage}/></div><div><b>{frameMod.name}</b><small>{frameMod.rarity} · Warframe</small></div></div><div class="preview-ranks">{#each frameMod.rankStats as rankStats, rank}<div class:rank-current={rank === slot.rank}><small>{rank === 0 ? 'UNRANKED' : `RANK ${rank}`}</small><span>{rankStats.join(' · ') || 'No listed stat'}</span></div>{/each}</div><footer><span>{modPolarityGlyph(frameMod.polarity)} {frameMod.polarity.replace('AP_', '')}</span><span>DRAIN {frameMod.baseDrain + slot.rank}</span></footer></div>{/if}</article>
              {:else}<div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty Warframe slot</b><small>Drop a mod here</small></div>{/if}
              <div class="slot-options"><select aria-label={`Warframe polarity ${i + 1}`} bind:value={slot.polarity} onchange={() => { saveCurrentWarframeBuild(); result = null; }}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select>{#if slot.mod}<label class="rank-control">RANK <input aria-label={`Rank for ${slot.mod}`} type="number" min="0" max={normalFrameMods.find(m => m.name === slot.mod)?.maxRank ?? 0} value={slot.rank} onchange={(e) => { slot.rank = Math.max(0, Math.min(normalFrameMods.find(m => m.name === slot.mod)?.maxRank ?? 0, Number(e.currentTarget.value) || 0)); saveCurrentWarframeBuild(); result = null; }}/></label>{/if}</div>
            </div>
          </div>
        {/each}
      </div>
      <div class="subsection-heading"><b>EXILUS</b><small>Utility-compatible mods</small></div>
      <div class="frame-special-mod" role="group" aria-label="Warframe Exilus mod slot; drop an Exilus mod here" ondragover={(event) => event.preventDefault()} ondrop={(event) => dropFrameMod(event, 'exilus')}>
        <span class="slot-index">E</span>
        {#if warframeExilus.mod}
          {@const frameExilusMod = exilusMods.find(mod => mod.name === warframeExilus.mod)}
          <article class={`equipped-mod-card ${modRarityClass(frameExilusMod?.rarity ?? '')}`}><div class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(frameExilusMod?.polarity ?? '')}</span>{#if frameExilusMod?.imageUrl}<img src={frameExilusMod.imageUrl} alt="" onerror={hideBrokenModImage}/>{/if}</div><div class="equipped-mod-copy"><b>{warframeExilus.mod}</b>{#each frameExilusMod?.rankStats?.[Math.min(warframeExilus.rank, (frameExilusMod?.rankStats?.length ?? 1) - 1)] ?? [] as stat}<span>{stat}</span>{/each}<small>RANK {warframeExilus.rank}/{frameExilusMod?.maxRank ?? 0}</small></div><button class="mod-remove" aria-label="Remove Warframe Exilus mod" onclick={() => setExilusMod('')}>×</button>{#if frameExilusMod}<div class="mod-hover-preview" aria-hidden="true"><div class="preview-head"><div class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(frameExilusMod.polarity)}</span><img src={frameExilusMod.imageUrl} alt="" onerror={hideBrokenModImage}/></div><div><b>{frameExilusMod.name}</b><small>{frameExilusMod.rarity} · Exilus</small></div></div><div class="preview-ranks">{#each frameExilusMod.rankStats as rankStats, rank}<div class:rank-current={rank === warframeExilus.rank}><small>{rank === 0 ? 'UNRANKED' : `RANK ${rank}`}</small><span>{rankStats.join(' · ') || 'No listed stat'}</span></div>{/each}</div></div>{/if}</article>
        {:else}<div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty Exilus slot</b><small>Drop an Exilus mod</small></div>{/if}
        <div class="slot-options"><select aria-label="Exilus polarity" bind:value={warframeExilus.polarity} onchange={() => { saveCurrentWarframeBuild(); result = null; }}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select>{#if warframeExilus.mod}<label class="rank-control">RANK <input aria-label="Warframe Exilus rank" type="number" min="0" max={exilusMods.find(m => m.name === warframeExilus.mod)?.maxRank ?? 0} value={warframeExilus.rank} onchange={(e) => { warframeExilus.rank = Math.max(0, Math.min(exilusMods.find(m => m.name === warframeExilus.mod)?.maxRank ?? 0, Number(e.currentTarget.value) || 0)); saveCurrentWarframeBuild(); result = null; }}/></label>{/if}</div>
      </div>
      <section class="mod-library" aria-label="Available Warframe mods">
        <div class="subsection-heading"><b>MOD COLLECTION</b><small>{availableFrameMods.length} available · click or drag to equip</small></div>
        <div class="search"><span>⌕</span><input aria-label="Search compatible Warframe mods" placeholder="Find a mod…" bind:value={search}/><small>{availableFrameMods.length}</small></div>
        <div class="mod-library-grid">
          {#each framePickerMods as mod (mod.name)}
            {@const alreadyEquipped = isFrameModEquipped(mod.name)}
            <button class={`mod-library-card ${modRarityClass(mod.rarity)}`} class:mod-equipped={alreadyEquipped} aria-disabled={alreadyEquipped} draggable={!alreadyEquipped} ondragstart={(event) => startModDrag(event, mod.name)} onclick={() => equipFrameMod(mod.name)} title={alreadyEquipped ? `${mod.name} is already installed` : `Click or drag ${mod.name} into its compatible slot`}>
              <span class="library-mod-image"><span class="polarity-glyph">{modPolarityGlyph(mod.polarity)}</span>{#if mod.imageUrl}<img src={mod.imageUrl} alt="" loading="lazy" onerror={hideBrokenModImage}/>{:else}<span class="missing-mod-art">◇</span>{/if}</span>
              <b class="library-mod-name">{mod.name}</b><span class="library-mod-stat">{mod.rankStats[mod.maxRank]?.join(' · ') || 'No listed stat'}</span><span class="library-mod-meta"><i>{modPolarityGlyph(mod.polarity)} {mod.polarity.replace('AP_', '')}</i><i>MAX {mod.maxRank}</i></span>{#if alreadyEquipped}<span class="equipped-chip">EQUIPPED</span>{/if}
              <span class="mod-hover-preview library-preview" aria-hidden="true"><span class="preview-head"><span class="mod-artwork"><span class="polarity-glyph">{modPolarityGlyph(mod.polarity)}</span>{#if mod.imageUrl}<img src={mod.imageUrl} alt="" loading="lazy" onerror={hideBrokenModImage}/>{/if}</span><span><b>{mod.name}</b><small>{mod.rarity} · {mod.compatibility}</small></span></span><span class="preview-ranks">{#each mod.rankStats as rankStats, rank}<span><small>{rank === 0 ? 'UNRANKED' : `RANK ${rank}`}</small><span>{rankStats.join(' · ') || 'No listed stat'}</span></span>{/each}</span><span class="library-preview-foot"><span>{modPolarityGlyph(mod.polarity)} {mod.polarity.replace('AP_', '')}</span><span>DRAIN {mod.baseDrain + mod.maxRank}</span></span></span>
            </button>
          {/each}
        </div>
      </section>
      <div class="subsection-heading"><b>ABILITIES</b><small>Warframe's four base abilities · replace one with a modeled subsume</small></div>
      <div class="passive-card"><span>WARFRAME PASSIVE</span><p>{currentPassive}</p>{#if warframe.toLowerCase().replace(/ (prime|umbra)$/i, '') === 'nova'}<small>The orb-drop passive changes mission resources; it does not change this direct-hit damage result.</small>{/if}</div>
      <div class="ability-config">
        {#each weaponAugments as augment}
          <label class="steel-toggle"><input type="checkbox" checked={Boolean(activeWarframeAugments[augment.slot.mod])} onchange={(e) => { activeWarframeAugments = { ...activeWarframeAugments, [augment.slot.mod]: e.currentTarget.checked }; result = null; }}/><span class="switch"></span><span><b>{augment.slot.mod}</b><small>Active {augment.element} weapon infusion · {frameModStat(augment.slot, `${augment.element} Damage`)}% × Ability Strength</small></span><span class="tag">AUGMENT</span></label>
        {/each}
        {#each Array.from({ length: 4 }, (_, i) => i) as i}
          {@const effect = activeAbilities[i]}
          {@const nativeAbility = baseAbilitySlots[i]}
          <div class="ability-row"><span class="slot-index">{i + 1}</span><div class="ability-name" title={nativeAbility?.description ?? ''}><b>{nativeAbility?.abilityName ?? `Ability ${i + 1}`}</b><small>{effect.subsumed ? 'Replaced by Helminth' : 'Native ability'}</small></div><select aria-label={`Ability replacement slot ${i + 1}`} value={effect.subsumed ? effect.kind : 'native'} onchange={(e) => setAbilityReplacement(i, e.currentTarget.value)}><option value="native">Keep {nativeAbility?.abilityName ?? 'base ability'}</option>{#each helminthChoices as choice}<option value={choice.kind} disabled={!canInfuseInSlot(choice.kind, i) || abilityEffectKind(nativeAbility?.abilityName ?? '') === choice.kind}>{choice.name} · from {choice.from}</option>{/each}</select>{#if effect.kind === 'molecularPrime'}<span class="ability-unsupported">Primed target is a simulation condition</span>{:else if effect.kind !== 'none'}<label class="shard-tau"><input type="checkbox" bind:checked={effect.active} onchange={() => { saveCurrentWarframeBuild(); result = null; }}/>Buff active</label>{#if effect.kind === 'vexArmor'}<label class="ability-stack">Fury % <input type="number" min="0" max={effect.subsumed ? 137.5 : 275} step="0.1" bind:value={effect.stacks} onchange={() => { saveCurrentWarframeBuild(); result = null; }}/></label>{/if}{:else}<span class="ability-unsupported">No weapon damage effect modeled</span>{/if}</div>
        {/each}
        <div class="ability-result">Modded Ability Strength <b>{abilityStrength}%</b><span>{loadoutBonuses.filter(b => b.source.includes('active') || b.source.includes('current Fury')).map(b => `${b.source}: ${b.value.toFixed(1)}%`).join(' · ') || 'No active ability buffs selected'}</span></div>
      </div>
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
          <div class="extra-buff-row"><input aria-label="Buff source" placeholder="Source (e.g. ability)" bind:value={buff.source} onchange={() => result = null}/><select aria-label="Buff effect" bind:value={buff.kind} onchange={() => result = null}>{#each buffKinds as kind}<option value={kind.value}>{kind.label}</option>{/each}</select><input aria-label="Buff amount" type="number" step="0.1" bind:value={buff.value} onchange={() => result = null}/>{#if buff.kind === 'elementalPct'}<select aria-label="Element" bind:value={buff.element} onchange={() => result = null}>{#each ['Heat','Cold','Electricity','Toxin','Blast','Corrosive','Gas','Magnetic','Radiation','Viral','Void'] as element}<option value={element}>{element}</option>{/each}</select>{/if}<label class="buff-active"><input type="checkbox" bind:checked={buff.active} onchange={() => result = null}/> Active</label><button class="clear" aria-label="Remove buff" onclick={() => { extraBuffs = extraBuffs.filter((_, index) => index !== i); result = null; }}>×</button></div>
        {/each}
        <div class="extra-buff-row add-buff-row"><input aria-label="New buff source" placeholder="Buff source" bind:value={newBuff.source}/><select aria-label="New buff effect" bind:value={newBuff.kind}>{#each buffKinds as kind}<option value={kind.value}>{kind.label}</option>{/each}</select><input aria-label="New buff amount" type="number" step="0.1" bind:value={newBuff.value}/>{#if newBuff.kind === 'elementalPct'}<select aria-label="New buff element" bind:value={newBuff.element}>{#each ['Heat','Cold','Electricity','Toxin','Blast','Corrosive','Gas','Magnetic','Radiation','Viral','Void'] as element}<option value={element}>{element}</option>{/each}</select>{/if}<button class="add-buff" onclick={addExtraBuff}>Add</button></div>
      </div>
      <p class="fineprint">Supported direct effects update the hit calculation. Other shard and arcane choices can be recorded in the loadout but are not counted unless entered as an active buff above.</p>
    </section>
    </div>
    {:else if activeScreen === 'companion'}
    <div class="build-column"><section class="panel"><div class="panel-heading"><div><div class="eyebrow">LOADOUT / COMPANION</div><h3>Companion configuration</h3></div></div><label class="field"><span>COMPANION</span><select bind:value={companion} onchange={() => result = null}><option value="">None equipped</option>{#each data?.companions ?? [] as item}<option>{item}</option>{/each}</select></label><div class="subsection-heading"><b>COMPANION EFFECTS</b><small>Conditional effects must be active in the scenario</small></div><label class="steel-toggle"><input type="checkbox" bind:checked={tenaciousBondActive} onchange={() => result = null}/><span class="switch"></span><span><b>Tenacious Bond active</b><small>Companion critical chance must exceed 50%.</small></span><span class="tag">+1.2× CRIT</span></label><p class="fineprint">Companion weapons and precepts are currently recorded as loadout context; their attack damage and other conditional effects are not simulated yet.</p></section></div>
    {:else if activeScreen === 'focus'}
    <div class="build-column"><section class="panel"><div class="panel-heading"><div><div class="eyebrow">LOADOUT / FOCUS</div><h3>Focus school</h3></div></div><label class="field"><span>ACTIVE SCHOOL</span><select bind:value={focusSchool} onchange={() => result = null}>{#each focusSchools as school}<option>{school}</option>{/each}</select></label><p class="fineprint">School selection is stored with the scenario. Focus passives and active effects will be modeled as explicit toggles once their weapon interactions are defined.</p></section></div>
    {:else if activeScreen === 'parazon'}
    <div class="build-column"><section class="panel"><div class="panel-heading"><div><div class="eyebrow">LOADOUT / PARAZON</div><h3>Parazon configuration</h3></div></div><label class="field"><span>CONFIGURATION NAME</span><input bind:value={parazon} onchange={() => result = null}/></label><p class="fineprint">Parazon mods and mercy-triggered effects are tracked as configuration only; they do not change this direct-hit simulation.</p></section></div>
    {:else if activeScreen === 'loadouts'}
    <div class="loadouts-page">
      <section class="panel loadouts-intro">
        <div class="panel-heading"><div><div class="eyebrow">CONFIGURATIONS / LOADOUTS</div><h3>Saved loadouts</h3></div><span class="counter">{savedLoadouts.length} saved</span></div>
        <p>Save a complete build by name and return to it later. Saves stay in this app on this device.</p>
        <div class="loadout-create-row">
          <label class="field"><span>NAME THIS LOADOUT</span><input aria-label="Saved loadout name" bind:value={savedLoadoutName} placeholder="e.g. Steel Path Viral Braton" onkeydown={(event) => { if (event.key === 'Enter') saveNamedLoadout(); }}/></label>
          <button class="loadout-save" onclick={saveNamedLoadout}>Save current build <span>↗</span></button>
        </div>
        {#if savedLoadoutMessage}<div class="loadout-message" role="status">{savedLoadoutMessage}</div>{/if}
      </section>
      <section class="panel saved-list-panel">
        <div class="panel-heading"><div><div class="eyebrow">YOUR BUILDS</div><h3>Load or manage</h3></div></div>
        {#if savedLoadouts.length}
          <div class="saved-loadout-grid">
            {#each savedLoadouts as saved}
              <article class="saved-loadout-card" class:saved-loadout-active={selectedSavedLoadout.toLowerCase() === saved.name.toLowerCase()}>
                <div class="saved-loadout-card-title"><span class="saved-loadout-mark">◈</span><div><h4>{saved.name}</h4><small>Updated {new Date(Number(saved.updatedAt) * 1000).toLocaleString()}</small></div></div>
                <div class="saved-loadout-actions"><button class="loadout-open" onclick={() => loadNamedLoadout(saved.name)}>Load build</button><button class="loadout-remove" aria-label={`Delete ${saved.name}`} onclick={() => deleteNamedLoadout(saved.name)}>Delete</button></div>
              </article>
            {/each}
          </div>
        {:else}
          <div class="loadouts-empty"><span>▤</span><b>No named loadouts yet</b><p>Save the current Warframe, weapons, mods, and simulation setup to make it available here.</p></div>
        {/if}
      </section>
    </div>
    {/if}

    {#if activeScreen === 'simulation'}
    <section class="right-column">
      <section class="panel target-panel">
        <div class="panel-heading"><div><div class="eyebrow">02 / TARGET</div><h3>Enemy setup</h3></div><span class="target-icon ui-icon-control" aria-hidden="true">⌖</span></div>
        <div class="target-grid">
          <label class="field"><span>WEAPON SLOT</span><select value={selectedWeaponSlot} onchange={(e) => chooseSimulationWeapon(e.currentTarget.value as WeaponSlot)}><option value="primary">Primary · {loadoutWeapons.primary}</option><option value="secondary">Secondary · {loadoutWeapons.secondary}</option><option value="melee">Melee · {loadoutWeapons.melee}</option></select></label>
          <label class="field"><span>ENEMY</span><select bind:value={enemy} onchange={() => result = null}>{#each data?.enemies ?? [] as item}<option>{item}</option>{/each}</select></label>
          <label class="field"><span>ENEMY LEVEL</span><input type="number" min="1" max="999" bind:value={level} onchange={() => result = null}/></label>
        </div>
        {#if weaponProfile?.incarnon}
          {#if weaponProfile.incarnon.requiresAdapter}
            <label class="steel-toggle"><input type="checkbox" checked={currentIncarnonConfig.adapterInstalled} onchange={(event) => updateIncarnonConfig({ adapterInstalled: event.currentTarget.checked })}/><span class="switch"></span><span><b>{weaponProfile.incarnon.adapterName} installed</b><small>Unlock this weapon’s Incarnon Form and evolution perks</small></span><span class="tag">GENESIS</span></label>
          {:else}
            <div class="steel-toggle"><span class="switch" aria-hidden="true"></span><span><b>Native Incarnon weapon</b><small>Form and evolution perks are available</small></span><span class="tag">INCARNON</span></div>
          {/if}
          {#if !weaponProfile.incarnon.requiresAdapter || currentIncarnonConfig.adapterInstalled}
            <label class="field compact"><span>{weaponProfile?.isMelee ? 'MELEE ATTACK' : 'FIRE MODE'}</span><select value={attackMode} onchange={(event) => setAttackMode(event.currentTarget.value)}>{#each weaponProfile?.attackModes.filter(mode => !mode.isIncarnon || !weaponProfile?.incarnon?.requiresAdapter || currentIncarnonConfig.adapterInstalled) ?? [] as mode}<option value={mode.id}>{mode.label}</option>{/each}</select></label>
            <div class="subsection-heading"><b>INCARNON EVOLUTIONS</b><small>Configure installed perks on the weapon screen</small></div>
          {/if}
        {/if}
        <label class="steel-toggle"><input type="checkbox" bind:checked={steelPath} onchange={() => result = null}/><span class="switch"></span><span><b>Steel Path</b><small>Apply Steel Path health and shield scaling</small></span><span class="tag">OPTIONAL</span></label>
        {#if weaponProfile?.adversary}<div class="adversary-summary"><b>{weaponProfile.adversary.family} Valence bonus</b><span>{currentAdversaryWeaponConfig.element ? `${currentAdversaryWeaponConfig.element} · ${Number(currentAdversaryWeaponConfig.bonusPct).toFixed(1)}%` : 'Set on the weapon screen before calculating'}</span><small>Native damage types are included from the weapon profile.</small></div>{/if}
        {#if canPrimeSelectedTarget}<label class="steel-toggle"><input type="checkbox" checked={targetPrimed} onchange={(event) => { targetPrimed = event.currentTarget.checked; recalculateVisibleResult(); }}/><span class="switch"></span><span><b>Target primed by Molecular Prime</b><small>Apply +100% damage vulnerability (×2 damage)</small></span><span class="tag">TARGET</span></label>{/if}
        {#if hasFatalAffliction}
          <div class="subsection-heading"><b>STATUS TYPES ON TARGET</b><small>Fatal Affliction adds 40% direct damage per type</small></div>
          <div class="include-grid">{#each damageStatusTypes as status}<label><input type="checkbox" checked={currentIncarnonConfig.statusTypes.includes(status)} onchange={(event) => setIncarnonTargetStatus(status, event.currentTarget.checked)}/>{status}</label>{/each}</div>
        {/if}
        {#if conditionalIncarnonEffects.length > 0}
          <div class="subsection-heading"><b>INCARNON PERK CONDITIONS</b><small>Applied to this calculation only</small></div>
          <div class="include-grid">{#each conditionalIncarnonEffects as item}<label title={item.effect.sourceText}><input type="checkbox" checked={currentIncarnonConfig.activeConditions.includes(item.id)} onchange={(event) => setIncarnonCondition(item.id, event.currentTarget.checked)}/>{item.option.name}: {item.effect.condition}</label>{#if item.effect.stackMax}<label class="field compact"><span>{item.option.name} stacks (0–{item.effect.stackMax})</span><input type="number" min="0" max={item.effect.stackMax} value={currentIncarnonConfig.conditionStacks[item.id] ?? 0} onchange={(event) => setIncarnonConditionStacks(item.id, Number(event.currentTarget.value), item.effect.stackMax!)}/></label>{/if}{/each}</div>
        {/if}
        <div class="divider"></div>
        <div class="eyebrow">HIT CONDITIONS</div>
        <div class="segmented"><button class:active={hitZone === 'body'} onclick={() => { hitZone = 'body'; result = null; }}>Body</button><button class:active={hitZone === 'head'} onclick={() => { hitZone = 'head'; result = null; }}>Head</button></div>
        {#if hitZone === 'head'}<label class="field compact"><span>HEADSHOT MULTIPLIER <small>Editable assumption</small></span><input type="number" min="1" step="0.1" bind:value={headMultiplier} onchange={() => result = null}/></label>{/if}
        <label class="field compact"><span>CRITICAL HIT</span><select bind:value={critMode} onchange={() => result = null}><option value="normal">Use weapon’s normal crit chance</option><option value="both">Show non-critical and critical</option></select></label>
        <label class="field compact"><span>SIMULATION DURATION</span><select bind:value={simulationSeconds} onchange={() => result = null}><option value={5}>5 seconds</option><option value={10}>10 seconds</option><option value={20}>20 seconds</option><option value={30}>30 seconds</option></select></label>
        <div class="divider"></div><div class="eyebrow">INCLUDE IN THIS CALCULATION</div>
        <div class="include-grid"><label><input type="checkbox" bind:checked={includeFrameMods} onchange={() => result = null}/> Warframe mods & Ability Strength</label><label><input type="checkbox" bind:checked={includeAbilities} onchange={() => result = null}/> Active ability buffs</label><label><input type="checkbox" bind:checked={includeAuras} onchange={() => result = null}/> Aura effects</label><label><input type="checkbox" bind:checked={includeShards} onchange={() => result = null}/> Archon Shards</label><label><input type="checkbox" bind:checked={includeArcanes} onchange={() => result = null}/> Warframe Arcanes</label><label><input type="checkbox" bind:checked={includeCompanionEffects} onchange={() => result = null}/> Companion effects</label></div>
        <button class="calculate" disabled={!data || loading || Boolean(weaponProfile?.adversary && !currentAdversaryWeaponConfig.element)} onclick={calculate}>{loading ? 'Calculating…' : 'Calculate first hit'}<span>↗</span></button>
      </section>

      <section class="panel results-panel">
        <div class="panel-heading"><div><div class="eyebrow">03 / READOUT</div><h3>Damage preview</h3></div><span class="readout-dot"></span></div>
        {#if result}
          {#if result.critComparison}
            <div class="crit-comparison"><div><span>NON-CRITICAL</span><b>{Math.round(result.critComparison.nonCrit).toLocaleString()}<small>damage</small></b></div><div><span>CRITICAL</span><b>{Math.round(result.critComparison.critical).toLocaleString()}<small>damage</small></b></div></div>
          {:else}
            <div class="damage-number">{Math.round(firstHit).toLocaleString()}<small>damage</small></div>
          {/if}
          <div class="result-caption">Simulated {result.case?.attackProfile?.isContinuousBeam ? 'first beam tick' : weaponProfile?.isMelee ? 'melee hit' : 'first hit'} · {result.case?.attackProfile?.label ?? hitZone} · {hitZone}{result.case?.simulationParams?.heavyAttackComboMultiplier > 1 ? ` · ${result.case.simulationParams.heavyAttackComboMultiplier}× combo` : ''} · {critMode === 'normal' ? 'normal crit roll' : 'non-critical and critical hits'}</div>
          {#if simulationReadout}
            <section class="combat-readout" aria-label="Combat simulation results">
              <div class="combat-heading"><div><div class="field-label">FULL COMBAT SIMULATION</div><b>{simulationReadout.duration}s on target</b></div><span>{simulationReadout.samples} runs</span></div>
              <div class="combat-summary"><div><small>AVERAGE DAMAGE / SEC</small><b>{Math.round(simulationReadout.dps).toLocaleString()}</b></div><div><small>TOTAL DAMAGE</small><b>{Math.round(simulationReadout.total).toLocaleString()}</b></div><div><small>TIME TO KILL</small><b>{simulationReadout.kills}/{simulationReadout.samples ? simulationReadout.samples : 0} killed</b></div></div>
              <div class="timeline-title"><b>Damage over time</b><span>mean per second · cumulative {Math.round(simulationReadout.total).toLocaleString()}</span></div>
              <div class="timeline-chart" role="img" aria-label={`Average damage per second over ${simulationReadout.duration} seconds`}>
                {#each simulationReadout.timeline as point}
                  {@const peak = Math.max(1, ...simulationReadout.timeline.map(row => row.damage))}
                  <div class="timeline-column" title={`${point.second}s: ${Math.round(point.damage).toLocaleString()} damage; cumulative ${Math.round(point.cumulative).toLocaleString()}`}><i style={`height:${Math.max(3, point.damage / peak * 100)}%`}></i><small>{point.second}</small></div>
                {/each}
              </div>
              <div class="timeline-rows">{#each simulationReadout.timeline as point}<div><span>{point.second}s</span><b>{Math.round(point.damage).toLocaleString()}</b><small>{Math.round(point.cumulative).toLocaleString()} total</small></div>{/each}</div>
              <p class="simulation-note">One average across {simulationReadout.samples} seeded runs. Beam startup, critical hits, status effects, armor, and target health are applied by the local simulator. The readout is a model estimate.</p>
            </section>
          {/if}
          {#if firstHitStatusDamage > 0}<div class="proc-readout">+ {Math.round(firstHitStatusDamage).toLocaleString()} immediate {result.simulation.runs[0].forcedStatus} proc damage</div>{/if}
          <div class="stat-grid">
            <div class="stat"><span>CRIT CHANCE</span><b>{(totalStats?.finalCritChance ?? 0).toFixed(1)}<i>%</i></b></div>
            <div class="stat"><span>CRIT MULTIPLIER</span><b>{(totalStats?.finalCritMultiplier ?? 1).toFixed(2)}<i>×</i></b></div>
            <div class="stat"><span>{result.case?.attackProfile?.isContinuousBeam ? 'STATUS / BEAM' : 'STATUS CHANCE'}</span><b>{(totalStats?.finalStatusChance ?? 0).toFixed(1)}<i>%</i></b></div>
            <div class="stat"><span>FIRE RATE</span><b>{(totalStats?.finalFireRate ?? 0).toFixed(2)}<i>/s</i></b></div>
            <div class="stat"><span>{result.case?.attackProfile?.isContinuousBeam ? 'BEAM COPIES / TICK' : 'PROJECTILES / SHOT'}</span><b>{(totalStats?.finalMultishot ?? 1).toFixed(2)}<i>×</i></b></div>
          </div>
          <div class="damage-types"><div class="field-label">ATTACK DAMAGE / TYPE BEFORE TARGET</div>{#each shownDamageTypes as [kind, amount]}<span>{kind}<b>{amount.toFixed(2)}</b></span>{/each}</div>
          {#if calculation}
            <details class="calculation-breakdown">
              <summary>How this number was calculated</summary>
              <div class="calc-steps">
                <div class="calc-step"><b>1 · Start with the attack</b><code>{calculation.attackBase.toFixed(2)} base attack damage</code></div>
                {#if calculation.valenceElement}<div class="calc-step"><b>2 · Add {weaponProfile?.adversary?.family} Valence bonus</b><code>{calculation.attackBase.toFixed(2)} × {calculation.valenceBonusPct.toFixed(1)}% = {calculation.valenceBaseDamage.toFixed(2)} {calculation.valenceElement} base damage</code><small>The bonus is part of weapon base damage, so weapon elemental mods scale from it.</small></div>{/if}
                <div class="calc-step"><b>{calculation.valenceElement ? '3' : '2'} · Apply base damage mods</b><code>{(calculation.attackBase + calculation.valenceBaseDamage).toFixed(2)} × {calculation.baseDamageFactor.toFixed(3)} = {calculation.moddedBase.toFixed(2)} modded base damage</code><small>{calculation.damageBonusPct >= 0 ? '+' : ''}{calculation.damageBonusPct.toFixed(1)}% from equipped weapon and loadout damage bonuses.</small></div>
                {#if result.case?.loadoutBonusEffects?.length}<div class="calc-step"><b>Active loadout effects</b>{#each result.case.loadoutBonusEffects as effect}<code>{effect.source}: {effect.value > 0 ? '+' : ''}{Number(effect.value).toFixed(1)}% {effect.kind}{effect.element ? ` · ${effect.element}` : ''}</code>{/each}<small>Ability effects use the configured Ability Strength and active state. Their category determines whether they add to base damage, elemental damage, faction damage, or a separate weapon multiplier.</small></div>{/if}
                {#if calculation.charges > 0}
                  <div class="calc-step"><b>3 · Add Slam Capacitor</b><code>(1 + {calculation.damageBonusPct.toFixed(1)}% + {calculation.chargeBonusPct.toFixed(0)}%) ÷ (1 + {calculation.damageBonusPct.toFixed(1)}%) = {calculation.chargeFactor.toFixed(3)}×</code><small>{calculation.charges} charge{calculation.charges === 1 ? '' : 's'} add {calculation.chargeBonusPct.toFixed(0)}% to base damage.</small></div>
                {/if}
                {#if selectedAttack?.isHeavyAttack}
                  <div class="calc-step"><b>{calculation.charges > 0 ? '4' : '3'} · Apply heavy-attack combo</b><code>× {calculation.combo.toFixed(2)} combo multiplier</code></div>
                {/if}
                <div class="calc-step"><b>Damage types before the target</b>{#each shownDamageTypes as [kind, amount]}<code>{kind}: {amount.toFixed(2)}</code>{/each}<small>Damage types are quantized to 1/32 of modded base damage ({(calculation.moddedBase / 32).toFixed(3)} per step), then charge and combo multipliers are applied.</small></div>
                <div class="calc-step"><b>Apply critical, hit-location, vulnerability, and target effects</b>{#each calculation.hitTypeRows as row}<code>{row.kind}: {row.amount.toFixed(2)} × faction ×{row.factionMultiplier.toFixed(2)} × crit/head/vulnerability → {row.afterTarget.toFixed(2)} after target defenses{row.bypassShields ? ' · bypasses shields' : ''}{row.armorMinimumApplied ? ' · 1-damage armor minimum' : ''}</code>{/each}<code>Armor: {calculation.armor.toFixed(2)} · {calculation.armorReductionPct.toFixed(1)}% reduction · ×{calculation.armorFactor.toFixed(4)} to health damage</code><small>Crit tier {calculation.critTier}; critical damage factor ×{calculation.critFactor.toFixed(3)}{calculation.headshot ? ` · headshot ×${calculation.headMultiplier.toFixed(2)}` : ''}. Overguard absorbs damage first; Toxin bypasses shields; armor applies to health damage unless the damage type bypasses armor.</small></div>
                {#if calculation.vulnerabilityMultiplier > 1}<div class="calc-step"><b>Nova · Molecular Prime</b><code>Primed-target vulnerability: ×{calculation.vulnerabilityMultiplier.toFixed(2)} ({((calculation.vulnerabilityMultiplier - 1) * 100).toFixed(0)}% extra damage)</code></div>{/if}
                {#if calculation.targetStatusDamageMultiplier > 1}<div class="calc-step"><b>Incarnon · Fatal Affliction</b><code>Target status types: {currentIncarnonConfig.statusTypes.length} × 40% direct damage = ×{calculation.targetStatusDamageMultiplier.toFixed(2)}</code></div>{/if}
                <div class="calc-result"><span>Predicted direct hit</span><code>{calculation.predictedHit.toFixed(2)} → {Math.round(firstHit).toLocaleString()} displayed</code></div>
                {#if calculation.hasElectricProc}
                  <div class="calc-step"><b>Immediate Electricity proc</b><code>{calculation.moddedBase.toFixed(2)} × 0.5 × {calculation.chargeFactor.toFixed(3)} × {calculation.combo.toFixed(2)} × hit and target factors = {calculation.predictedProc.toFixed(2)}</code><small>The immediate proc starts at 50% of modded base damage and uses the same charge, combo, hit, and target factors.</small></div>
                {/if}
              </div>
            </details>
          {/if}
          <details><summary>Model notes & limitations</summary><ul>{#each result.simulation.runs[0].limitations as note}<li>{note}</li>{/each}{#if result.case?.attackProfile?.isIncarnon}<li>Incarnon damage profiles and evolution selections use the pinned weapon Wiki snapshot. Not every listed evolution effect is translated into a numeric simulation; untranslated perks remain visible by description. Charge generation, form-switch timing, ammo transitions, transformations with multi-step behavior, and special kill-triggered effects are not simulated unless explicitly modeled.</li>{/if}<li>Active ability presets currently model Roar, Solar Eclipse, Vex Armor Fury, Nourish weapon Viral, and Xata’s Whisper Void damage. Buff duration, range, casts, stacks, and ability-specific exceptions must be selected correctly by the user. Other abilities require a manually entered effect and are not inferred from descriptions.</li>{#if weaponProfile?.isMelee}<li>Attack totals come from Public Export. Arca Titron capacitor bonuses are additive with base-damage mods, and the guaranteed Electricity proc is shown separately. Heavy attack combo tier is configured separately. Stance-specific combo multipliers, radial multi-target/falloff, and exact attack timing remain outside this model.</li>{/if}</ul></details>
        {:else}
          <div class="empty-result"><div class="crosshair">＋</div><b>Your build, in numbers.</b><p>Set the weapon, enemy, hit location, and mods, then calculate a first hit.</p></div>
        {/if}
      </section>
    </section>
    {/if}
  </div>
  </div>
</main>

<style>
  :global(*){box-sizing:border-box} :global(body){margin:0;background:var(--app-bg);color:var(--app-text);font-family:Inter,ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;font-size:14px;color-scheme:dark} :global(button),:global(input),:global(select){font:inherit;color-scheme:dark}
  main{width:100%;max-width:none;margin:0;padding:0 12px}.topbar{height:56px;padding:0 4px;border-bottom:1px solid var(--app-line-soft);display:flex;align-items:center;justify-content:space-between}.brand{display:flex;align-items:center;gap:12px}.mark{width:34px;height:34px;border:1px solid var(--app-accent);color:var(--app-accent);display:grid;place-items:center;font-weight:800;font-size:18px;transform:rotate(45deg)}.mark::first-letter{transform:rotate(-45deg)}.eyebrow{font-size:10px;font-weight:800;letter-spacing:1.55px;color:var(--app-accent)}.brand h1{font-size:15px;margin:3px 0 0;letter-spacing:.1px}.status{color:var(--app-muted);font-size:11px;display:flex;align-items:center;gap:9px}.pulse,.readout-dot{height:7px;width:7px;background:var(--app-accent);border-radius:50%;box-shadow:0 0 12px color-mix(in srgb, var(--app-accent) 50%, transparent)}.separator{color:var(--app-line)}.layout{display:grid;grid-template-columns:1.02fr .98fr;gap:17px;align-items:start}.panel{background:var(--ed-panel);border:1px solid var(--app-line-soft);border-radius:var(--app-radius);padding:21px}.panel-heading{display:flex;justify-content:space-between;align-items:center;margin-bottom:20px}.panel-heading h3{margin:5px 0 0;font-size:17px;font-weight:600}.counter{font-size:11px;color:var(--app-text);border:1px solid var(--app-line);padding:5px 8px;border-radius:var(--app-radius)}.field{display:flex;flex-direction:column;gap:8px;margin-bottom:16px}.field>span,.field-label{font-size:10px;letter-spacing:1.1px;font-weight:750;color:var(--app-muted)}.field select,.field input,.rank-control input,.search input{color:var(--app-text);background:var(--app-control);border:1px solid var(--app-line);border-radius:var(--app-radius);padding:10px 11px;outline:none;min-width:0}.field select option{background:var(--app-control);color:var(--app-text)}.field select:focus,.field input:focus{border-color:var(--app-focus);box-shadow:0 0 0 1px color-mix(in srgb, var(--app-focus) 45%, transparent)}.capacity-row{display:flex;justify-content:space-between;align-items:center;padding:11px 0 14px;border-bottom:1px solid var(--app-line-soft)}.capacity-row small,.steel-toggle small{display:block;color:var(--app-muted);font-size:11px;margin-top:4px}.capacity-input{display:flex;align-items:center;gap:12px}.capacity-input b{font-size:13px;color:var(--app-accent)}.capacity-input i{font-style:normal;color:var(--app-muted);font-weight:500}.catalyst-toggle{height:42px;display:flex;align-items:center;gap:9px;color:var(--app-text);font-size:11px}.tag{border:1px solid var(--app-line);border-radius:var(--app-radius);color:var(--app-muted);padding:4px 6px;font-size:9px;font-weight:800;letter-spacing:.8px}.slots{display:grid;gap:7px}.slot-row{display:flex;gap:9px;align-items:stretch}.slot-index{width:28px;display:grid;place-items:center;font-size:10px;color:var(--app-muted);border:1px solid var(--app-line-soft);border-radius:var(--app-radius)}.slot-content{flex:1;min-width:0;display:grid;gap:5px}.slot-options{display:flex;gap:6px;align-items:center;min-height:29px}.slot-options select{padding:6px 8px;font-size:11px;color:var(--app-text)}.rank-control{margin-left:auto;color:var(--app-muted);font-size:9px;letter-spacing:.7px;display:flex;align-items:center;gap:6px}.rank-control input{width:48px;padding:5px 6px;font-size:11px}.clear{background:none;border:0;color:var(--app-muted);font-size:18px;cursor:pointer;padding:0 7px}.search{margin-top:13px;border:1px solid var(--app-line);background:var(--app-control);border-radius:var(--app-radius);display:flex;align-items:center;padding:0 9px;gap:8px;color:var(--app-muted)}.search input{border:0;background:none;flex:1;padding:9px 0;font-size:12px}.search small{font-size:10px;color:var(--app-muted)}.fineprint{font-size:10px;line-height:1.55;color:var(--app-muted);margin:12px 0 0}.right-column{display:grid;gap:17px}.target-icon{font-size:20px;color:var(--app-accent)}.target-grid{display:grid;grid-template-columns:1.1fr 1fr .45fr;gap:12px}.steel-toggle{display:flex;align-items:center;gap:9px;padding:10px;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:var(--app-radius);cursor:pointer}.steel-toggle input{display:none}.switch{width:25px;height:14px;border-radius:10px;background:var(--app-line);position:relative;transition:.15s}.switch:after{content:"";position:absolute;left:2px;top:2px;width:10px;height:10px;background:var(--app-text);border-radius:50%;transition:.15s}.steel-toggle input:checked+.switch{background:color-mix(in srgb, var(--app-accent) 30%, var(--app-bg))}.steel-toggle input:checked+.switch:after{left:13px;background:var(--app-accent)}.steel-toggle b{font-size:12px}.steel-toggle .tag{margin-left:auto}.divider{height:1px;background:var(--ui-divider);margin:18px 0}.segmented{display:flex;background:var(--app-control);padding:3px;border:1px solid var(--app-line-soft);border-radius:var(--app-radius);margin:9px 0 14px}.segmented button{flex:1;background:transparent;border:0;color:var(--app-muted);padding:8px;border-radius:2px;font-size:12px;cursor:pointer}.segmented button.active{background:color-mix(in srgb, var(--app-accent) 14%, var(--app-bg));color:var(--app-text)}.compact{margin:12px 0}.compact>span{display:flex;justify-content:space-between}.compact>span small{font-size:10px;letter-spacing:0;color:var(--app-muted);font-weight:500}.compact input,.compact select{padding:9px 10px}.calculate{width:100%;border:1px solid var(--app-line);background:var(--app-accent);color:var(--ed-bg);border-radius:var(--app-radius);padding:12px 14px;text-align:left;font-weight:750;font-size:12px;cursor:pointer;margin-top:4px}.calculate span{float:right;font-size:15px;line-height:12px}.calculate:disabled{opacity:.65;cursor:default}.results-panel{min-height:300px}.results-panel .panel-heading{margin-bottom:13px}.empty-result{min-height:210px;border:1px dashed var(--app-line);border-radius:var(--app-radius);display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:20px}.crosshair{font-size:27px;color:var(--app-accent);margin-bottom:9px}.empty-result b{font-size:14px}.empty-result p{max-width:230px;color:var(--app-muted);font-size:11px;line-height:1.6}.damage-number{font-size:45px;font-weight:650;letter-spacing:-2px;color:var(--app-accent);display:flex;align-items:baseline;gap:9px}.damage-number small{font-size:11px;letter-spacing:.6px;text-transform:uppercase;color:var(--app-muted);font-weight:600}.result-caption{font-size:11px;color:var(--app-muted);margin-top:1px}.stat-grid{display:grid;grid-template-columns:1fr 1fr;border-top:1px solid var(--ui-divider);border-bottom:1px solid var(--ui-divider);margin:17px 0}.stat{padding:11px 7px;border-bottom:1px solid var(--ui-divider)}.stat:nth-child(odd){border-right:1px solid var(--ui-divider)}.stat:nth-child(n+3){border-bottom:0}.stat span{font-size:9px;letter-spacing:.9px;color:var(--app-muted);font-weight:750}.stat b{display:block;font-size:17px;margin-top:4px;font-weight:550}.stat i{font-size:11px;color:var(--app-muted);font-style:normal;margin-left:3px}.damage-types{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin:14px 0}.damage-types .field-label{grid-column:1/-1}.damage-types span{display:flex;justify-content:space-between;color:var(--app-text);font-size:11px}.damage-types b{color:var(--app-text);font-weight:550}details{border-top:1px solid var(--ui-divider);padding-top:12px;color:var(--app-text);font-size:11px}summary{cursor:pointer}details ul{padding-left:17px;color:var(--app-muted);line-height:1.6}.error{background:color-mix(in srgb, var(--ed-danger) 18%, var(--app-bg));border:1px solid var(--ed-danger);color:var(--ed-fg);border-radius:var(--app-radius);padding:11px 13px;margin:0 0 15px;font-size:11px}.loading{color:var(--app-muted);font-size:12px;padding:8px 0 18px}
  .catalyst-toggle label{display:flex;align-items:center;gap:5px;color:#818686;font-size:8px;letter-spacing:.6px}.catalyst-toggle label input[type=number]{width:38px;background:var(--app-control);border:1px solid #303436;color:#eee;border-radius:3px;padding:4px;font-size:10px}.catalyst-toggle label.catalyst-check{font-size:9px;letter-spacing:0;color:#aeb2b0}.catalyst-toggle .tag{margin-left:auto}
  .calculation-breakdown{margin-top:12px}.calculation-breakdown summary{color:var(--app-accent);font-weight:650}.calc-steps{display:grid;gap:10px;margin-top:12px}.calc-step{display:grid;gap:4px;padding-left:9px;border-left:2px solid var(--app-line-soft)}.calc-step b{font-size:10px;color:#d4d8d5}.calc-step code,.calc-result code{font:11px ui-monospace,SFMono-Regular,Consolas,monospace;color:#e5e9e5;overflow-wrap:anywhere}.calc-step small{font-size:10px;color:#a5aba8;line-height:1.45}.calc-result{display:flex;flex-direction:column;gap:5px;padding:9px;background:color-mix(in srgb, var(--app-accent) 8%, var(--app-bg));border:1px solid var(--app-line);border-radius:3px}.calc-result span{font-size:9px;letter-spacing:.8px;color:var(--app-accent);font-weight:750}
  .attack-meta{display:flex;flex-wrap:wrap;gap:12px;margin:-8px 0 15px;color:#aab1ad;font-size:10px}.attack-meta span{letter-spacing:.7px}.attack-meta b{color:var(--app-accent);font-weight:600;margin-left:4px}
  main{width:100%;max-width:none;margin:0;padding:0 12px}.workbench{display:grid;grid-template-columns:220px minmax(0,1fr);gap:17px;align-items:start}.layout{grid-template-columns:1fr;min-width:0}.layout.sim-layout{grid-template-columns:1fr}.right-column{grid-template-columns:1fr 1fr;align-items:start}.loadout-rail{position:sticky;top:14px;display:grid;gap:6px;padding:12px;background:var(--ed-panel);border:1px solid var(--app-line-soft);border-radius:5px}.rail-heading{display:flex;justify-content:space-between;align-items:center;padding:2px 3px 7px}.rail-heading>span{font-size:8px;color:#9da4a0;border:1px solid #363b3d;padding:4px 6px;border-radius:3px}.rail-item{width:100%;display:grid;grid-template-columns:35px minmax(0,1fr) 12px;gap:8px;align-items:center;text-align:left;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:3px;padding:7px;color:#e5e9e5;cursor:pointer}.rail-item:hover,.rail-item.rail-active{border-color:var(--app-focus);background:color-mix(in srgb, var(--app-accent) 8%, var(--app-bg))}.rail-icon{width:32px;height:32px;display:grid;place-items:center;border:1px solid #2c3949;color:#779de2;font-size:17px}.rail-icon.frame-icon{color:#f06bd4;border-color:#60365e}.rail-item b{display:block;font-size:9px;letter-spacing:.8px}.rail-item small{display:block;margin-top:3px;color:#a9b0ad;font-size:10px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.rail-item i{font-style:normal;color:#a6b0ab}.rail-divider{height:1px;background:var(--app-line-soft);margin:5px 0}.rail-simulate{display:flex;align-items:center;gap:8px;width:100%;padding:10px 8px;background:var(--app-accent);border:0;border-radius:3px;color:#171a0d;font-size:9px;font-weight:850;letter-spacing:.6px;text-align:left;cursor:pointer}.rail-simulate span{font-size:16px}.rail-simulate i{margin-left:auto;font-style:normal;font-size:14px}.weapon-select-row{display:flex;gap:8px;align-items:center;min-width:0;margin:6px 0}.weapon-select-row>span{font-size:9px;letter-spacing:.8px;color:#a8afac;font-weight:800}.weapon-select-row select{min-width:0;flex:1;padding:8px;background:var(--app-control);border:1px solid var(--app-line);color:#f0f2ed;border-radius:3px;font-size:11px}.frame-rank-row label{display:flex;align-items:center;gap:4px;color:#9ea6a2;font-size:8px;letter-spacing:.5px;white-space:nowrap}.frame-rank-row input{width:42px;padding:5px;background:var(--app-control);border:1px solid #414749;color:#f0f2ed;border-radius:3px;font-size:10px}.frame-rank-row{display:flex;align-items:center;flex-wrap:wrap;gap:12px;margin:8px 0}.frame-rank-row>b{margin-left:auto;color:#aeb5b1;font-size:9px;letter-spacing:.7px}.frame-rank-row strong,.frame-capacity>b{color:var(--app-accent)}.frame-capacity{display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:10px 0;border-top:1px solid var(--app-line-soft);border-bottom:1px solid var(--app-line-soft)}.frame-capacity>span{font-size:9px;letter-spacing:.8px;color:#a6abaa;font-weight:800}.frame-capacity>b{margin-left:auto;font-size:12px}.frame-capacity>small{flex:0 0 100%;font-size:9px;color:#949b97}.ability-config{display:grid;gap:8px}.ability-result{display:flex;justify-content:space-between;gap:10px;padding:9px;background:color-mix(in srgb, var(--app-accent) 8%, var(--app-bg));border:1px solid var(--app-line);border-radius:3px;color:#b9c68a;font-size:10px}.ability-result b{color:var(--app-text)}.ability-result span{color:var(--app-accent)}.ability-row{display:flex;gap:7px;align-items:center;min-width:0;padding:7px;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:3px}.ability-row>select{flex:1;min-width:0;padding:7px;background:#151719;border:1px solid var(--app-line);color:#f0f2ed;border-radius:3px;font-size:10px}.ability-stack{display:flex;align-items:center;gap:4px;color:#aab1ad;font-size:9px;white-space:nowrap}.ability-stack input{width:58px;padding:5px;background:#151719;border:1px solid var(--app-line);color:#f0f2ed;border-radius:3px}.include-grid{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin:11px 0 14px}.include-grid label{display:flex;gap:6px;align-items:center;color:#c1c6c3;font-size:10px}.include-grid input{accent-color:var(--app-accent)}.right-column{display:grid;gap:17px;min-width:0}.build-column{display:grid;gap:17px;min-width:0}
  .mechanic-field{margin:-3px 0 15px}.mechanic-field small{color:#a6abaa;font-size:10px;margin-top:-3px}.proc-readout{font-size:11px;color:var(--app-accent);margin-top:5px}.crit-comparison{display:grid;grid-template-columns:1fr 1fr;border-top:1px solid var(--ui-divider);border-bottom:1px solid var(--ui-divider);margin:7px 0 10px}.crit-comparison>div{padding:10px 9px}.crit-comparison>div+div{border-left:1px solid var(--ui-divider)}.crit-comparison span{display:block;color:var(--app-muted);font-size:9px;font-weight:750;letter-spacing:.8px}.crit-comparison b{display:flex;align-items:baseline;gap:6px;color:var(--app-accent);font-size:30px;line-height:1.2}.crit-comparison small{color:var(--app-muted);font-size:9px;font-weight:600;text-transform:uppercase;letter-spacing:.4px}
  .build-column{display:grid;gap:17px;min-width:0}.squad-panel .panel-heading{margin-bottom:15px}.subsection-heading{display:flex;justify-content:space-between;gap:8px;margin:17px 0 8px;color:#a8afac;font-size:9px;letter-spacing:.8px}.subsection-heading small{font-size:9px;letter-spacing:0;font-weight:500;color:#989f9c}.shard-slots,.arcane-slots{display:grid;gap:6px}.shard-row,.arcane-row{display:flex;gap:7px;align-items:center;min-width:0}.shard-row>select,.arcane-row>select{flex:1;min-width:0;padding:7px;background:var(--app-control);border:1px solid var(--app-line);color:#eff1ed;border-radius:3px;font-size:10px}.shard-tau{display:flex;align-items:center;gap:4px;color:#b8bfbb;font-size:9px;white-space:nowrap}.shard-tau input,.buff-active input{accent-color:var(--app-accent)}.bond-toggle{margin-top:12px}.extra-buffs{display:grid;gap:6px}.extra-buff-row{display:flex;align-items:center;gap:5px;min-width:0}.extra-buff-row input,.extra-buff-row select{min-width:0;padding:7px 6px;background:var(--app-control);border:1px solid var(--app-line);color:#eff1ed;border-radius:3px;font-size:9px}.extra-buff-row input:first-child{flex:1.3}.extra-buff-row select{flex:1}.extra-buff-row input[type=number]{width:60px;flex:0 0 60px}.buff-active{display:flex;align-items:center;gap:3px;color:#adb4b0;font-size:9px;white-space:nowrap}.add-buff{border:1px solid var(--app-line);background:color-mix(in srgb, var(--app-accent) 10%, var(--app-bg));color:var(--app-accent);border-radius:3px;padding:6px 8px;font-size:9px;cursor:pointer}
  .passive-card{padding:9px 11px;background:var(--app-control);border:1px solid var(--app-line-soft);border-left:2px solid #779de2;border-radius:3px;margin:0 0 10px}.passive-card>span{font-size:8px;font-weight:800;letter-spacing:.8px;color:#aab2b8}.passive-card p{margin:5px 0 0;color:#e0e4e0;font-size:11px;line-height:1.5}.passive-card small{display:block;margin-top:5px;color:#9da5a1;font-size:9px;line-height:1.4}
  .ability-row{display:grid;grid-template-columns:28px minmax(120px,.8fr) minmax(170px,1.2fr) auto;gap:7px;align-items:center}.ability-row>select{min-width:0;padding:7px;background:#151719;border:1px solid var(--app-line);color:#f0f2ed;border-radius:3px;font-size:10px}.ability-name{min-width:0;display:grid;gap:3px}.ability-name b{font-size:10px;color:#e5e9e5}.ability-name small,.ability-unsupported{font-size:9px;color:#9da5a1;line-height:1.35}
  @media(max-width:850px){main{padding:0 20px}.layout{grid-template-columns:1fr}.status{font-size:0}.status .pulse{font-size:initial}.ability-row{grid-template-columns:28px minmax(100px,.8fr) minmax(145px,1.2fr) auto}}
  @media(max-width:650px){.shard-row,.arcane-row{flex-wrap:wrap}.extra-buff-row{flex-wrap:wrap}.extra-buff-row input:first-child{min-width:40%}}
  @media(max-width:480px){main{padding:0 12px}.topbar{height:70px}.panel{padding:15px}.target-grid{grid-template-columns:1fr 100px}.catalyst-toggle{gap:5px}}
  @media(max-width:900px){main{padding:0 18px}.workbench{grid-template-columns:178px minmax(0,1fr);gap:12px}.right-column{grid-template-columns:1fr}}
  @media(max-width:650px){.target-grid{grid-template-columns:1fr 1fr}.workbench{grid-template-columns:1fr}.loadout-rail{position:static;grid-template-columns:repeat(2,minmax(0,1fr))}.rail-heading,.rail-divider,.rail-simulate{grid-column:1/-1}.layout.sim-layout .right-column{grid-template-columns:1fr}.ability-row{grid-template-columns:28px minmax(0,1fr)}.ability-row>select,.ability-row .shard-tau,.ability-row .ability-stack,.ability-unsupported{grid-column:2}.include-grid{grid-template-columns:1fr 1fr}}
  main{max-width:1600px;padding:0 24px}
  .topbar{height:68px}
  .workbench{grid-template-columns:196px minmax(0,1fr);gap:14px}
  .layout.sim-layout .right-column{grid-template-columns:minmax(0,1.65fr) minmax(330px,.9fr);gap:14px}
  .layout.sim-layout .panel{padding:18px}
  .target-panel .panel-heading{margin-bottom:14px}
  .target-panel .field{gap:6px;margin-bottom:12px}
  .target-panel .steel-toggle{padding:8px 10px}
  .target-panel .divider{margin:14px 0}
  .target-panel .include-grid{gap:6px;margin:9px 0 12px}
  .results-panel .stat-grid{margin:12px 0}
  @media(max-width:1000px){.layout.sim-layout .right-column{grid-template-columns:1fr}}
  @media(max-width:900px){main{padding:0 18px}.workbench{grid-template-columns:178px minmax(0,1fr);gap:12px}}
  @media(max-width:650px){.workbench{grid-template-columns:1fr}.layout.sim-layout .right-column{grid-template-columns:1fr}}
  main{width:100%;max-width:none;margin:0;padding:0 12px}
  .topbar{height:56px;padding:0 4px}
  .brand h1{font-size:14px}
  .workbench{grid-template-columns:208px minmax(0,1fr);min-height:calc(100vh - 72px);gap:12px;align-items:stretch}
  .workbench.rail-collapsed{grid-template-columns:64px minmax(0,1fr)}
  .loadout-rail{height:calc(100vh - 84px);top:12px;align-content:start;padding:9px;gap:6px}
  .rail-heading{display:grid;grid-template-columns:32px minmax(0,1fr) auto;min-height:35px;align-items:center;gap:4px}
  .rail-heading .eyebrow{text-align:center}
  .rail-heading .rail-toggle{grid-column:1}
  .rail-collapsed .loadout-rail{align-items:center;padding:8px}
  .rail-collapsed .rail-heading{width:100%;grid-template-columns:1fr;justify-items:center;justify-content:center;padding:0 0 4px}
  .rail-collapsed .rail-item{width:42px;height:42px;min-height:42px;display:grid;grid-template-columns:1fr;place-items:center;padding:3px}
  .rail-collapsed .rail-copy,.rail-collapsed .rail-item i{display:none}
  .rail-collapsed .rail-icon{width:34px;height:34px}
  .rail-collapsed .rail-divider{width:100%;margin:2px 0}
  .rail-collapsed .rail-simulate{width:42px;height:42px;justify-content:center;padding:4px}
  .rail-collapsed .rail-sim-label,.rail-collapsed .rail-simulate i{display:none}
  .layout.sim-layout,.layout.sim-layout .right-column{min-width:0}
  .layout.sim-layout .right-column{grid-template-columns:minmax(0,1fr) minmax(460px,1fr);gap:12px}
  .layout.sim-layout .panel{height:100%;padding:16px}
  .target-panel .panel-heading{margin-bottom:12px}
  .target-panel .field{margin-bottom:10px}
  .target-panel .divider{margin:12px 0}
  .target-panel .include-grid{margin:8px 0 10px}
  .results-panel .stat-grid{margin:10px 0}

  @media(max-width:1100px){.layout.sim-layout .right-column{grid-template-columns:minmax(0,1fr) minmax(340px,1fr)}}
  @media(max-width:900px){main{padding:0 8px}.workbench{grid-template-columns:178px minmax(0,1fr);gap:9px}.workbench.rail-collapsed{grid-template-columns:60px minmax(0,1fr)}.layout.sim-layout .right-column{grid-template-columns:1fr}.loadout-rail{height:calc(100vh - 72px)}}
  @media(max-width:650px){.workbench,.workbench.rail-collapsed{grid-template-columns:1fr}.loadout-rail{height:auto;position:static;display:flex;flex-wrap:wrap;justify-content:center}.rail-heading{width:100%;justify-content:flex-end}.rail-item,.rail-collapsed .rail-item{width:42px;height:42px;min-height:42px;display:grid;grid-template-columns:1fr;place-items:center;padding:3px}.rail-copy,.rail-item i,.rail-collapsed .rail-copy,.rail-collapsed .rail-item i{display:none}.rail-divider{display:none}.rail-simulate,.rail-collapsed .rail-simulate{width:42px;height:42px;justify-content:center;padding:4px}.rail-sim-label,.rail-simulate i{display:none}}
  .catalog-search{position:relative;flex:0 1 540px;min-width:220px;z-index:20}.catalog-search-row{display:flex;gap:5px}.catalog-search-row input,.catalog-search-row select{height:34px;background:var(--app-control);border:1px solid var(--app-line);border-radius:var(--app-radius);color:var(--app-text);font-size:11px}.catalog-search-row input{min-width:0;flex:1;padding:0 10px}.catalog-search-row select{width:105px;padding:0 7px}.catalog-results{position:absolute;top:40px;left:0;right:0;max-height:min(65vh,620px);overflow:auto;background:var(--ed-panel);border:1px solid var(--app-line);border-radius:var(--app-radius);box-shadow:0 14px 36px #000b;padding:5px}.catalog-result{position:relative;display:grid;grid-template-columns:95px minmax(0,1fr);gap:3px 8px;width:100%;padding:8px;background:transparent;border:0;border-bottom:1px solid var(--app-line-soft);text-align:left;cursor:pointer}.catalog-result:hover,.catalog-result-active{background:color-mix(in srgb,var(--app-accent) 9%,var(--ed-panel))}.catalog-kind{grid-row:span 2;color:var(--app-accent);font-size:9px;text-transform:uppercase;letter-spacing:.6px;align-self:start;padding-top:2px}.catalog-result b{font-size:11px;color:var(--app-text)}.catalog-result small{font-size:10px;line-height:1.35;color:var(--app-muted);display:-webkit-box;-webkit-line-clamp:2;line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}.catalog-empty{margin:8px;color:var(--app-muted);font-size:11px}.catalog-detail{padding:9px;margin:6px 0;background:var(--app-bg);border:1px solid var(--app-line-soft);border-radius:var(--app-radius)}.catalog-detail>div{display:flex;justify-content:space-between;gap:8px}.catalog-detail>div b{font-size:11px}.catalog-detail>div span{font-size:9px;color:var(--app-muted)}.catalog-detail p{font-size:10px;color:var(--app-muted)}.catalog-detail pre{max-height:230px;overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere;font-size:9px;color:#c5d5ed;background:#0a0c10;padding:8px;border-radius:var(--app-radius)}
  @media(max-width:800px){.topbar{gap:8px}.catalog-search{flex:1;min-width:150px}.catalog-search-row select{width:58px}.status{font-size:0}.status .pulse{font-size:initial}}
  @media(max-width:550px){.brand h1{font-size:12px}.brand{gap:7px}.catalog-search-row select{display:none}}
  .riven-meta{display:grid;grid-template-columns:repeat(3,minmax(0,1fr)) auto;gap:8px;align-items:end;margin:10px 0}.riven-meta label,.riven-trait label{display:grid;gap:4px;color:#929995;font-size:8px;letter-spacing:.6px}.riven-meta input,.riven-meta select,.riven-trait input,.riven-trait select{min-width:0;width:100%;box-sizing:border-box;padding:7px;background:var(--app-control);border:1px solid var(--app-line);border-radius:var(--app-radius);color:var(--app-text);font-size:10px}.riven-drain{font-size:9px;color:var(--app-muted);white-space:nowrap}.riven-drain b{color:var(--app-accent);margin-left:4px}.riven-trait{display:grid;grid-template-columns:minmax(0,1.4fr) minmax(100px,.7fr) auto 28px;gap:8px;align-items:end;margin:6px 0}.riven-sign{font-size:9px;color:var(--app-muted);white-space:nowrap;padding-bottom:7px}.riven-actions{display:flex;gap:7px;margin:9px 0}.riven-actions button:disabled{opacity:.45;cursor:default}
  .adversary-config{margin:14px 0;padding:12px;border:1px solid var(--app-line-soft);background:color-mix(in srgb,var(--app-accent) 4%,var(--ed-panel));border-radius:var(--app-radius)}.adversary-fields{display:grid;grid-template-columns:minmax(0,1fr) 150px;gap:10px}.adversary-config .fineprint{margin:6px 0}.adversary-summary{display:grid;grid-template-columns:1fr auto;gap:4px 10px;margin-top:8px;padding:10px;border:1px solid var(--app-line-soft);background:var(--app-control);font-size:10px}.adversary-summary b{color:var(--app-text)}.adversary-summary span{color:var(--app-accent);text-align:right}.adversary-summary small{grid-column:1/-1;color:var(--app-muted)}
  @media(max-width:700px){.riven-meta{grid-template-columns:1fr 1fr}.riven-trait{grid-template-columns:1fr 100px 28px}.riven-sign{grid-column:1/3}}
  .combat-readout{margin:18px 0 15px;padding:13px;border:1px solid var(--app-line);background:color-mix(in srgb,var(--app-accent) 3%,var(--ed-panel));border-radius:var(--app-radius)}.combat-heading{display:flex;justify-content:space-between;align-items:center;margin-bottom:12px}.combat-heading b{display:block;margin-top:4px;font-size:13px}.combat-heading>span{font-size:9px;color:var(--app-muted);border:1px solid var(--app-line);padding:4px 6px;border-radius:var(--app-radius)}.combat-summary{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin-bottom:12px}.combat-summary>div{padding:9px;background:var(--ed-bg);border:1px solid var(--app-line-soft);min-width:0}.combat-summary small{display:block;color:var(--app-muted);font-size:8px;font-weight:750;letter-spacing:.7px}.combat-summary b{display:block;margin-top:4px;font-size:17px;color:var(--app-accent)}.combat-summary>div:last-child{grid-column:1/-1}.combat-summary>div:last-child b{font-size:13px;color:var(--app-text)}.timeline-title{display:flex;justify-content:space-between;gap:8px;align-items:baseline;margin:12px 0 5px}.timeline-title b{font-size:11px}.timeline-title span{font-size:8px;color:var(--app-muted);text-align:right}.timeline-chart{height:94px;display:flex;align-items:stretch;gap:3px;padding:6px 2px 0;border-bottom:1px solid var(--app-line-soft)}.timeline-column{flex:1;min-width:0;display:flex;flex-direction:column;align-items:center;justify-content:flex-end;gap:4px}.timeline-column i{display:block;width:75%;min-height:2px;background:var(--app-accent);border-radius:2px 2px 0 0}.timeline-column small{font-size:7px;color:var(--app-muted)}.timeline-rows{display:grid;grid-template-columns:1fr 1fr;gap:0 10px;margin-top:8px}.timeline-rows>div{display:grid;grid-template-columns:24px 1fr auto;gap:4px;align-items:center;padding:5px 0;border-bottom:1px solid var(--app-line-soft);font-size:9px}.timeline-rows span,.timeline-rows small{color:var(--app-muted)}.timeline-rows b{text-align:right;font-size:10px;font-weight:650}.simulation-note{margin:10px 0 0;color:var(--app-muted);font-size:9px;line-height:1.45}
  @media(max-width:700px){.timeline-rows{grid-template-columns:1fr}}
  .loadout-save{height:40px;padding:0 16px;border:1px solid var(--app-line);border-radius:var(--app-radius);background:var(--app-accent);color:var(--ed-bg);font-size:10px;font-weight:800;cursor:pointer;white-space:nowrap}.loadout-save span{margin-left:18px;font-size:14px}.loadouts-page{display:grid;align-content:start;gap:14px;width:100%;min-width:0}.loadouts-intro>p{max-width:620px;margin:-5px 0 18px;color:var(--app-muted);font-size:12px;line-height:1.55}.loadout-create-row{display:flex;align-items:end;gap:10px;max-width:780px}.loadout-create-row .field{flex:1;margin:0}.loadout-create-row input{height:40px}.loadout-message{margin-top:12px;color:var(--app-accent);font-size:10px}.saved-list-panel{min-height:260px}.saved-loadout-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(245px,1fr));gap:10px}.saved-loadout-card{display:flex;flex-direction:column;justify-content:space-between;gap:22px;min-height:125px;padding:14px;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:var(--app-radius)}.saved-loadout-card.saved-loadout-active{border-color:var(--app-focus)}.saved-loadout-card-title{display:flex;align-items:flex-start;gap:11px;min-width:0}.saved-loadout-mark{display:grid;place-items:center;flex:0 0 34px;height:34px;border:1px solid var(--app-line);color:var(--app-accent);font-size:17px}.saved-loadout-card h4{margin:0;color:var(--app-text);font-size:13px;font-weight:650;overflow-wrap:anywhere}.saved-loadout-card small{display:block;margin-top:6px;color:var(--app-muted);font-size:9px}.saved-loadout-actions{display:flex;gap:7px}.loadout-open,.loadout-remove{height:32px;padding:0 11px;border:1px solid var(--app-line);border-radius:var(--app-radius);font-size:9px;font-weight:750;cursor:pointer}.loadout-open{flex:1;background:var(--app-accent);color:var(--ed-bg)}.loadout-remove{background:transparent;color:var(--app-muted)}.loadouts-empty{display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:190px;padding:25px;border:1px dashed var(--app-line);text-align:center}.loadouts-empty>span{color:var(--app-accent);font-size:25px}.loadouts-empty>b{margin-top:10px;font-size:13px}.loadouts-empty>p{max-width:370px;color:var(--app-muted);font-size:11px;line-height:1.5}
  @media(max-width:700px){.loadout-create-row{align-items:stretch;flex-direction:column}.loadout-create-row .field{width:100%}.loadout-create-row .loadout-save{width:100%;text-align:left}}
  .weapon-slot-layout{display:grid;grid-template-columns:minmax(0,4fr) minmax(210px,1.15fr);gap:10px;align-items:start}.weapon-slots-grid{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:9px;align-content:start}.weapon-slots-grid .slot-row{display:flex;flex-direction:column;gap:4px;min-width:0}.weapon-slots-grid .slot-index{width:auto;height:16px;justify-content:start;padding:0 6px}.weapon-slots-grid .slot-content{width:100%}.weapon-slots-grid .slot-options{flex-wrap:wrap}.weapon-special-slots{display:grid;gap:10px;min-width:0}.weapon-addon{min-width:0;padding:9px;border:1px solid var(--app-line-soft);background:color-mix(in srgb,var(--app-accent) 3%,var(--ed-panel));border-radius:var(--app-radius)}.weapon-addon .subsection-heading{margin:2px 0 7px}.weapon-addon .steel-toggle{padding:7px;gap:6px}.weapon-addon .steel-toggle b{font-size:10px}.weapon-addon .steel-toggle small{font-size:9px}.weapon-addon .field.compact{margin:9px 0}.weapon-addon .field.compact>span{font-size:9px}.weapon-addon .field.compact input,.weapon-addon .field.compact select,.weapon-exilus-select{width:100%;padding:8px;background:var(--app-control);border:1px solid var(--app-line);border-radius:var(--app-radius);color:var(--app-text);font-size:10px}.weapon-addon .slot-options{margin-top:5px}.weapon-addon .fineprint{font-size:9px;margin:6px 0 0}.weapon-addon .arcane-model-gap{padding:7px;border:1px solid #8a6431;background:#241d13;color:#e3c88a}.weapon-addon :disabled{opacity:.55}
  @media(max-width:900px){.weapon-slot-layout{grid-template-columns:1fr}.weapon-special-slots{grid-template-columns:1fr 1fr}}
  @media(max-width:600px){.weapon-slots-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.weapon-special-slots{grid-template-columns:1fr}}
  .weapon-slots-grid{overflow:visible;row-gap:12px}.weapon-slots-grid .slot-row{position:relative;z-index:1}.weapon-slots-grid .slot-row:hover,.weapon-slots-grid .slot-row:focus-within{z-index:12}.weapon-slots-grid .slot-index{width:24px;min-height:84px;align-self:stretch}.weapon-slots-grid .slot-content{gap:5px}.equipped-mod-card{--mod-rarity:#aab8c5;position:relative;display:grid;grid-template-columns:58px minmax(0,1fr) 18px;gap:7px;align-items:center;min-height:68px;padding:6px;border:1px solid color-mix(in srgb,var(--mod-rarity) 75%,var(--app-line));background:linear-gradient(135deg,color-mix(in srgb,var(--mod-rarity) 18%,var(--app-control)),var(--app-control) 65%);border-radius:3px;color:var(--app-text)}.rarity-common{--mod-rarity:#c88e54}.rarity-uncommon{--mod-rarity:#aeb8c1}.rarity-rare{--mod-rarity:#d7ad47}.rarity-legendary{--mod-rarity:#d7b4ff}.rarity-unique,.rarity-archon{--mod-rarity:#f18a5f}.mod-artwork{position:relative;display:grid;place-items:center;overflow:hidden;width:58px;height:60px;background:radial-gradient(ellipse at center,color-mix(in srgb,var(--mod-rarity) 28%,#111820),#0b1017 72%);border:1px solid color-mix(in srgb,var(--mod-rarity) 60%,transparent)}.mod-artwork img{width:100%;height:100%;object-fit:contain;filter:drop-shadow(0 2px 4px #000b)}.polarity-glyph{position:absolute;z-index:1;top:2px;left:4px;color:#e3eef6;text-shadow:0 1px 3px #000;font-size:12px;font-weight:900}.equipped-mod-copy{display:grid;gap:3px;min-width:0}.equipped-mod-copy>b{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:10px;font-weight:750}.equipped-mod-copy>span{font-size:9px;line-height:1.2;color:#dbe4ec;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.equipped-mod-copy>small{margin-top:2px;color:var(--app-muted);font-size:8px;letter-spacing:.7px}.mod-remove{align-self:start;border:0;background:transparent;color:var(--app-muted);font-size:16px;cursor:pointer;padding:0 2px}.mod-remove:hover{color:var(--ed-danger)}.slot-dropzone{display:flex;align-items:center;justify-content:center;gap:8px;min-height:68px;padding:8px;border:1px dashed var(--app-line);background:color-mix(in srgb,var(--app-accent) 3%,var(--ed-bg));color:var(--app-muted);transition:background .12s,border-color .12s}.slot-row:has(.slot-dropzone):hover .slot-dropzone{border-color:var(--app-accent);background:color-mix(in srgb,var(--app-accent) 10%,var(--ed-bg))}.empty-mod-mark{font-size:19px;color:var(--app-accent)}.slot-dropzone b{font-size:10px;font-weight:600}.slot-dropzone small{font-size:9px}.slot-options{min-height:27px}.slot-options select{max-width:100%;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:3px;color:var(--app-text)}.mod-hover-preview{display:none;position:absolute;top:calc(100% + 6px);left:0;width:260px;max-height:360px;overflow:auto;padding:10px;background:linear-gradient(155deg,#1d2732,#0e141b 65%);border:1px solid var(--mod-rarity);box-shadow:0 14px 36px #000d;border-radius:4px;text-align:left;color:var(--app-text);pointer-events:none}.equipped-mod-card:hover .mod-hover-preview,.equipped-mod-card:focus-within .mod-hover-preview,.mod-library-card:hover .mod-hover-preview,.mod-library-card:focus-visible .mod-hover-preview{display:block}.preview-head{display:flex;align-items:center;gap:9px;padding-bottom:8px;border-bottom:1px solid var(--app-line-soft)}.preview-head .mod-artwork{flex:0 0 54px;width:54px;height:58px}.preview-head>b,.preview-head span>b{display:block;font-size:12px}.preview-head small{display:block;margin-top:3px;color:var(--app-muted);font-size:9px;text-transform:uppercase;letter-spacing:.4px}.preview-ranks{display:grid;gap:3px;margin-top:8px}.preview-ranks>div,.preview-ranks>span{display:grid;grid-template-columns:64px minmax(0,1fr);gap:7px;align-items:start;padding:4px 5px;background:#ffffff08}.preview-ranks>div.rank-current{background:color-mix(in srgb,var(--app-accent) 18%,transparent);outline:1px solid color-mix(in srgb,var(--app-accent) 50%,transparent)}.preview-ranks small{font-size:8px;color:var(--app-muted);letter-spacing:.4px}.preview-ranks span{font-size:9px;line-height:1.3}.mod-hover-preview footer,.library-preview-foot{display:flex;justify-content:space-between;margin-top:8px;padding-top:7px;border-top:1px solid var(--app-line-soft);color:#d8e6f4;font-size:9px;font-weight:700;letter-spacing:.4px}.mod-library{position:relative;z-index:2;margin-top:13px;padding-top:11px;border-top:1px solid var(--app-line-soft)}.mod-library .subsection-heading{margin:0 0 6px}.mod-library-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(120px,1fr));gap:8px;overflow:visible;padding:3px 1px 8px}.mod-library-card{--mod-rarity:#aab8c5;position:relative;z-index:1;display:grid;grid-template-rows:74px auto minmax(26px,1fr) auto;gap:5px;min-width:0;min-height:148px;padding:7px;background:linear-gradient(150deg,color-mix(in srgb,var(--mod-rarity) 12%,var(--app-control)),var(--app-control) 75%);border:1px solid color-mix(in srgb,var(--mod-rarity) 50%,var(--app-line-soft));border-radius:3px;color:var(--app-text);text-align:left;cursor:grab}.mod-library-card:hover,.mod-library-card:focus-visible{z-index:10;border-color:var(--mod-rarity);box-shadow:0 4px 15px #0008;outline:none}.mod-library-card:active{cursor:grabbing}.mod-library-card.mod-equipped{opacity:.52;cursor:default}.library-mod-image{position:relative;display:grid;place-items:center;overflow:hidden;width:100%;height:74px;background:radial-gradient(ellipse at center,color-mix(in srgb,var(--mod-rarity) 25%,#101820),#0b1017 72%);border-bottom:1px solid color-mix(in srgb,var(--mod-rarity) 60%,transparent)}.library-mod-image img{width:100%;height:100%;object-fit:contain;filter:drop-shadow(0 2px 5px #000b)}.missing-mod-art{font-size:28px;color:var(--mod-rarity)}.library-mod-name{display:-webkit-box;overflow:hidden;-webkit-line-clamp:2;line-clamp:2;-webkit-box-orient:vertical;min-height:25px;font-size:9px;line-height:1.25}.library-mod-stat{display:-webkit-box;overflow:hidden;-webkit-line-clamp:2;line-clamp:2;-webkit-box-orient:vertical;color:#c5d3df;font-size:8px;line-height:1.3}.library-mod-meta{display:flex;justify-content:space-between;gap:4px;color:var(--app-muted);font-size:8px}.library-mod-meta i{font-style:normal}.equipped-chip{position:absolute;top:5px;right:5px;padding:3px 4px;background:#091018dc;border:1px solid var(--app-line-soft);color:var(--app-muted);font-size:7px;font-weight:800;letter-spacing:.4px}.library-preview{top:auto;bottom:calc(100% + 6px);width:260px}.mod-library-card:nth-child(4n) .library-preview{left:auto;right:0}.library-preview .preview-head{display:flex}.library-preview .preview-ranks{max-height:220px;overflow:auto}.library-preview-foot{display:flex}.search{margin:8px 0}.mod-library .search input{width:100%;min-width:0}.mod-library .fineprint{margin-top:7px}
  @media(max-width:900px){.weapon-slots-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.weapon-slots-grid .slot-index{min-height:80px}}
  @media(max-width:600px){.weapon-slots-grid{grid-template-columns:1fr}.mod-library-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.mod-library-card:nth-child(2n) .library-preview{left:auto;right:0}}
  .frame-special-mod{position:relative;z-index:1;display:grid;grid-template-columns:24px minmax(0,1fr);gap:7px;align-items:start;overflow:visible;margin:7px 0}.frame-special-mod:hover,.frame-special-mod:focus-within{z-index:12}.frame-special-mod>.slot-index{width:24px;height:80px}.frame-special-mod>.equipped-mod-card,.frame-special-mod>.slot-dropzone{grid-column:2;min-width:0;width:100%}.frame-special-mod>.slot-options{grid-column:2;display:flex;flex-wrap:wrap;gap:8px;align-items:center}.frame-special-mod>.slot-options select{max-width:100%;padding:6px 8px;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:3px;color:var(--app-text);font-size:11px}
</style>
