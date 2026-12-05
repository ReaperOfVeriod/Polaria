<script lang="ts">
  import abilityIcons from '$lib/ability-icons.json';
  import { onMount } from 'svelte';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { relaunch } from '@tauri-apps/plugin-process';
  import { check, type Update } from '@tauri-apps/plugin-updater';
  import { emptyArcaneIcon, weaponArcaneIcon } from '$lib/arcane-icons';
  import { weaponArcaneEffects, weaponArcaneFitsWeapon, type WeaponArcaneDefinition, type WeaponArcaneEffect } from '$lib/weapon-arcanes';
  import { calculateAbilityOutputs, type WikiAbilityDefinition } from '$lib/ability-scaling';
  import { fuzzySearchScore } from '$lib/fuzzy-search';
  import ModCard from '$lib/ModCard.svelte';
  import RichGameText from '$lib/RichGameText.svelte';
  import { plainGameText } from '$lib/mod-stat-text';
  import { emeraldCorrosiveBonuses, styanaxPassiveBonuses } from '$lib/loadout-bonuses';
  import { calculateMaxEnergy, violetMeleeCritBonus } from '$lib/warframe-energy';
  import { sacrificialSetDisplayStats, sacrificialSetMultiplier as getSacrificialSetMultiplier } from '$lib/sacrificial-set';
  import { umbralSetDisplayStats, umbralSetMultiplier as getUmbralSetMultiplier } from '$lib/umbral-set';
  import { VULPAPHYLA_ANTIGENS, VULPAPHYLA_DUPLICATE_RESISTANCE_PERCENT, VULPAPHYLA_MUTAGENS, VULPAPHYLA_RESISTANCE_PERCENT } from '$lib/vulpaphyla-genetics';

  type ModChoice = { name: string; imageUrl: string; rarity: string; polarity: string; baseDrain: number; maxRank: number; kind: string; isUtility: boolean; rankStats: string[][]; compatibility: string };
  type Slot = { mod: string; rank: number; polarity: string };
  type ModDragSource = { area: 'weapon' | 'warframe' | 'companion' | 'companionClaws' | 'parazon'; index: number };
  type WeaponArcaneConfig = { adapterInstalled: boolean; name: string; rank: number; stacks: number; conditionActive?: boolean };
  type WeaponSlot = 'primary' | 'secondary' | 'melee';
  type ExaltedWeaponOption = { name: string; weaponSlot: WeaponSlot };
  type SavedLoadout = { name: string; updatedAt: string };
  type RivenStat = { id: string; name: string; kind: string; element?: string; valueUnit: string; supported: boolean; negativeAllowed?: boolean };
  type RivenTrait = { statId: string; value: number; negative: boolean };
  type RivenBuild = { enabled: boolean; rank: number; modPolarity: string; slotPolarity: string; traits: RivenTrait[] };
  type ActiveAbility = { kind: string; active: boolean; subsumed: boolean; stacks: number };
  type WarframeArcaneConfig = { name: string; active: boolean; rank: number };
  type DeveloperTraceEntry = { capturedAt: string; label: string; request: Record<string, any>; response: Result };
  type WarframeAbility = { abilityName: string; abilityUniqueName: string; description: string; wikiScaling?: WikiAbilityDefinition };
  type WarframeBaseStats = { health: number; shield: number; armor: number; energy: number; sprintSpeed: number };
  type IncarnonConfig = { adapterInstalled: boolean; evolution2: string; evolution3: string; evolution4: string; evolution5: string; freshHavocStacks: number; activeConditions: string[]; conditionStacks: Record<string, number>; statusTypes: string[] };
  type IncarnonEffect = { kind: string; value: number; chance?: number; condition?: string | null; sourceText: string; stackMax?: number };
  type EvolutionOption = { evolution: string; name: string; description: string; effects: IncarnonEffect[] };
  type AdversaryWeaponProfile = { family: 'Kuva' | 'Tenet' | 'Coda'; bonusSource: string; bonusTypes: string[]; minimumBonusPct: number; maximumBonusPct: number; maximumRank: number; valenceFusion: boolean; elementalVice: boolean };
  type AdversaryWeaponConfig = { element: string; bonusPct: number };
  type FocusNodeRecord = { nodeId: string; name: string; uniqueName: string; branch: string; treeStatus: 'current' | 'legacy'; rankCount: number; publicExport: Record<string, any>; mechanics: Record<string, any> };
  type FocusSchoolRecord = { schoolId: string; name: string; displayOrder: number; payload: Record<string, any>; artifact: { artifactId: string; name: string; payload: Record<string, any> } | null; nodes: FocusNodeRecord[] };
  type FocusCatalog = { available: boolean; schemaVersion: number; schools: FocusSchoolRecord[] };
  type InitialData = { weapons: string[]; primaryWeapons: string[]; secondaryWeapons: string[]; meleeWeapons: string[]; enemies: string[]; warframes: string[]; warframeAbilities: Record<string, WarframeAbility[]>; warframeStats: Record<string, WarframeBaseStats>; focusCatalog: FocusCatalog; companions: string[]; companionWeapons: string[]; indexedRecords: number };
  type CatalogHit = { id: string; category: string; name: string; summary: string; source: string; payload: Record<string, any>; score: number };
  type AttackMode = { id: string; label: string; baseDamage: number; radius: number; windUp: number; isSlam: boolean; isHeavyAttack: boolean; isIncarnon?: boolean; isContinuousBeam?: boolean; forcedProcs?: string[]; shotType?: string; isArea?: boolean; ammoCostPerAttack?: number; backbeatForcedProcCount?: number; punchThrough?: number; projectileVelocity?: number; abilityDamageMultipliersByRank?: number[] };
  type WeaponProfile = { name: string; isMelee: boolean; weaponCategory?: string; weaponClass?: string; weaponUniqueName?: string; attackModes: AttackMode[]; baseDamageTotal?: number; baseDamageByType?: Record<string, number>; criticalChance?: number; criticalMultiplier?: number; statusChance?: number; fireRate?: number; magazineSize?: number; reloadTime?: number; multishot?: number; accuracy?: number; adversary?: AdversaryWeaponProfile | null; incarnon?: { adapterName: string; requiresAdapter: boolean; naturalIncarnon: boolean; evolutions: Record<string, string[]>; evolutionOptions: Record<string, EvolutionOption[]>; notes: string[]; sourceUrls: string[]; hasFormModes?: boolean } | null; slamCapacitor?: { maxCharges: number; damageBonusPerCharge: number; rangeBonusPerCharge: number; forcedStatus: string } | null; range?: number; followThrough?: number; comboDuration?: number };
  type Result = { case: any; simulation: any; critComparison?: { nonCrit: number; critical: number; attackNonCrit?: number; attackCritical?: number } };
  const polarities = [
    { key: '', label: 'No polarity' }, { key: 'AP_ATTACK', label: 'Madurai' },
    { key: 'AP_DEFENSE', label: 'Vazarin' }, { key: 'AP_TACTIC', label: 'Naramon' },
    { key: 'AP_POWER', label: 'Zenurik' }, { key: 'AP_UNIVERSAL', label: 'Universal' },
  ];
  let data = $state<InitialData | null>(null);
  let mods = $state<ModChoice[]>([]);
  let rivenStats = $state<RivenStat[]>([]);
  let rivenBuilds = $state<Record<string, RivenBuild>>({});
  let rivenEditorOpen = $state(false);
  let incarnonEditorOpen = $state(false);
  let weaponProfile = $state<WeaponProfile | null>(null);
  let attackMode = $state('default');
  let weaponModes = $state<Record<string, string>>({});
  let incarnonConfigs = $state<Record<string, IncarnonConfig>>({});
  let adversaryWeaponConfigs = $state<Record<string, AdversaryWeaponConfig>>({});
  let slamCharges = $state(0);
  let heavyComboMultiplier = $state(1);
  let weapon = $state('Braton');
  let weaponPickerOpen = $state(false);
  let weaponPickerSearch = $state('');
  let selectedWeaponSlot = $state<WeaponSlot>('primary');
  const weaponPickerChoices = $derived((selectedWeaponSlot === 'primary' ? data?.primaryWeapons : selectedWeaponSlot === 'secondary' ? data?.secondaryWeapons : data?.meleeWeapons) ?? []);
  const exaltedWeaponLoadouts: Record<string, ExaltedWeaponOption[]> = {
    'Titania': [{ name: 'Dex Pixia', weaponSlot: 'secondary' }, { name: 'Diwata', weaponSlot: 'melee' }],
    'Titania Prime': [{ name: 'Dex Pixia Prime', weaponSlot: 'secondary' }, { name: 'Diwata Prime', weaponSlot: 'melee' }],
    'Excalibur': [{ name: 'Exalted Blade', weaponSlot: 'melee' }],
    'Excalibur Prime': [{ name: 'Exalted Prime Blade', weaponSlot: 'melee' }],
    'Excalibur Umbra': [{ name: 'Exalted Umbra Blade', weaponSlot: 'melee' }],
    'Ivara': [{ name: 'Artemis Bow', weaponSlot: 'primary' }],
    'Ivara Prime': [{ name: 'Artemis Bow Prime', weaponSlot: 'primary' }],
    'Mesa': [{ name: 'Regulators', weaponSlot: 'secondary' }],
    'Mesa Prime': [{ name: 'Regulators Prime', weaponSlot: 'secondary' }],
    'Hildryn': [{ name: 'Balefire Charger', weaponSlot: 'secondary' }],
    'Hildryn Prime': [{ name: 'Balefire Charger Prime', weaponSlot: 'secondary' }],
    'Baruuk': [{ name: 'Desert Wind', weaponSlot: 'melee' }],
    'Baruuk Prime': [{ name: 'Desert Wind Prime', weaponSlot: 'melee' }],
    'Valkyr': [{ name: 'Valkyr Talons', weaponSlot: 'melee' }],
    'Valkyr Prime': [{ name: 'Valkyr Prime Talons', weaponSlot: 'melee' }],
    'Wukong': [{ name: 'Iron Staff', weaponSlot: 'melee' }],
    'Wukong Prime': [{ name: 'Iron Staff Prime', weaponSlot: 'melee' }],
    'Sevagoth': [{ name: 'Shadow Claws', weaponSlot: 'melee' }],
    'Sevagoth Prime': [{ name: 'Shadow Claws Prime', weaponSlot: 'melee' }],
    'Dante': [{ name: 'Noctua', weaponSlot: 'secondary' }],
    'Jade': [{ name: 'Glory', weaponSlot: 'secondary' }],
    'Cyte-09': [{ name: 'Neutralizer', weaponSlot: 'primary' }],
    'Ash': [{ name: 'Shadow Clones', weaponSlot: 'melee' }],
    'Ash Prime': [{ name: 'Shadow Clones Prime', weaponSlot: 'melee' }],
    'Atlas': [{ name: 'Landslide Fists', weaponSlot: 'melee' }],
    'Atlas Prime': [{ name: 'Landslide Fists Prime', weaponSlot: 'melee' }],
    'Gara': [{ name: 'Shattered Lash', weaponSlot: 'melee' }],
    'Gara Prime': [{ name: 'Shattered Lash Prime', weaponSlot: 'melee' }],
    'Khora': [{ name: 'Whipclaw', weaponSlot: 'melee' }],
    'Khora Prime': [{ name: 'Whipclaw Prime', weaponSlot: 'melee' }],
    'Garuda': [{ name: 'Garuda Talons', weaponSlot: 'melee' }],
    'Garuda Prime': [{ name: 'Garuda Prime Talons', weaponSlot: 'melee' }],
    'Temple': [{ name: 'Lizzie', weaponSlot: 'primary' }],
  };
  const longestWeaponChoice = $derived(weaponPickerChoices.reduce((longest, name) => name.length > longest.length ? name : longest, ''));
  let activeScreen = $state('simulation');
  let interfaceScale = $state(1);
  const interfaceCanvas = { width: 1920, height: 1012, minScale: 0.6, maxScale: 1.25 };
  let interfaceCanvasHeight = $state(interfaceCanvas.height);
  const isScaledAppScreen = $derived(['simulation', 'primary', 'secondary', 'melee', 'exalted', 'warframe', 'companion', 'companionWeapon', 'focus', 'parazon', 'loadouts'].includes(activeScreen));
  let railCollapsed = $state(true);
  let loadoutWeapons = $state<Record<WeaponSlot, string>>({ primary: 'Braton', secondary: 'Pyrana', melee: 'Arca Titron' });
  let weaponBuilds = $state<Record<string, Slot[]>>({});
  let weaponRanks = $state<Record<string, number>>({});
  let weaponCatalysts = $state<Record<string, boolean>>({});
  let weaponExilusBuilds = $state<Record<string, Slot>>({});
  let weaponExilusAdapters = $state<Record<string, boolean>>({});
  let weaponArcaneConfigs = $state<Record<string, WeaponArcaneConfig>>({});
  let weaponArcaneDefinitions = $state<WeaponArcaneDefinition[]>([]);
  let arcanePickerOpen = $state(false);
  let arcanePreviewName = $state('');
  const defaultWeaponArcane: WeaponArcaneConfig = { adapterInstalled: true, name: 'none', rank: 5, stacks: 0, conditionActive: false };
  const currentWeaponExilus = $derived(weaponExilusBuilds[weapon] ?? { mod: '', rank: 0, polarity: '' });
  const currentWeaponExilusAdapterInstalled = $derived(weaponExilusAdapters[weapon] ?? true);
  const currentWeaponArcane = $derived(weaponArcaneConfigs[weapon] ?? defaultWeaponArcane);
  let warframe = $state('Nova Prime');
  const exaltedWeaponOptions = $derived((exaltedWeaponLoadouts[warframe] ?? []).filter(option => data?.weapons.includes(option.name)));
  const selectedExaltedWeapon = $derived(exaltedWeaponOptions.find(option => option.name === weapon) ?? null);
  const simulationWeaponChoice = $derived(selectedExaltedWeapon ? `exalted:${selectedExaltedWeapon.name}` : selectedWeaponSlot);
  let companion = $state('');
  let companionView = $state<'companion' | 'weapon'>('companion');
  type CompanionGenetics = { mutagens: string[]; antigens: string[] };
  type CompanionBuild = { slots: Slot[]; genetics?: CompanionGenetics };
  type CompanionWeaponBuild = { slots: Slot[]; stance: string };
  let companionBuilds = $state<Record<string, CompanionBuild>>({});
  let companionWeaponBuilds = $state<Record<string, CompanionWeaponBuild>>({});
  let companionWeaponSelections = $state<Record<string, string>>({});
  let companionWeaponName = $state('');
  let companionMods = $state<ModChoice[]>([]);
  let companionClawMods = $state<ModChoice[]>([]);
  let companionWeaponMods = $state<ModChoice[]>([]);
  let parazonMods = $state<ModChoice[]>([]);
  let parazonSearch = $state('');
  let parazonSlots = $state<Slot[]>(Array.from({ length: 3 }, () => ({ mod: '', rank: 0, polarity: '' })));
  let powerDrainReady = $state(false);
  const powerDrainEquipped = $derived(parazonSlots.some(slot => slot.mod === 'Power Drain'));
  let companionProfile = $state<Record<string, any> | null>(null);
  let companionGenetics = $state<CompanionGenetics>({ mutagens: [], antigens: [] });
  const companionIsVulpaphyla = $derived(Boolean(companionProfile && /vulpaphyla/i.test(companion)));
  const companionHasClaws = $derived(Boolean(companionProfile && (companionProfile.productCategory === 'KubrowPets' || /venari/i.test(companion))));
  const companionIsRobotic = $derived(Boolean(companionProfile && (companionProfile.productCategory === 'Sentinels' || /\bmoa\b/i.test(companion))));
  const companionHasWeapon = $derived(companionHasClaws || companionIsRobotic);
  const companionWeaponBuildKey = $derived(companion ? `${companion}::${companionHasClaws ? 'Claws' : companionWeaponName}` : '');
  let companionWeaponProfile = $state<WeaponProfile | null>(null);
  let companionSlots = $state<Slot[]>(Array.from({ length: 10 }, () => ({ mod: '', rank: 0, polarity: '' })));
  let companionClawSlots = $state<Slot[]>(Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' })));
  let companionClawStance = $state('');
  let focusSchool = $state('Naramon');
  let parazon = $state('Standard');
  let shards = $state(Array.from({ length: 5 }, () => ({ color: '', effect: 'none', tauforged: false })));
  let slingStrengthRank = $state(0);
  let slingStrengthUnlocked = $state(false);
  let slingStrengthActive = $state(false);
  let phoenixTalonsRank = $state(0);
  let phoenixTalonsUnlocked = $state(false);
  let shardEditorOpen = $state(false);
  let frameArcanes = $state<WarframeArcaneConfig[]>([{ name: 'none', active: false, rank: 5 }, { name: 'none', active: false, rank: 5 }]);
  let frameArcaneEditorOpen = $state(false);
  let enemy = $state('Lancer');
  let level = $state(50);
  let steelPath = $state(false);
  let targetPrimed = $state(false);
  let targetStatusTypes = $state<string[]>([]);
  let hitZone = $state('body');
  let critMode = $state('normal');
  let simulationSeconds = $state(10);
  let targetSequenceCount = $state(1);
  let headMultiplier = $state(3);
  let slots = $state<Slot[]>(Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' })));
  const defaultRivenBuild: RivenBuild = { enabled: false, rank: 8, modPolarity: '', slotPolarity: '', traits: [] };
  const currentRiven = $derived(rivenBuilds[weapon] ?? defaultRivenBuild);
  const weaponSacrificialSetMultiplier = $derived(weaponProfile?.isMelee
    ? getSacrificialSetMultiplier(slots.map(slot => slot.mod).filter(Boolean))
    : 1);
  const isRivenMod = (name: string) => /riven mod$/i.test(name);
  const currentRivenDisplayStats = $derived.by(() => currentRiven.traits.flatMap(trait => {
    const stat = rivenStats.find(item => item.id === trait.statId);
    if (!stat || !Number.isFinite(Number(trait.value))) return [];
    const value = Number(Math.abs(Number(trait.value)).toFixed(1)).toString();
    return [`${trait.negative ? '−' : '+'}${value}${stat.valueUnit} ${stat.name}`];
  }));
  const rivenCardIndex = $derived(slots.findIndex(slot => isRivenMod(slot.mod)));
  const virtualRivenSlot = $derived(currentRiven.enabled && rivenCardIndex < 0);
  const killStackingMultishotMod = $derived(slots.find(slot => ['Galvanized Chamber', 'Galvanized Diffusion', 'Galvanized Hell'].includes(slot.mod))?.mod ?? null);
  let result = $state<Result | null>(null);
  let developerTraceCapture = $state(false);
  let developerTraceEntries = $state<DeveloperTraceEntry[]>([]);
  let selectedDeveloperTrace = $state(0);
  let selectedDeveloperTraceRun = $state(0);
  let developerTraceMessage = $state('');
  let previewWeaponStats = $state<Record<string, any> | null>(null);
  let previewWeaponStatsError = $state('');
  let statsPreviewGeneration = 0;
  let weaponLoadGeneration = 0;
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
    const totalHealing = runs.length ? runs.reduce((sum: number, run: any) => sum + Number(run.totalHealing ?? 0), 0) / runs.length : 0;
    const kills = runs.filter((run: any) => !String(run.ttk).startsWith('>')).length;
    const targetsKilled = runs.length ? runs.reduce((sum: number, run: any) => sum + Number(run.targetsKilled ?? (String(run.ttk).startsWith('>') ? 0 : 1)), 0) / runs.length : 0;
    const killTriggeredMultishotStacks = runs.length ? runs.reduce((sum: number, run: any) => sum + Number(run.killTriggeredMultishotStacks ?? 0), 0) / runs.length : 0;
    return { duration, timeline, dps, total: dps * duration, totalHealing, kills, targetsKilled, killTriggeredMultishotStacks, samples: runs.length, ttk: runs[0]?.ttk ?? `> ${duration}s` };
  });
  let loading = $state(false);
  let error = $state('');
  let updateStatus = $state<'idle' | 'checking' | 'available' | 'installing' | 'current' | 'error'>('idle');
  let updatesSupported = $state(false);
  let pendingUpdate = $state<Update | null>(null);
  let updateError = $state('');
  let updateProgress = $state(0);
  let search = $state('');
  let frameSearch = $state('');
  let modPolarityFilter = $state('');
  let modSort = $state<'drain' | 'name'>('drain');
  let draggedModName = $state('');
  let draggedModSource = $state<ModDragSource | null>(null);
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
  let warframeBuilds = $state<Record<string, { slots: Slot[]; exilus: Slot; aura: Slot; aura2?: Slot; abilities: ActiveAbility[] }>>({});
  let warframeSlots = $state<Slot[]>(Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' })));
  let warframeExilus = $state<Slot>({ mod: '', rank: 0, polarity: '' });
  let warframeRank = $state(30);
  let warframeForma = $state(0);
  let auraSlot = $state<Slot>({ mod: '', rank: 0, polarity: '' });
  let auraSlot2 = $state<Slot>({ mod: '', rank: 0, polarity: '' });
  const jadeHasSecondAura = $derived(warframe.toLowerCase().replace(/ (prime|umbra)$/i, '') === 'jade');
  const equippedAuraSlots = $derived(jadeHasSecondAura ? [auraSlot, auraSlot2] : [auraSlot]);
  const umbralSetCount = $derived(warframeSlots.filter(slot => ['Umbral Intensify', 'Umbral Vitality', 'Umbral Fiber'].includes(slot.mod)).length);
  const umbralSetMultiplier = (modName: string) => getUmbralSetMultiplier(modName, umbralSetCount);
  const activeAuraName = $derived(equippedAuraSlots.find(slot => slot.mod)?.mod ?? '');
  let aura = $derived(activeAuraName === 'Steel Charge' ? 'steelCharge' : activeAuraName === 'Ready Steel' ? 'readySteel' : activeAuraName === 'Corrosive Projection' ? 'corrosiveProjection' : 'none');
  let activeAbilities = $state<ActiveAbility[]>(Array.from({ length: 4 }, () => ({ kind: 'none', active: false, subsumed: false, stacks: 275 })));
  let abilityEditorSlot = $state<number | null>(null);
  let activeWarframeAugments = $state<Record<string, boolean>>({});
  let includeFrameMods = $state(true);
  let includeAbilities = $state(true);
  let includeAuras = $state(true);
  let includeShards = $state(true);
  let includeArcanes = $state(true);
  let includeCompanionEffects = $state(true);
  let growingPowerActive = $state(false);
  const slingStrengthRanks = [{ bonus: 10, duration: 5 }, { bonus: 20, duration: 10 }, { bonus: 30, duration: 15 }, { bonus: 40, duration: 20 }];
  const currentSlingStrength = $derived(slingStrengthRanks[Math.max(0, Math.min(3, Number(slingStrengthRank) || 0))]);
  const activeSlingStrengthBonus = $derived(focusSchool === 'Madurai' && slingStrengthUnlocked && slingStrengthActive ? currentSlingStrength.bonus : 0);
  const phoenixTalonsRanks = [5, 10, 20, 30];
  const currentPhoenixTalonsBonus = $derived(phoenixTalonsRanks[Math.max(0, Math.min(3, Number(phoenixTalonsRank) || 0))]);
  let abilityStrength = $derived(100 + (includeFrameMods ? warframeSlots.reduce((sum, slot) => sum + frameModStat(slot, 'Ability Strength'), 0) + frameModStat(warframeExilus, 'Ability Strength') : 0) + (includeAuras && equippedAuraSlots.some(slot => slot.mod === 'Growing Power') && growingPowerActive ? auraPercent(equippedAuraSlots.find(slot => slot.mod === 'Growing Power')!, 'Ability Strength') : 0) + (includeShards ? shards.reduce((sum, shard) => shard.effect === 'crimsonStrength' ? sum + (shard.tauforged ? 15 : 10) : 0, 0) : 0) + activeSlingStrengthBonus + (includeAbilities && powerDrainEquipped && powerDrainReady ? 50 : 0));
  function maxEnergyForScenario(options: { includeFrameMods?: boolean; includeShards?: boolean; includeArcanes?: boolean } = {}) {
    const base = data?.warframeStats?.[warframe];
    if (!base) return 0;
    const rank = Math.max(0, Math.min(30, Number(warframeRank) || 0));
    const rankedEnergy = 100 + (base.energy - 100) * rank / 30;
    const includeMods = options.includeFrameMods ?? true;
    const includeShardBonuses = options.includeShards ?? true;
    const includeArcaneBonuses = options.includeArcanes ?? true;
    const energyModPct = includeMods ? frameStatModPercent(['Energy Max', 'Maximum Energy']) : 0;
    const armorModPct = includeMods ? frameStatModPercent(['Armor']) : 0;
    const azureEnergy = includeShardBonuses
      ? shards.reduce((sum, shard) => shard.effect === 'azureEnergy' ? sum + (shard.tauforged ? 75 : 50) : sum, 0)
      : 0;
    const azureArmor = includeShardBonuses
      ? shards.reduce((sum, shard) => shard.effect === 'azureArmor' ? sum + (shard.tauforged ? 225 : 150) : sum, 0)
      : 0;
    const armor = Math.round(base.armor * (1 + armorModPct / 100) + azureArmor);
    const battery = includeArcaneBonuses
      ? frameArcanes.find(arcane => arcane.name === 'arcaneBattery')?.rank ?? null
      : null;
    return calculateMaxEnergy({
      baseEnergy: rankedEnergy,
      energyModPct,
      flatEnergy: azureEnergy,
      armor,
      arcaneBatteryRank: battery,
    });
  }
  const warframeStatValues = $derived.by(() => {
    const base = data?.warframeStats?.[warframe];
    if (!base) return null;
    const rank = Math.max(0, Math.min(30, Number(warframeRank) || 0));
    // Export values are rank-30 values; health, shields, and energy start at
    // 100 at rank 0 and scale linearly as the frame ranks up.
    const ranked = (value: number) => 100 + (value - 100) * rank / 30;
    const pct = (aliases: string[]) => frameStatModPercent(aliases);
    const shardFlat = (effect: string) => shards.reduce((sum, shard) => shard.effect === effect ? sum + (shard.tauforged ? 225 : 150) : sum, 0);
    const shardPct = (effect: string) => shards.reduce((sum, shard) => shard.effect === effect ? sum + (shard.tauforged ? 15 : 10) : sum, 0);
    const healthBase = ranked(base.health) + shardFlat('azureHealth');
    const shieldBase = ranked(base.shield) + shardFlat('azureShields');
    const growingPowerBonus = equippedAuraSlots.some(slot => slot.mod === 'Growing Power') && growingPowerActive
      ? auraPercent(equippedAuraSlots.find(slot => slot.mod === 'Growing Power')!, 'Ability Strength') : 0;
    const strength = 100 + pct(['Ability Strength']) + growingPowerBonus + shardPct('crimsonStrength') + activeSlingStrengthBonus + (includeAbilities && powerDrainEquipped && powerDrainReady ? 50 : 0);
    const duration = 100 + pct(['Ability Duration']) + shardPct('crimsonDuration');
    const efficiency = 100 + pct(['Ability Efficiency']);
    const range = 100 + pct(['Ability Range']);
    return {
      health: Math.round(healthBase * (1 + pct(['Health', 'Maximum Health']) / 100)),
      shield: Math.round(shieldBase * (1 + pct(['Shield Capacity', 'Shields']) / 100)),
      armor: Math.round(base.armor * (1 + pct(['Armor']) / 100) + shardFlat('azureArmor')),
      energy: Math.round(maxEnergyForScenario()),
      sprintSpeed: Number((base.sprintSpeed * (1 + pct(['Sprint Speed']) / 100)).toFixed(2)),
      duration, efficiency, range, strength,
    };
  });
  const warframeBaseStatValues = $derived.by(() => {
    const base = data?.warframeStats?.[warframe];
    if (!base) return null;
    const rank = Math.max(0, Math.min(30, Number(warframeRank) || 0));
    const ranked = (value: number) => 100 + (value - 100) * rank / 30;
    return {
      health: ranked(base.health),
      shield: ranked(base.shield),
      armor: base.armor,
      energy: ranked(base.energy),
      sprintSpeed: base.sprintSpeed,
      duration: 100,
      efficiency: 100,
      range: 100,
      strength: 100,
    };
  });
  function frameStatColor(value: number, baseValue: number) {
    const delta = value - baseValue;
    if (Math.abs(delta) < 0.0001) return null;
    return delta > 0 ? '#65d38e' : '#ff737b';
  }
  const focusSchools = $derived(data?.focusCatalog.available
    ? data.focusCatalog.schools.map(school => school.name)
    : ['Madurai', 'Vazarin', 'Naramon', 'Zenurik', 'Unairu']);
  const selectedFocusSchool = $derived(data?.focusCatalog.schools.find(school => school.name === focusSchool));
  const damageStatusTypes = ['Impact', 'Puncture', 'Slash', 'Heat', 'Cold', 'Electricity', 'Toxin', 'Blast', 'Corrosive', 'Gas', 'Magnetic', 'Radiation', 'Viral', 'Void', 'Tau'];
  const conditionOverloadStatusTypes = [...damageStatusTypes, 'Lifted', 'Knockdown', 'Microwave'];
  const shardColors = [
    { value: 'crimson', label: 'Crimson' },
    { value: 'amber', label: 'Amber' },
    { value: 'azure', label: 'Azure' },
    { value: 'violet', label: 'Violet' },
    { value: 'topaz', label: 'Topaz' },
    { value: 'emerald', label: 'Emerald' },
  ];
  const shardPowerups: Record<string, { value: string; label: string; normalBonus: string; tauforgedBonus: string }[]> = {
    crimson: [
      { value: 'crimsonMeleeCrit', label: 'Melee Critical Damage', normalBonus: '+25%', tauforgedBonus: '+37.5%' },
      { value: 'crimsonPrimaryStatus', label: 'Primary Status Chance', normalBonus: '+25%', tauforgedBonus: '+37.5%' },
      { value: 'crimsonSecondaryCrit', label: 'Secondary Critical Chance', normalBonus: '+25%', tauforgedBonus: '+37.5%' },
      { value: 'crimsonStrength', label: 'Ability Strength', normalBonus: '+10%', tauforgedBonus: '+15%' },
      { value: 'crimsonDuration', label: 'Ability Duration', normalBonus: '+10%', tauforgedBonus: '+15%' },
    ],
    amber: [
      { value: 'amberStartingEnergy', label: 'Starting Energy', normalBonus: '+30% of max Energy', tauforgedBonus: '+45% of max Energy' },
      { value: 'amberHealthOrb', label: 'Health Orb Effectiveness', normalBonus: '+100%', tauforgedBonus: '+150%' },
      { value: 'amberEnergyOrb', label: 'Energy Orb Effectiveness', normalBonus: '+50%', tauforgedBonus: '+75%' },
      { value: 'amberCastingSpeed', label: 'Casting Speed', normalBonus: '+25%', tauforgedBonus: '+37.5%' },
      { value: 'amberParkour', label: 'Parkour Velocity', normalBonus: '+15%', tauforgedBonus: '+22.5%' },
    ],
    azure: [
      { value: 'azureHealth', label: 'Maximum Health', normalBonus: '+150', tauforgedBonus: '+225' },
      { value: 'azureShields', label: 'Shield Capacity', normalBonus: '+150', tauforgedBonus: '+225' },
      { value: 'azureEnergy', label: 'Maximum Energy', normalBonus: '+50', tauforgedBonus: '+75' },
      { value: 'azureArmor', label: 'Armor', normalBonus: '+150', tauforgedBonus: '+225' },
      { value: 'azureHealthRegen', label: 'Health Regeneration', normalBonus: '+5/s', tauforgedBonus: '+7.5/s' },
    ],
    violet: [
      { value: 'violetElectricAbility', label: 'Ability Damage vs. Electricity-affected enemies', normalBonus: '+10%', tauforgedBonus: '+15%' },
      { value: 'violetPrimaryElectric', label: 'Primary Electricity Damage', normalBonus: '+30% (+10% per matching shard)', tauforgedBonus: '+45% (+15% per matching shard)' },
      { value: 'violetMeleeCrit', label: 'Melee Critical Damage', normalBonus: '+25% (+25% over 500 max Energy)', tauforgedBonus: '+37.5% (+37.5% over 500 max Energy)' },
      { value: 'violetOrbConversion', label: 'Health/Energy Orb conversion', normalBonus: '+20%', tauforgedBonus: '+30%' },
    ],
    topaz: [
      { value: 'topazBlastHealth', label: 'Health per Blast kill', normalBonus: '+1 (max +300)', tauforgedBonus: '+2 (max +450)' },
      { value: 'topazBlastShields', label: 'Shields on Blast Status', normalBonus: '+5', tauforgedBonus: '+7.5' },
      { value: 'topazHeatCrit', label: 'Secondary Critical Chance per Heat kill', normalBonus: '+1% (max +50%)', tauforgedBonus: '+1.5% (max +75%)' },
      { value: 'topazRadiationAbility', label: 'Ability Damage vs. Radiation-affected enemies', normalBonus: '+10%', tauforgedBonus: '+15%' },
    ],
    emerald: [
      { value: 'emeraldToxinDamage', label: 'Toxin Status Effect Damage', normalBonus: '+30%', tauforgedBonus: '+45%' },
      { value: 'emeraldToxinHealing', label: 'Health per Toxin Status tick', normalBonus: '+2', tauforgedBonus: '+3' },
      { value: 'emeraldCorrosiveAbility', label: 'Ability Damage vs. Corrosion-affected enemies', normalBonus: '+10%', tauforgedBonus: '+15%' },
      { value: 'emeraldCorrosiveStacks', label: 'Maximum Corrosive stacks', normalBonus: '+2', tauforgedBonus: '+3' },
    ],
  };
  function setShardColor(shard: typeof shards[number], color: string) {
    shard.color = color;
    shard.effect = 'none';
    shard.tauforged = false;
    result = null;
  }
  function normalizeShards(saved: any) {
    const legacyColors: Record<string, string> = { crimsonMeleeCrit: 'crimson', violetMeleeCrit: 'violet' };
    return Array.from({ length: 5 }, (_, i) => {
      const shard = saved?.[i] ?? {};
      const color = shard.color ?? legacyColors[shard.effect] ?? '';
      const available = shardPowerups[color] ?? [];
      const effect = available.some(option => option.value === shard.effect) ? shard.effect : 'none';
      return { color, effect, tauforged: Boolean(shard.tauforged) };
    });
  }
  function normalizeFrameArcanes(saved: any): WarframeArcaneConfig[] {
    return Array.from({ length: 2 }, (_, index) => {
      const arcane = saved?.[index] ?? {};
      return {
        name: typeof arcane.name === 'string' ? arcane.name : 'none',
        active: Boolean(arcane.active),
        rank: Math.max(0, Math.min(5, Math.trunc(Number(arcane.rank ?? 5)) || 0)),
      };
    });
  }
  const arcaneChoices = [
    { value: 'none', label: 'Empty' },
    { value: 'arcaneBattery', label: 'Arcane Battery · Max Energy from Armor' },
    { value: 'arcaneFury', label: 'Arcane Fury · +180% melee damage' },
    { value: 'arcaneAvenger', label: 'Arcane Avenger · +45% critical chance' },
    { value: 'other', label: 'Other arcane · tracked only' },
  ];
  const compatibleWeaponArcanes = $derived(weaponArcaneDefinitions.filter(arcane => arcane.weaponSlot === selectedWeaponSlot && weaponArcaneFitsWeapon(arcane, weaponProfile?.weaponClass, weaponProfile?.weaponUniqueName)));
  const currentWeaponArcaneDefinition = $derived(weaponArcaneDefinitions.find(arcane => arcane.name === currentWeaponArcane.name));
  const previewWeaponArcane = $derived(compatibleWeaponArcanes.find(arcane => arcane.name === arcanePreviewName));
  function updateInterfaceScale() {
    const fitScale = Math.min(window.innerWidth / interfaceCanvas.width, window.innerHeight / interfaceCanvas.height);
    interfaceScale = Math.max(interfaceCanvas.minScale, Math.min(interfaceCanvas.maxScale, fitScale));
    interfaceCanvasHeight = Math.max(interfaceCanvas.height, window.innerHeight / interfaceScale);
  }

  async function checkForUpdates() {
    if (!isTauri()) return;
    await pendingUpdate?.close();
    pendingUpdate = null;
    updateError = '';
    updateProgress = 0;
    updateStatus = 'checking';
    try {
      pendingUpdate = await check();
      updateStatus = pendingUpdate ? 'available' : 'current';
    } catch (cause) {
      updateError = String(cause);
      updateStatus = 'error';
    }
  }

  async function handleUpdateButton() {
    if (updateStatus === 'available' && pendingUpdate) {
      updateStatus = 'installing';
      let downloaded = 0;
      let contentLength = 0;
      try {
        await pendingUpdate.downloadAndInstall((event) => {
          if (event.event === 'Started') {
            contentLength = Number(event.data.contentLength ?? 0);
            updateProgress = 0;
          } else if (event.event === 'Progress') {
            downloaded += event.data.chunkLength;
            updateProgress = contentLength > 0 ? Math.min(100, Math.round(downloaded / contentLength * 100)) : 0;
          } else if (event.event === 'Finished') {
            updateProgress = 100;
          }
        });
        await relaunch();
      } catch (cause) {
        updateError = String(cause);
        updateStatus = 'error';
      }
      return;
    }
    await checkForUpdates();
  }

  onMount(() => {
    updateInterfaceScale();
    window.addEventListener('resize', updateInterfaceScale);
    return () => window.removeEventListener('resize', updateInterfaceScale);
  });

  onMount(async () => {
    try { data = await invoke<InitialData>('initial_data'); rivenStats = await invoke<RivenStat[]>('riven_stat_options'); weaponArcaneDefinitions = (await Promise.all((['primary', 'secondary', 'melee'] as const).map(slot => invoke<WeaponArcaneDefinition[]>('weapon_arcane_options', { slot })))).flat(); activeAbilities = createAbilitySlots(warframe); await loadMods(weapon); [warframeMods, parazonMods] = await Promise.all([invoke<ModChoice[]>('mods_for_warframe'), invoke<ModChoice[]>('mods_for_parazon')]); savedLoadouts = await invoke<SavedLoadout[]>('saved_loadouts'); }
    catch (e) { error = String(e); }
  });

  onMount(() => {
    if (isTauri()) {
      updatesSupported = true;
      void checkForUpdates();
    }
  });
  const selectedMods = $derived(mods
    .map(mod => ({ mod, score: fuzzySearchScore(search, [mod.name, mod.compatibility, ...mod.rankStats.flat()]) }))
    .filter(({ mod, score }) => score !== undefined && (!modPolarityFilter || (modPolarityFilter === 'none' ? !mod.polarity : mod.polarity === modPolarityFilter)))
    .sort((a, b) => (search ? a.score! - b.score! : 0) || (modSort === 'drain' ? (Math.abs(a.mod.baseDrain) - Math.abs(b.mod.baseDrain)) || a.mod.name.localeCompare(b.mod.name) : a.mod.name.localeCompare(b.mod.name)))
    .map(({ mod }) => mod));
  const visibleParazonMods = $derived(parazonMods
    .map(mod => ({ mod, score: fuzzySearchScore(parazonSearch, [mod.name, mod.compatibility, ...mod.rankStats.flat()]) }))
    .filter(({ score }) => score !== undefined)
    .sort((a, b) => (parazonSearch.trim() ? a.score! - b.score! : 0) || a.mod.name.localeCompare(b.mod.name))
    .map(({ mod }) => mod));
  const availableMods = $derived(selectedMods.filter(mod => !slots.some(slot => slot.mod === mod.name) && currentWeaponExilus.mod !== mod.name));
  const weaponExilusMods = $derived(mods.filter(m => m.isUtility).sort((a, b) => a.name.localeCompare(b.name)));
  const normalFrameMods = $derived(warframeMods.filter(m => m.kind === 'WARFRAME' && compatibleWithWarframe(m)));
  const frameSearchStat = $derived(frameStatFromSearch(frameSearch));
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
    { kind: 'warcry', name: 'Warcry', from: 'Valkyr' },
  ];
  const currentPassive = $derived(passiveForWarframe(warframe));
  const auraMods = $derived(warframeMods.filter(m => m.kind === 'AURA'));
  const exilusMods = $derived(warframeMods.filter(m => m.kind === 'WARFRAME' && m.isUtility && compatibleWithWarframe(m)));
  const framePickerMods = $derived([...normalFrameMods, ...exilusMods, ...auraMods]
    .filter((mod, index, catalog) => catalog.findIndex(item => item.name === mod.name) === index)
    .map(mod => ({
      mod,
      score: fuzzySearchScore(frameSearch, [mod.name, mod.compatibility, ...mod.rankStats.flat()]),
      statMatch: Boolean(frameSearchStat && frameModAffectsStat(mod, frameSearchStat)),
    }))
    .filter(({ score, statMatch }) => !frameSearch.trim() || score !== undefined || statMatch)
    .sort((a, b) => (frameSearch.trim() ? (a.score ?? Number.MAX_SAFE_INTEGER) - (b.score ?? Number.MAX_SAFE_INTEGER) : 0) || a.mod.name.localeCompare(b.mod.name))
    .map(({ mod }) => mod));
  const availableFrameMods = $derived(framePickerMods.filter(mod => !warframeSlots.some(slot => slot.mod === mod.name) && warframeExilus.mod !== mod.name && auraSlot.mod !== mod.name && auraSlot2.mod !== mod.name));
  const weaponAugments = $derived([...warframeSlots, warframeExilus].map(slot => ({ slot, element: augmentElement(slot.mod) })).filter(item => item.element));
  const warframeCapacity = $derived(30 + Number(warframeRank) + equippedAuraSlots.reduce((sum, slot) => sum + auraCapacityBonus(slot, auraMods), 0));
  const warframeDrain = $derived(warframeSlots.reduce((sum, slot) => sum + frameSlotDrain(slot, normalFrameMods), 0) + frameSlotDrain(warframeExilus, exilusMods));
  const capacity = $derived((Number(weaponRank) + Number(masteryRank)) * (catalyst ? 2 : 1));
  const weaponExilusDrain = $derived.by(() => {
    const mod = weaponExilusMods.find(item => item.name === currentWeaponExilus.mod);
    if (!mod) return 0;
    const raw = mod.baseDrain < 0 ? mod.baseDrain : mod.baseDrain + currentWeaponExilus.rank;
    if (!currentWeaponExilus.polarity || !mod.polarity) return Math.max(0, raw);
    return Math.max(0, currentWeaponExilus.polarity === mod.polarity ? Math.ceil(raw / 2) : Math.ceil(raw * 1.25));
  });
  const totalDrain = $derived(slots.slice(0, virtualRivenSlot ? 7 : 8).reduce((sum, slot, index) => {
    if (index === rivenCardIndex) return sum;
    if (!slot.mod) return sum;
    const mod = mods.find(m => m.name === slot.mod);
    if (!mod) return sum;
    const raw = mod.baseDrain < 0 ? mod.baseDrain : mod.baseDrain + slot.rank;
    if (!slot.polarity || !mod.polarity) return sum + raw;
    return sum + (slot.polarity === mod.polarity ? Math.ceil(raw / 2) : Math.ceil(raw * 1.25));
  }, 0) + (currentRiven.enabled ? rivenDrain(currentRiven) : 0) + (currentWeaponExilusAdapterInstalled ? weaponExilusDrain : 0));
  const equippedModCount = $derived(slots.slice(0, virtualRivenSlot ? 7 : 8).filter(slot => slot.mod && !isRivenMod(slot.mod)).length + (currentRiven.enabled ? 1 : 0));
  const loadoutBonuses = $derived.by(() => {
    const bonuses: { source: string; kind: string; value: number; element?: string; chance?: number }[] = [];
    const melee = weaponProfile?.isMelee ?? false;
    const exaltedBlade = ['Exalted Blade', 'Exalted Prime Blade', 'Exalted Umbra Blade'].includes(weaponProfile?.name ?? '');
    if (focusSchool === 'Madurai' && phoenixTalonsUnlocked) bonuses.push({ source: `Madurai · Phoenix Talons Rank ${Number(phoenixTalonsRank) + 1}`, kind: 'phoenixTalonsPct', value: currentPhoenixTalonsBonus });
    if (includeFrameMods) bonuses.push(...styanaxPassiveBonuses(warframe, warframeStatValues?.shield ?? 0));
    if (includeFrameMods && exaltedBlade && warframe.startsWith('Excalibur')) bonuses.push({ source: 'Excalibur passive · Sword damage', kind: 'damagePct', value: 10 });
    const steelChargeAura = equippedAuraSlots.find(slot => slot.mod === 'Steel Charge');
    if (includeAuras && steelChargeAura && melee) bonuses.push({ source: 'Steel Charge', kind: 'damagePct', value: auraPercent(steelChargeAura, 'Melee Damage') });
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
    if (includeAbilities) for (const effect of activeAbilities) {
      if (!effect.active || effect.kind === 'none') continue;
      const base = abilityStrength / 100;
      const sourceType = effect.subsumed ? 'Helminth' : 'native';
      if (effect.kind === 'roar') bonuses.push({ source: `Roar (${sourceType} active)`, kind: 'factionDamagePct', value: (effect.subsumed ? 30 : 50) * base });
      if (effect.kind === 'eclipse') bonuses.push({ source: `Eclipse (${sourceType} active)`, kind: 'multiplicativeDamagePct', value: (effect.subsumed ? 30 : 200) * base });
      if (effect.kind === 'vexArmor') bonuses.push({ source: `Vex Armor (${sourceType} · current Fury stacks)`, kind: 'damagePct', value: Math.min(effect.subsumed ? 137.5 : 275, Math.max(0, Number(effect.stacks))) * base });
      if (effect.kind === 'nourish') bonuses.push({ source: `Nourish (${sourceType} active)`, kind: 'elementalPct', element: 'Viral', value: (effect.subsumed ? 45 : 75) * base });
      if (effect.kind === 'xata') bonuses.push({ source: `Xata's Whisper (${sourceType} active)`, kind: 'extraHitPct', value: 26 * base });
      if (effect.kind === 'warcry' && melee) bonuses.push({ source: `Warcry (${sourceType} active)`, kind: 'fireRatePct', value: (effect.subsumed ? 30 : 50) * base });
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
        else if (effect.kind === 'targetStatusDamagePctPerType' && targetStatusTypes.length) bonuses.push({ source: `${option.name} (${targetStatusTypes.length} target status types)`, kind: 'targetStatusDamagePct', value: value * targetStatusTypes.length });
        else if (effect.kind === 'nonCritDamageProc') bonuses.push({ source, kind: effect.kind, value, chance: effect.chance });
        else if (effect.kind === 'baseCritChanceFlat' || effect.kind === 'critChanceFlat' || effect.kind === 'baseCritDamageFlat' || effect.kind === 'critDamageFlat' || effect.kind === 'baseStatusChanceFlat' || effect.kind === 'statusChanceFlat' || effect.kind === 'multishotFlat' || effect.kind === 'multishotPct' || effect.kind === 'fireRatePct' || effect.kind === 'reloadSpeedPct' || effect.kind === 'headshotDamagePct' || effect.kind === 'damagePct') bonuses.push({ source, kind: effect.kind, value });
      }
    }
    bonuses.push(...emeraldCorrosiveBonuses(shards, includeShards));
    if (includeShards && melee) {
      shards.forEach((shard, index) => {
        if (shard.effect !== 'crimsonMeleeCrit' && shard.effect !== 'violetMeleeCrit') return;
        let value = shard.tauforged ? 37.5 : 25;
        if (shard.effect === 'violetMeleeCrit') {
          value = violetMeleeCritBonus(
            shard.tauforged,
            maxEnergyForScenario({ includeFrameMods, includeShards, includeArcanes }),
          );
        }
        bonuses.push({ source: `Archon Shard ${index + 1}`, kind: 'critDamagePct', value });
      });
    }
    if (currentRiven.enabled) for (const trait of currentRiven.traits) {
      const stat = rivenStats.find(item => item.id === trait.statId);
      const value = Number(trait.value) * (trait.negative ? -1 : 1);
      if (!stat?.supported || !Number.isFinite(value) || value === 0) continue;
      bonuses.push({ source: `Riven · ${stat.name}`, kind: stat.kind, value, ...(stat.element ? { element: stat.element } : {}) });
    }
    return bonuses;
  });
  const initialComboPoints = $derived(includeAuras ? equippedAuraSlots.reduce((sum, slot) => sum + auraComboPoints(slot), 0) : 0);
  const effectiveComboMultiplier = $derived(
    Math.max(Number(heavyComboMultiplier), Math.min(12, Math.floor(initialComboPoints / 20) + 1)),
  );
  const corrosiveProjectionAura = $derived(equippedAuraSlots.find(slot => slot.mod === 'Corrosive Projection'));
  const enemyArmorReductionPct = $derived(includeAuras && corrosiveProjectionAura ? Math.abs(auraPercent(corrosiveProjectionAura, 'Armor')) : 0);
  const totalStats = $derived(result?.case?.weaponStats?.[0] ?? null);
  const firstHit = $derived(result?.simulation?.runs?.[0]?.firstHitDamage ?? 0);
  const firstHitStatusDamage = $derived(result?.simulation?.runs?.[0]?.firstHitStatusDamage ?? 0);
  const selectedDeveloperTraceEntry = $derived(developerTraceEntries[selectedDeveloperTrace] ?? null);
  const selectedDeveloperTraceResponse = $derived(selectedDeveloperTraceEntry?.response ?? null);
  const developerTraceRuns = $derived(selectedDeveloperTraceResponse?.simulation?.runs ?? []);
  const developerTraceText = $derived.by(() => {
    const entry = selectedDeveloperTraceEntry;
    const response = selectedDeveloperTraceResponse;
    if (!entry || !response) return '';
    const run = developerTraceRuns[Math.min(selectedDeveloperTraceRun, Math.max(0, developerTraceRuns.length - 1))] ?? null;
    return JSON.stringify({
      capturedAt: entry.capturedAt,
      call: entry.label,
      request: entry.request,
      engineCase: response.case,
      simulation: {
        model: response.simulation?.model,
        meanDps: response.simulation?.meanDps,
        runCount: developerTraceRuns.length,
        selectedRunIndex: selectedDeveloperTraceRun,
        run,
      },
    }, null, 2);
  });
  const heavyAttackWindUpSpeedPct = $derived.by(() => slots.reduce((total, slot) => {
    if (!slot.mod) return total;
    const mod = mods.find(item => item.name === slot.mod);
    const stats = mod?.rankStats?.[Math.min(slot.rank, (mod.rankStats?.length ?? 1) - 1)] ?? [];
    const line = stats.map(plainGameText).find(stat => /heavy attack wind up speed/i.test(stat));
    const match = line?.match(/([+−-]?[0-9.]+)%\s*Heavy Attack Wind Up Speed/i);
    return total + (match ? Number(match[1].replace('−', '-')) : 0);
  }, 0));
  const heavyAttackEfficiencyPct = $derived.by(() => Math.min(90, slots.reduce((total, slot) => {
    if (!slot.mod) return total;
    const mod = mods.find(item => item.name === slot.mod);
    const stats = mod?.rankStats?.[Math.min(slot.rank, (mod.rankStats?.length ?? 1) - 1)] ?? [];
    const line = stats.map(plainGameText).find(stat => /heavy attack efficiency/i.test(stat));
    const match = line?.match(/([+−-]?[0-9.]+)%\s*Heavy Attack Efficiency/i);
    return total + (match ? Number(match[1].replace('−', '-')) : 0);
  }, 0)));
  const selectedAttack = $derived.by(() => {
    const attack = weaponProfile?.attackModes.find(mode => mode.id === attackMode);
    if (!attack) return null;
    const windUp = attack.isHeavyAttack && !attack.isSlam
      ? Number(attack.windUp ?? 0) / (1 + heavyAttackWindUpSpeedPct / 100)
      : 0;
    return { ...attack, windUp };
  });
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
  const hasConditionOverload = $derived(Boolean(weaponProfile?.isMelee && slots.some(slot => slot.mod === 'Condition Overload')));
  const conditionOverloadPctForReadout = $derived(conditionOverloadModPct());
  const supportedIncarnonEffectKinds = new Set(['baseDamageFlat', 'baseCritChanceFlat', 'critChanceFlat', 'baseCritDamageFlat', 'critDamageFlat', 'baseStatusChanceFlat', 'statusChanceFlat', 'multishotFlat', 'multishotPct', 'fireRatePct', 'reloadSpeedPct', 'headshotDamagePct', 'damagePct', 'targetStatusDamagePctPerType', 'nonCritDamageProc']);
  const shownDamageTypes = $derived(Object.entries(totalStats?.finalDamageTypes ?? {}).map(([kind, amount]) => {
    const scale = Number(totalStats?.moddedBaseDamage ?? 0) / 32;
    const value = Number(amount);
    const quantized = scale > 0 ? Math.sign(value) * Math.floor(Math.abs(value / scale) + 0.5) * scale : value;
    const chargeMultiplier = Number(result?.case?.simulationParams?.slamCapacitorMultiplier ?? 1);
    const ignoresCombo = result?.case?.attackProfile?.exaltedHeavyWavesIgnoreCombo === true;
    const comboMultiplier = ignoresCombo ? 1 : Number(result?.case?.simulationParams?.heavyAttackComboMultiplier ?? 1);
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
    const abilityStrength = Number(attack.appliedAbilityStrength ?? 100) / 100;
    const abilityScaledBase = attackBase * abilityStrength;
    const moddedBase = Number(stats.moddedBaseDamage ?? attackBase);
    const valenceElement = String(attack.valenceElement ?? '');
    const valenceBonusPct = Number(attack.valenceBonusPct ?? 0);
    const valenceBaseDamage = valenceElement ? attackBase * valenceBonusPct / 100 : 0;
    const unmoddedWithValence = abilityScaledBase + valenceBaseDamage * abilityStrength;
    const baseDamageFactor = unmoddedWithValence > 0 ? moddedBase / unmoddedWithValence : 1;
    const charges = Number(params.slamCapacitorCharges ?? 0);
    const chargeBonusPct = charges * Number(weaponProfile?.slamCapacitor?.damageBonusPerCharge ?? 250);
    const chargeFactor = Number(params.slamCapacitorMultiplier ?? 1);
    const combo = Number(params.heavyAttackComboMultiplier ?? 1);
    const attackCombo = attack.exaltedHeavyWavesIgnoreCombo === true ? 1 : combo;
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
    const statusDamageMultiplier = 1 + Number(stats.simulationStatusDamageBonus ?? 0);
    const sentientDamageFactor = faction.trim().toLowerCase() === 'sentient'
      ? 1 + Number(stats.simulationSentientDamageBonus ?? 0)
      : 1;
    const globalFactor = (1 + Number(stats.simulationAdditiveDamageBonus ?? 0)) * (1 + Number(stats.simulationFactionDamageBonus ?? 0)) * sentientDamageFactor * (1 + Number(stats.simulationMultiplicativeDamageBonus ?? 0)) * vulnerabilityMultiplier * Number(target.damageResistance ?? 1);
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
    const electricElementMultiplier = 1 + Number(stats.simulationDotElementDamageBonuses?.Electricity ?? 0);
    const electricProcBase = (moddedBase * attackCombo * slamFactor * effectiveCritFactor * headMultiplier * globalFactor + 1)
      * 0.5
      * (1 + Number(stats.simulationFactionDamageBonus ?? 0))
      * sentientDamageFactor
      * statusDamageMultiplier
      * electricElementMultiplier
      * typeFactor('Electricity');
    const procOver = Math.min(electricProcBase, overguard);
    const procLeftAfterOverguard = electricProcBase - procOver;
    const procShield = Math.min(procLeftAfterOverguard, shields);
    const procHealth = procLeftAfterOverguard - procShield;
    const procHealthDamage = procHealth > 0 && armor > 0
      ? Math.max(1, procHealth * armorFactor)
      : procHealth;
    const predictedProc = procOver + procShield + procHealthDamage;
    return {
      attackBase, abilityStrength, abilityScaledBase, appliedAbilityBaseDamage: Number(attack.appliedAbilityBaseDamage ?? 0), moddedBase, baseDamageFactor, valenceElement, valenceBonusPct, valenceBaseDamage, charges, chargeBonusPct, chargeFactor, combo: attackCombo,
      critTier, critMult, critFactor: effectiveCritFactor, headshot, headMultiplier,
      armor, armorFactor, armorReductionPct, hitTypeRows, predictedHit, electricProcBase, predictedProc, vulnerabilityMultiplier, targetStatusDamageMultiplier,
      hasElectricProc: String(run.forcedStatus ?? '') === 'Electricity' && Number(run.firstHitStatusDamage ?? 0) > 0,
      damageBonusPct: (baseDamageFactor - 1) * 100,
    };
  });

  function chooseMod(index: number, name: string) {
    if (name && (slots.some((slot, slotIndex) => slotIndex !== index && slot.mod === name) || currentWeaponExilus.mod === name)) return;
    const replacedRiven = isRivenMod(slots[index].mod);
    const mod = mods.find(m => m.name === name);
    const rank = isRivenMod(name) ? 8 : mod?.maxRank ?? 0;
    slots[index] = { mod: name, rank, polarity: slots[index].polarity };
    if (isRivenMod(name)) updateRiven({ enabled: true, rank, slotPolarity: slots[index].polarity });
    else if (replacedRiven) updateRiven({ enabled: false });
    saveCurrentWeaponBuild();
    result = null;
  }
  function equipFirstOpenSlot(name: string) {
    if (slots.some(slot => slot.mod === name) || currentWeaponExilus.mod === name) return;
    const mod = mods.find(item => item.name === name);
    if (mod?.isUtility && currentWeaponExilusAdapterInstalled && !currentWeaponExilus.mod) { updateWeaponExilusMod(name); return; }
    const index = slots.slice(0, virtualRivenSlot ? 7 : 8).findIndex(slot => !slot.mod);
    if (index >= 0) chooseMod(index, name);
  }
  function startModDrag(event: DragEvent, name: string, source: ModDragSource | null = null) {
    draggedModName = name;
    draggedModSource = source;
    if (event.dataTransfer) {
      event.dataTransfer.clearData();
      event.dataTransfer.setData('application/x-polaria-mod', name);
      if (source) event.dataTransfer.setData('application/x-polaria-mod-source', JSON.stringify(source));
      event.dataTransfer.setData('text/plain', name);
      event.dataTransfer.effectAllowed = source ? 'move' : 'copy';
    }
  }
  function allowModDrop(event: DragEvent) {
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = draggedModSource ? 'move' : 'copy';
  }
  function droppedModName(event: DragEvent) {
    return event.dataTransfer?.getData('application/x-polaria-mod') || event.dataTransfer?.getData('text/plain') || draggedModName;
  }
  function endModDrag() { draggedModName = ''; draggedModSource = null; }
  function modDragSource(event: DragEvent) {
    const encoded = event.dataTransfer?.getData('application/x-polaria-mod-source');
    if (encoded) {
      try { return JSON.parse(encoded) as ModDragSource; } catch { /* use in-memory source below */ }
    }
    return draggedModSource;
  }
  function setParazonMod(index: number, name: string) {
    if (name && (parazonSlots.some((slot, slotIndex) => slotIndex !== index && slot.mod === name) || !parazonMods.some(mod => mod.name === name))) return;
    const mod = parazonMods.find(item => item.name === name);
    parazonSlots[index] = { ...parazonSlots[index], mod: mod?.name ?? '', rank: mod?.maxRank ?? 0 };
    parazonSlots = [...parazonSlots];
    if (!parazonSlots.some(slot => slot.mod === 'Power Drain')) powerDrainReady = false;
    result = null;
  }
  function clearParazonMod(index: number) {
    parazonSlots[index] = { ...parazonSlots[index], mod: '', rank: 0 };
    parazonSlots = [...parazonSlots];
    if (!parazonSlots.some(slot => slot.mod === 'Power Drain')) powerDrainReady = false;
    result = null;
  }
  function dropParazonMod(event: DragEvent, index: number) {
    allowModDrop(event);
    const name = droppedModName(event);
    const source = modDragSource(event);
    if (name && source?.area === 'parazon' && source.index !== index && parazonSlots[source.index]?.mod === name) {
      const from = parazonSlots[source.index];
      const to = parazonSlots[index];
      parazonSlots[source.index] = { ...from, mod: to.mod, rank: to.rank };
      parazonSlots[index] = { ...to, mod: from.mod, rank: from.rank };
      parazonSlots = [...parazonSlots];
      if (!parazonSlots.some(slot => slot.mod === 'Power Drain')) powerDrainReady = false;
      result = null;
    } else if (name) setParazonMod(index, name);
    endModDrag();
  }
  function equipFirstParazonSlot(name: string) {
    if (parazonSlots.some(slot => slot.mod === name)) return;
    const index = parazonSlots.findIndex(slot => !slot.mod);
    if (index >= 0) setParazonMod(index, name);
  }
  function dropMod(event: DragEvent, index: number) {
    allowModDrop(event);
    const name = droppedModName(event);
    const source = modDragSource(event);
    if (name && source?.area === 'weapon') {
      if (source.index !== index && slots[source.index]?.mod === name) {
        const from = slots[source.index];
        const to = slots[index];
        slots[source.index] = { ...from, mod: to.mod, rank: to.rank };
        slots[index] = { ...to, mod: from.mod, rank: from.rank };
        if (isRivenMod(from.mod)) updateRiven({ slotPolarity: slots[index].polarity, rank: from.rank });
        if (isRivenMod(to.mod)) updateRiven({ slotPolarity: slots[source.index].polarity, rank: to.rank });
        saveCurrentWeaponBuild();
        result = null;
      }
    } else if (name) chooseMod(index, name);
    endModDrag();
  }
  function slotDropFeedback(slot: Slot) {
    const mod = mods.find(item => item.name === draggedModName);
    if (!mod || !slot.polarity || !mod.polarity) return 'neutral';
    return slot.polarity === mod.polarity ? 'match' : 'mismatch';
  }
  function frameSlotDropFeedback(slot: Slot) {
    const mod = warframeMods.find(item => item.name === draggedModName);
    if (!mod || !slot.polarity || !mod.polarity) return 'neutral';
    return slot.polarity === mod.polarity ? 'match' : 'mismatch';
  }
  function dropWeaponExilusMod(event: DragEvent) {
    allowModDrop(event);
    const name = droppedModName(event);
    if (currentWeaponExilusAdapterInstalled && weaponExilusMods.some(mod => mod.name === name)) updateWeaponExilusMod(name);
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
  function conditionOverloadModPct(slot = slots.find(item => item.mod === 'Condition Overload')) {
    if (!slot) return 0;
    const mod = mods.find(item => item.name === 'Condition Overload');
    const stats = mod?.rankStats?.[Math.min(slot.rank, (mod.rankStats?.length ?? 1) - 1)] ?? [];
    const text = stats.map(plainGameText).find(stat => /(?:melee )?damage per status type affecting the target/i.test(stat));
    const match = text?.match(/([+−-]?[0-9.]+)%\s+(?:Melee )?Damage per Status Type affecting the target/i);
    return match ? Number(match[1].replace('−', '-')) : 0;
  }
  function frameModStat(slot: Slot, statName: string) {
    const mod = warframeMods.find(item => item.name === slot.mod);
    const text = mod?.rankStats?.[Math.min(slot.rank, (mod.rankStats?.length ?? 1) - 1)] ?? [];
    const escaped = statName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const match = text.map(line => line.replace(/<[^>]*>/g, '').replaceAll('−', '-').match(new RegExp(`([+-]?[0-9.]+)%\\s*${escaped}`, 'i'))).find(Boolean);
    return match ? Number(match[1]) * umbralSetMultiplier(slot.mod) : 0;
  }
  function frameModDisplayStats(mod: ModChoice, rank: number, projectEquip = false) {
    const rawStats = mod.rankStats[Math.min(Math.max(0, rank), mod.rankStats.length - 1)] ?? [];
    const equippedNames = warframeSlots.filter(slot => slot.mod).map(slot => slot.mod);
    const count = equippedNames.filter(name => ['Umbral Intensify', 'Umbral Vitality', 'Umbral Fiber'].includes(name)).length
      + (projectEquip && !equippedNames.includes(mod.name) && !isFrameModEquipped(mod.name)
        && ['Umbral Intensify', 'Umbral Vitality', 'Umbral Fiber'].includes(mod.name) ? 1 : 0);
    return umbralSetDisplayStats(mod.name, rawStats, count);
  }
  function frameStatModPercent(terms: string[]) {
    const slots = [...warframeSlots, warframeExilus];
    // Stat modifiers place the stat label immediately after the percentage;
    // requiring that avoids mistaking text like "Health pickups give +110% Energy" for Health.
    const patterns = terms.map(term => new RegExp(`([+-]?[0-9.]+)%\\s*${term}`, 'i'));
    const modBonus = (slot: Slot, catalog: ModChoice[]) => {
      const mod = catalog.find(item => item.name === slot.mod);
      const lines = mod?.rankStats?.[Math.min(slot.rank, (mod.rankStats?.length ?? 1) - 1)] ?? [];
      const baseBonus = lines.reduce((total, raw) => {
        const line = raw.replace(/<[^>]*>/g, '').replaceAll('−', '-');
        const match = patterns.map(pattern => line.match(pattern)).find(Boolean);
        return total + (match ? Number(match[1]) : 0);
      }, 0);
      return baseBonus * umbralSetMultiplier(slot.mod);
    };
    return slots.reduce((sum, slot) => sum + modBonus(slot, normalFrameMods), 0)
      + equippedAuraSlots.reduce((sum, slot) => sum + modBonus(slot, auraMods), 0);
  }
  function frameModAffectsStat(mod: ModChoice, stat: string) {
    const terms: Record<string, RegExp> = {
      Health: /\bhealth\b/i,
      Shield: /\b(?:shield|shields)\b/i,
      Armor: /\barmor\b/i,
      Energy: /\benergy\b/i,
      'Sprint Speed': /\bsprint speed\b/i,
      Duration: /\bability duration\b/i,
      Efficiency: /\bability efficiency\b/i,
      Range: /\bability range\b/i,
      Strength: /\bability strength\b/i,
    };
    const term = terms[stat];
    return Boolean(term && mod.rankStats.some(rank => rank.some(line => term.test(line.replace(/<[^>]*>/g, '')))));
  }
  function frameStatFromSearch(query: string) {
    const normalized = query.trim().toLowerCase().replace(/[^a-z]+/g, ' ');
    const aliases: Record<string, string> = {
      health: 'Health', 'max health': 'Health', 'maximum health': 'Health',
      shield: 'Shield', shields: 'Shield', 'shield capacity': 'Shield',
      armor: 'Armor', armour: 'Armor', energy: 'Energy', 'maximum energy': 'Energy',
      'sprint speed': 'Sprint Speed', duration: 'Duration', 'ability duration': 'Duration',
      efficiency: 'Efficiency', 'ability efficiency': 'Efficiency', range: 'Range', 'ability range': 'Range',
      strength: 'Strength', 'ability strength': 'Strength',
    };
    return aliases[normalized] ?? '';
  }
  function filterFrameModsByStat(stat: string) {
    frameSearch = frameSearchStat === stat ? '' : stat;
  }
  function augmentElement(name: string) {
    return ({ 'Shock Trooper': 'Electricity', 'Venom Dose': 'Corrosive', 'Smite Infusion': 'Radiation', 'Freeze Force': 'Cold', 'Fireball Frenzy': 'Heat' } as Record<string, string>)[name] ?? '';
  }
  function abilityEffectKind(name: string) {
    const key = name.toLowerCase().replace(/[^a-z]/g, '');
    return ({ roar: 'roar', eclipse: 'eclipse', vexarmor: 'vexArmor', nourish: 'nourish', xataswhisper: 'xata', warcry: 'warcry', molecularprime: 'molecularPrime' } as Record<string, string>)[key] ?? 'none';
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
  function abilityForTile(effect: ActiveAbility, index: number) {
    const nativeAbility = baseAbilitySlots[index];
    if (!effect.subsumed || !data) return nativeAbility;
    const name = helminthChoices.find(choice => choice.kind === effect.kind)?.name.toLowerCase();
    return name ? Object.values(data.warframeAbilities).flat().find(ability => ability.abilityName.toLowerCase() === name) ?? nativeAbility : nativeAbility;
  }
  function abilityIconUrl(ability?: WarframeAbility) {
    if (!ability) return '';
    const icons = abilityIcons as { byUniqueName: Record<string, string>; byAbilityName: Record<string, string> };
    const localIcon = icons.byUniqueName[ability.abilityUniqueName]
      ?? icons.byAbilityName[ability.abilityName.toLowerCase()];
    return localIcon ? `/ability-icons/${localIcon}` : '';
  }
  function abilityScalingRows(ability: WarframeAbility | undefined, infused: boolean) {
    if (!ability?.wikiScaling || !warframeStatValues) return [];
    const options = {
      infused,
      activeAugmentNames: Object.entries(activeWarframeAugments).filter(([, active]) => active).map(([name]) => name),
    };
    const currentRows = calculateAbilityOutputs(ability.wikiScaling, warframeStatValues, options);
    const baselineRows = calculateAbilityOutputs(ability.wikiScaling, {
      strength: 100,
      duration: 100,
      range: 100,
      efficiency: 100,
    }, options);
    const baselineByLabel = new Map(baselineRows.map(row => [row.label, row.numericValue]));
    return currentRows.map(row => {
      const baseline = baselineByLabel.get(row.label);
      const delta = baseline === undefined ? 0 : row.numericValue - baseline;
      const changed = Math.abs(delta) > 0.0001;
      const lowerIsBetter = /\b(cost|drain|cooldown|delay)\b/i.test(row.label);
      return {
        ...row,
        changed,
        favorable: changed && (lowerIsBetter ? delta < 0 : delta > 0),
      };
    });
  }
  function showAbilityTooltip(event: PointerEvent | FocusEvent) {
    const tile = event.currentTarget as HTMLElement;
    const tooltip = tile.querySelector<HTMLElement>('.ability-tooltip');
    if (!tooltip) return;
    if (!tooltip.matches(':popover-open')) tooltip.showPopover();
    requestAnimationFrame(() => {
      const anchor = tile.getBoundingClientRect();
      const card = tooltip.getBoundingClientRect();
      const scale = isScaledAppScreen ? interfaceScale : 1;
      let left = anchor.left + (anchor.width - card.width) / 2;
      left = Math.max(8, Math.min(left, window.innerWidth - card.width - 8));
      const top = Math.max(8, anchor.top - card.height - 8);
      // The loadout canvas uses CSS zoom; convert viewport pixels back to
      // canvas coordinates before positioning the top-layer popover.
      tooltip.style.left = `${left / scale}px`;
      tooltip.style.top = `${top / scale}px`;
    });
  }
  function hideAbilityTooltip(event: PointerEvent | FocusEvent) {
    const tooltip = (event.currentTarget as HTMLElement).querySelector<HTMLElement>('.ability-tooltip');
    if (tooltip?.matches(':popover-open')) tooltip.hidePopover();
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
    saveCurrentWarframeBuild();
    result = null;
  }
  function compatibleWithWarframe(mod: ModChoice) {
    const compatibility = (mod.compatibility ?? '').toLowerCase();
    const equipped = warframe.toLowerCase().replace(/ (prime|umbra)$/i, '');
    if (!compatibility || compatibility === 'warframe' || compatibility === equipped) return true;

    // Warframe augment cards are tagged for their original frame in Public Export,
    // but Helminth allows them on any frame that has the augmented ability equipped.
    const augmentAbility = mod.rankStats.flat().map(line => line.match(/^(.+?)\s+Augment:/i)?.[1]).find(Boolean);
    if (!augmentAbility) return false;
    const requiredAbility = augmentAbility.trim().toLowerCase();
    return baseAbilitySlots.some(ability => ability.abilityName.toLowerCase() === requiredAbility)
      || activeAbilities.some((effect, index) => {
        const ability = abilityForTile(effect, index);
        return ability?.abilityName.toLowerCase() === requiredAbility;
      });
  }
  function auraPercent(slot: Slot, term: string) {
    const mod = auraMods.find(item => item.name === slot.mod);
    const text = mod?.rankStats?.[Math.min(slot.rank, (mod.rankStats?.length ?? 1) - 1)] ?? [];
    const escaped = term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const match = text.map(line => line.match(new RegExp(`([+-]?[0-9.]+)%[^\\n]*${escaped}`, 'i'))).find(Boolean);
    return match ? Number(match[1]) : 0;
  }
  function auraComboPoints(slot: Slot) {
    const mod = auraMods.find(item => item.name === slot.mod);
    const text = mod?.rankStats?.[Math.min(slot.rank, (mod.rankStats?.length ?? 1) - 1)]?.join(' ') ?? '';
    if (slot.mod !== 'Ready Steel') return 0;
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
    if (name && (warframeSlots.some((slot, slotIndex) => slotIndex !== index && slot.mod === name) || warframeExilus.mod === name || auraSlot.mod === name || auraSlot2.mod === name)) return;
    const mod = normalFrameMods.find(item => item.name === name);
    if (name && !mod) return;
    warframeSlots[index] = { ...warframeSlots[index], mod: name, rank: mod?.maxRank ?? 0 };
    saveCurrentWarframeBuild();
    result = null;
  }
  function setExilusMod(name: string) {
    if (name && (warframeSlots.some(slot => slot.mod === name) || auraSlot.mod === name || auraSlot2.mod === name)) return;
    const mod = exilusMods.find(item => item.name === name);
    if (name && !mod) return;
    warframeExilus = { ...warframeExilus, mod: name, rank: mod?.maxRank ?? 0 };
    saveCurrentWarframeBuild();
    result = null;
  }
  function setAuraMod(name: string, index = 0) {
    if (index === 1 && !jadeHasSecondAura) return;
    const otherAura = index === 0 ? auraSlot2 : auraSlot;
    if (name && (warframeSlots.some(slot => slot.mod === name) || warframeExilus.mod === name || otherAura.mod === name)) return;
    const mod = auraMods.find(item => item.name === name);
    if (name && !mod) return;
    const updated = { ...(index === 0 ? auraSlot : auraSlot2), mod: name, rank: mod?.maxRank ?? 0 };
    if (index === 0) auraSlot = updated; else auraSlot2 = updated;
    saveCurrentWarframeBuild();
    result = null;
  }
  function setAuraPolarity(index: number, polarity: string) {
    if (index === 0) auraSlot = { ...auraSlot, polarity };
    else auraSlot2 = { ...auraSlot2, polarity };
    saveCurrentWarframeBuild();
    result = null;
  }
  function setAuraRank(index: number, value: number) {
    const slot = index === 0 ? auraSlot : auraSlot2;
    const mod = auraMods.find(item => item.name === slot.mod);
    const updated = { ...slot, rank: Math.max(0, Math.min(mod?.maxRank ?? 0, Number(value) || 0)) };
    if (index === 0) auraSlot = updated; else auraSlot2 = updated;
    saveCurrentWarframeBuild();
    result = null;
  }
  function isFrameModEquipped(name: string) {
    return warframeSlots.some(slot => slot.mod === name) || warframeExilus.mod === name || auraSlot.mod === name || auraSlot2.mod === name;
  }
  function equipFrameMod(name: string) {
    if (isFrameModEquipped(name)) return;
    const mod = framePickerMods.find(item => item.name === name);
    if (!mod) return;
    if (mod.kind === 'AURA') { setAuraMod(name, jadeHasSecondAura && !auraSlot.mod ? 0 : jadeHasSecondAura && !auraSlot2.mod ? 1 : 0); return; }
    if (mod.isUtility) { setExilusMod(name); return; }
    const index = warframeSlots.findIndex(slot => !slot.mod);
    if (index >= 0) setWarframeMod(index, name);
  }
  function dropFrameMod(event: DragEvent, slot: 'aura' | 'aura2' | 'exilus' | number) {
    allowModDrop(event);
    const name = droppedModName(event);
    const source = modDragSource(event);
    if (source?.area === 'warframe' && typeof slot === 'number' && source.index !== slot && warframeSlots[source.index]?.mod === name) {
      const from = warframeSlots[source.index];
      const to = warframeSlots[slot];
      warframeSlots[source.index] = { ...from, mod: to.mod, rank: to.rank };
      warframeSlots[slot] = { ...to, mod: from.mod, rank: from.rank };
      saveCurrentWarframeBuild();
      result = null;
      endModDrag();
      return;
    }
    if (name === draggedModName || framePickerMods.some(mod => mod.name === name)) {
      if (slot === 'aura') setAuraMod(name);
      else if (slot === 'aura2') setAuraMod(name, 1);
      else if (slot === 'exilus') setExilusMod(name);
      else setWarframeMod(slot, name);
    }
    endModDrag();
  }
  function saveCurrentWarframeBuild() {
    warframeBuilds = { ...warframeBuilds, [warframe]: { slots: warframeSlots.map(slot => ({ ...slot })), exilus: { ...warframeExilus }, aura: { ...auraSlot }, aura2: { ...auraSlot2 }, abilities: activeAbilities.map(effect => ({ ...effect })) } };
  }
  function changeWarframe(name: string) {
    saveCurrentWarframeBuild();
    targetPrimed = false;
    warframe = name;
    const saved = warframeBuilds[name];
    warframeSlots = saved?.slots.map(slot => ({ ...slot })) ?? Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' }));
    warframeExilus = saved ? { ...saved.exilus } : { mod: '', rank: 0, polarity: '' };
    auraSlot = saved ? { ...saved.aura } : { mod: '', rank: 0, polarity: '' };
    auraSlot2 = saved?.aura2 ? { ...saved.aura2 } : { mod: '', rank: 0, polarity: '' };
    activeAbilities = saved?.abilities.map(effect => ({ ...effect })) ?? createAbilitySlots(name);
    result = null;
  }
  async function chooseSimulationWeapon(choice: string) {
    saveCurrentWeaponBuild();
    const exalted = choice.startsWith('exalted:')
      ? exaltedWeaponOptions.find(option => option.name === choice.slice('exalted:'.length))
      : null;
    if (exalted) {
      selectedWeaponSlot = exalted.weaponSlot;
      weapon = exalted.name;
    } else if (choice === 'primary' || choice === 'secondary' || choice === 'melee') {
      selectedWeaponSlot = choice;
      weapon = loadoutWeapons[choice];
    } else {
      return;
    }
    result = null;
    try { await loadMods(weapon); }
    catch (e) { error = String(e); mods = []; }
  }
  function removeMod(index: number) { const wasRiven = isRivenMod(slots[index].mod); slots[index] = { ...slots[index], mod: '', rank: 0 }; if (wasRiven) updateRiven({ enabled: false }); saveCurrentWeaponBuild(); result = null; }
  function setRank(index: number, value: string) {
    const parsed = Number(value);
    slots[index] = { ...slots[index], rank: Math.min(maxWeaponModRank(slots[index].mod), Math.max(0, Number.isFinite(parsed) ? Math.trunc(parsed) : 0)) };
    if (isRivenMod(slots[index].mod)) updateRiven({ rank: slots[index].rank });
    saveCurrentWeaponBuild();
    result = null;
  }
  function maxWeaponModRank(name: string) {
    return isRivenMod(name) ? 8 : mods.find(mod => mod.name === name)?.maxRank ?? 0;
  }
  function weaponModDisplayStats(mod: ModChoice, rank: number) {
    const rawStats = mod.rankStats[Math.min(Math.max(0, rank), mod.rankStats.length - 1)] ?? [];
    return sacrificialSetDisplayStats(mod.name, rawStats, weaponSacrificialSetMultiplier);
  }
  function saveCurrentWeaponBuild() {
    weaponBuilds = { ...weaponBuilds, [weapon]: slots.map(slot => ({ ...slot })) };
    weaponRanks = { ...weaponRanks, [weapon]: Number(weaponRank) };
    weaponCatalysts = { ...weaponCatalysts, [weapon]: catalyst };
  }
  function updateWeaponExilus(patch: Partial<Slot>) {
    const next = { ...currentWeaponExilus, ...patch };
    weaponExilusBuilds = { ...weaponExilusBuilds, [weapon]: next };
    result = null;
  }
  function updateWeaponExilusMod(name: string) {
    const mod = weaponExilusMods.find(item => item.name === name);
    if (name && (!mod || slots.some(slot => slot.mod === name))) return;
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
  function openWeaponArcanePicker() {
    arcanePreviewName = compatibleWeaponArcanes.some(item => item.name === currentWeaponArcane.name) ? currentWeaponArcane.name : (compatibleWeaponArcanes[0]?.name ?? '');
    arcanePickerOpen = true;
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
    const request = ++weaponLoadGeneration;
    let loaded: [ModChoice[], WeaponProfile];
    try {
      loaded = await Promise.all([
        invoke<ModChoice[]>('mods_for_weapon', { weapon: forWeapon }),
        invoke<WeaponProfile>('weapon_profile', { weapon: forWeapon }),
      ]);
    } catch (e) {
      // Ignore failures from requests superseded by a more recent selection.
      if (request !== weaponLoadGeneration || forWeapon !== weapon) return;
      throw e;
    }
    if (request !== weaponLoadGeneration || forWeapon !== weapon) return;
    const [weaponMods, profile] = loaded;
    mods = weaponMods;
    weaponProfile = profile;
    weaponRank = weaponRanks[forWeapon] ?? 30;
    catalyst = profile.weaponClass === 'Exalted Weapon' ? true : (weaponCatalysts[forWeapon] ?? true);
    if (profile.weaponClass === 'Exalted Weapon') weaponCatalysts = { ...weaponCatalysts, [forWeapon]: true };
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
    const seenMods = new Set<string>();
    slots = saved.slice(0, 8).map(slot => {
      const compatible = mods.find(mod => mod.name === slot.mod);
      if (!compatible || seenMods.has(slot.mod)) return { ...slot, mod: '', rank: 0 };
      seenMods.add(slot.mod);
      return { ...slot, rank: Math.min(compatible.maxRank, Math.max(0, Number(slot.rank) || 0)) };
    });
    while (slots.length < 8) slots.push({ mod: '', rank: 0, polarity: '' });
    weaponBuilds = { ...weaponBuilds, [forWeapon]: slots.map(slot => ({ ...slot })) };
    result = null;
  }
  function saveCompanionBuild() {
    if (companion) companionBuilds = { ...companionBuilds, [companion]: { slots: companionSlots.map(slot => ({ ...slot })), ...(companionIsVulpaphyla ? { genetics: { mutagens: [...companionGenetics.mutagens], antigens: [...companionGenetics.antigens] } } : {}) } };
  }
  function toggleCompanionGene(kind: keyof CompanionGenetics, name: string, checked: boolean) {
    const values = new Set(companionGenetics[kind]);
    if (checked) values.add(name); else values.delete(name);
    companionGenetics = { ...companionGenetics, [kind]: [...values] };
    saveCompanionBuild();
  }
  function saveCompanionClawBuild() {
    if (companion && companionWeaponName) companionWeaponBuilds = { ...companionWeaponBuilds, [companionWeaponBuildKey]: { slots: companionClawSlots.map(slot => ({ ...slot })), stance: companionHasClaws ? companionClawStance : '' } };
  }
  async function loadCompanion(name: string) {
    if (!name) {
      companionProfile = null; companionMods = []; companionClawMods = []; companionWeaponMods = []; companionWeaponProfile = null; companionWeaponName = ''; companionGenetics = { mutagens: [], antigens: [] };
      companionSlots = Array.from({ length: 10 }, () => ({ mod: '', rank: 0, polarity: '' }));
      companionClawSlots = Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' })); companionClawStance = '';
      return;
    }
    const [profile, petMods, clawMods] = await Promise.all([
      invoke<Record<string, any>>('companion_profile', { companion: name }),
      invoke<ModChoice[]>('mods_for_companion', { companion: name, claws: false }),
      invoke<ModChoice[]>('mods_for_companion', { companion: name, claws: true }),
    ]);
    if (name !== companion) return;
    companionProfile = profile; companionMods = petMods; companionClawMods = clawMods;
    companionSlots = companionBuilds[name]?.slots.map(slot => ({ ...slot })) ?? Array.from({ length: 10 }, () => ({ mod: '', rank: 0, polarity: '' }));
    const savedGenetics = companionBuilds[name]?.genetics;
    companionGenetics = {
      mutagens: (savedGenetics?.mutagens ?? []).filter(value => VULPAPHYLA_MUTAGENS.some(item => item.name === value)),
      antigens: (savedGenetics?.antigens ?? []).filter(value => VULPAPHYLA_ANTIGENS.some(item => item.name === value)),
    };
    const savedWeapon = companionWeaponSelections[name] ?? (profile.productCategory === 'KubrowPets' || /venari/i.test(name) ? 'Claws' : '');
    companionWeaponName = savedWeapon;
    const hasClaws = profile.productCategory === 'KubrowPets' || /venari/i.test(name);
    const isRobotic = profile.productCategory === 'Sentinels' || /\bmoa\b/i.test(name);
    if (companionView === 'weapon' && (!hasClaws && (!isRobotic || !savedWeapon))) {
      companionView = 'companion';
      if (activeScreen === 'companionWeapon') activeScreen = 'companion';
    }
    await loadCompanionWeapon(name, savedWeapon, clawMods);
  }
  async function loadCompanionWeapon(companionName: string, weaponName: string, claws = companionClawMods) {
    if (!weaponName) { companionWeaponProfile = null; companionWeaponMods = []; companionClawSlots = Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' })); companionClawStance = ''; return; }
    let profile: WeaponProfile | null = null; let options = claws;
    if (weaponName !== 'Claws') {
      const loaded = await Promise.all([
        invoke<ModChoice[]>('mods_for_weapon', { weapon: weaponName }),
        invoke<WeaponProfile>('weapon_profile', { weapon: weaponName }),
      ]);
      if (companionName !== companion || companionWeaponName !== weaponName) return;
      options = loaded[0]; profile = loaded[1];
    }
    if (companionName !== companion || companionWeaponName !== weaponName) return;
    companionWeaponProfile = profile; companionWeaponMods = options;
    const saved = companionWeaponBuilds[`${companionName}::${weaponName}`];
    const seen = new Set<string>();
    companionClawSlots = (saved?.slots ?? Array.from({ length: 8 }, () => ({ mod: '', rank: 0, polarity: '' }))).map(slot => {
      const mod = options.find(item => item.name === slot.mod);
      if (!mod || seen.has(slot.mod)) return { ...slot, mod: '', rank: 0 };
      seen.add(slot.mod); return { ...slot, rank: Math.min(mod.maxRank, slot.rank) };
    });
    companionClawStance = weaponName === 'Claws' ? saved?.stance ?? '' : '';
  }
  async function selectCompanionWeapon(name: string) {
    saveCompanionClawBuild();
    companionWeaponName = name;
    companionWeaponSelections = { ...companionWeaponSelections, [companion]: name };
    await loadCompanionWeapon(companion, name);
  }
  async function selectCompanion(name: string) {
    saveCompanionBuild(); saveCompanionClawBuild();
    companion = name; result = null; search = '';
    await loadCompanion(name);
    if (!name) { companionView = 'companion'; activeScreen = 'companion'; }
  }
  function equipCompanionMod(index: number, name: string) {
    const isWeaponView = companionView === 'weapon';
    const target = isWeaponView ? companionClawSlots : companionSlots;
    const available = isWeaponView ? companionWeaponMods : companionMods;
    if (target.some((slot, i) => i !== index && slot.mod === name)) return;
    const item = available.find(mod => mod.name === name);
    target[index] = { ...target[index], mod: name, rank: item?.maxRank ?? 0 };
    if (isWeaponView) saveCompanionClawBuild(); else saveCompanionBuild();
  }
  function clearCompanionMod(index: number) {
    const target = companionView === 'weapon' ? companionClawSlots : companionSlots;
    target[index] = { ...target[index], mod: '', rank: 0 };
    if (companionView === 'weapon') saveCompanionClawBuild(); else saveCompanionBuild();
  }
  function dropCompanionMod(event: DragEvent, index: number) {
    allowModDrop(event);
    const name = droppedModName(event); const source = modDragSource(event);
    const target = companionView === 'weapon' ? companionClawSlots : companionSlots;
    const area = companionView === 'weapon' ? 'companionClaws' : 'companion';
    if (source?.area === area && source.index !== index && target[source.index]?.mod === name) {
      const from = target[source.index]; const to = target[index];
      target[source.index] = { ...from, mod: to.mod, rank: to.rank }; target[index] = { ...to, mod: from.mod, rank: from.rank };
      if (companionView === 'weapon') saveCompanionClawBuild(); else saveCompanionBuild();
    } else if (name) equipCompanionMod(index, name);
    endModDrag();
  }
  function companionDropFeedback(slot: Slot) {
    const available = companionView === 'weapon' ? companionWeaponMods : companionMods;
    const mod = available.find(item => item.name === draggedModName);
    if (!mod || !slot.polarity || !mod.polarity) return 'neutral';
    return slot.polarity === mod.polarity ? 'match' : 'mismatch';
  }
  const companionModChoices = $derived(companionView === 'weapon' ? companionWeaponMods : companionMods);
  const companionStances = $derived(companionClawMods.filter(mod => mod.kind === 'STANCE'));
  const visibleCompanionMods = $derived(companionModChoices.filter(mod => !search || mod.name.toLowerCase().includes(search.toLowerCase())));
  const companionStatValues = $derived.by(() => {
    if (!companionProfile) return null;
    const bases = {
      health: Number(companionProfile.health ?? 0),
      shield: Number(companionProfile.shield ?? 0),
      armor: Number(companionProfile.armor ?? 0),
    };
    const linkedFrameStats = warframeStatValues ?? { health: 0, shield: 0, armor: 0 };
    const totals = { ...bases };
    let recoveryTime = Number(companionProfile.recoveryTime ?? 60);
    for (const slot of companionSlots) {
      const mod = companionMods.find(item => item.name === slot.mod);
      const lines = mod?.rankStats[Math.min(mod.maxRank, Math.max(0, Number(slot.rank) || 0))] ?? [];
      for (const line of lines) {
        const stat = line.toLowerCase();
        for (const key of ['health', 'shield', 'armor'] as const) {
          const label = key === 'shield' ? 'Shield(?: Capacity)?' : key;
          const linked = line.match(new RegExp(`(?:increase|max)\\s+${label}\\s+(?:by\\s+)?\\+?([\\d.]+)%\\s+of\\s+Warframe(?:'s)?\\s+Max\\s+${label}`, 'i'));
          const direct = line.match(new RegExp(`\\+([\\d.]+)%\\s+(?:Maximum\\s+)?${label}(?:\\b|$)`, 'i'));
          if (linked) totals[key] += Number(linked[1]) / 100 * Number(linkedFrameStats[key] ?? 0);
          if (direct && !stat.includes("of warframe")) totals[key] += bases[key] * Number(direct[1]) / 100;
        }
        const recoveryChange = line.match(/(-[\d.]+)s\s+(?:Companion\s+)?Recovery Time/i);
        const recoveryReduction = line.match(/recovery time reduced by ([\d.]+)s/i);
        if (recoveryChange) recoveryTime += Number(recoveryChange[1]);
        else if (recoveryReduction) recoveryTime -= Number(recoveryReduction[1]);
      }
    }
    return { health: Math.round(totals.health), shield: Math.round(totals.shield), armor: Math.round(totals.armor), recoveryTime: Math.max(0, recoveryTime) };
  });
  const companionGeneticResistances = $derived.by(() => {
    const totals = new Map<string, number>();
    for (const name of companionGenetics.mutagens) {
      const mutagen = VULPAPHYLA_MUTAGENS.find(item => item.name === name);
      for (const damage of mutagen?.resistances ?? []) totals.set(damage, (totals.get(damage) ?? 0) + VULPAPHYLA_RESISTANCE_PERCENT);
    }
    return [...totals].map(([damage, percent]) => ({ damage, percent: Math.min(percent, VULPAPHYLA_DUPLICATE_RESISTANCE_PERCENT) }));
  });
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
  function setTargetStatusType(status: string, active: boolean) {
    const hadResult = Boolean(result);
    let next = active
      ? [...new Set([...targetStatusTypes, status])]
      : targetStatusTypes.filter(item => item !== status);
    if (status === 'Lifted' && active) next = next.filter(item => item !== 'Knockdown');
    if (status === 'Knockdown' && active) next = next.filter(item => item !== 'Lifted');
    targetStatusTypes = next;
    updateIncarnonConfig({ statusTypes: next });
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
  async function editExaltedWeapon(option: ExaltedWeaponOption) {
    error = '';
    saveCurrentWeaponBuild();
    selectedWeaponSlot = option.weaponSlot;
    weapon = option.name;
    weaponPickerOpen = false;
    weaponPickerSearch = '';
    activeScreen = 'exalted';
    try { await loadMods(weapon); }
    catch (e) { error = String(e); mods = []; }
  }
  async function chooseWeaponFromPicker(value: string) {
    weaponPickerOpen = false;
    weaponPickerSearch = '';
    await setLoadoutWeapon(selectedWeaponSlot, value);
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
      version: 1, weapon, selectedWeaponSlot, loadoutWeapons, weaponBuilds, weaponRanks, weaponCatalysts, weaponModes,
      weaponExilusBuilds, weaponExilusAdapters, weaponArcaneConfigs,
      incarnonConfigs, adversaryWeaponConfigs, slamCharges, heavyComboMultiplier,
      warframe, warframeBuilds, warframeSlots, warframeExilus, warframeRank, warframeForma,
      auraSlot, auraSlot2, activeAbilities, activeWarframeAugments, companion, companionView, companionBuilds, companionWeaponBuilds, companionWeaponSelections, focusSchool, slingStrengthRank, slingStrengthUnlocked, slingStrengthActive, phoenixTalonsRank, phoenixTalonsUnlocked, parazon, parazonSlots, powerDrainReady,
      shards, frameArcanes, enemy, level, steelPath,
      targetPrimed, targetStatusTypes, hitZone, critMode, simulationSeconds, headMultiplier, slots, rivenBuilds,
      targetSequenceCount,
      weaponRank, masteryRank, catalyst, includeFrameMods, includeAbilities, includeAuras,
      includeShards, includeArcanes, includeCompanionEffects, growingPowerActive,
    }));
  }
  function isPlainRecord(value: unknown): value is Record<string, any> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
  }
  function isSavedSlot(value: unknown): value is Slot {
    return isPlainRecord(value)
      && typeof value.mod === 'string'
      && typeof value.polarity === 'string'
      && Number.isInteger(value.rank)
      && value.rank >= 0;
  }
  function isSavedSlotList(value: unknown, length: number): value is Slot[] {
    return Array.isArray(value) && value.length === length && value.every(isSavedSlot);
  }
  function validateLoadoutSnapshot(value: unknown): Record<string, any> {
    if (!isPlainRecord(value) || value.version !== 1) throw new Error('This saved loadout version or format is not supported.');
    const build = { ...value };
    const savedFrame = isPlainRecord(build.warframeBuilds) && typeof build.warframe === 'string'
      ? build.warframeBuilds[build.warframe]
      : null;
    const defaults: Record<string, unknown> = {
      weaponRanks: {}, weaponCatalysts: {}, weaponModes: {}, weaponExilusBuilds: {}, weaponExilusAdapters: {}, weaponArcaneConfigs: {},
      incarnonConfigs: {}, adversaryWeaponConfigs: {}, activeWarframeAugments: {}, rivenBuilds: {},
      slamCharges: 0, heavyComboMultiplier: 1, auraSlot2: isPlainRecord(savedFrame) ? savedFrame.aura2 ?? { mod: '', rank: 0, polarity: '' } : { mod: '', rank: 0, polarity: '' },
      activeAbilities: isPlainRecord(savedFrame) && Array.isArray(savedFrame.abilities) ? savedFrame.abilities : createAbilitySlots(String(build.warframe ?? '')),
      shards: [], frameArcanes: [{ name: 'none', active: false, rank: 5 }, { name: 'none', active: false, rank: 5 }],
      steelPath: false, targetPrimed: false, targetStatusTypes: Array.isArray(build.incarnonConfigs?.[build.weapon]?.statusTypes) ? build.incarnonConfigs[build.weapon].statusTypes : [], catalyst: true, growingPowerActive: false,
      includeFrameMods: true, includeAbilities: true, includeAuras: true, includeShards: true,
      includeArcanes: true, includeCompanionEffects: true,
      companionView: 'companion', companionBuilds: {}, companionWeaponBuilds: {}, companionWeaponSelections: {},
      slingStrengthRank: 0, slingStrengthUnlocked: false, slingStrengthActive: false,
      phoenixTalonsRank: 0, phoenixTalonsUnlocked: false,
      parazonSlots: Array.from({ length: 3 }, () => ({ mod: '', rank: 0, polarity: '' })),
      powerDrainReady: false,
      level: 50, simulationSeconds: 10, targetSequenceCount: 1, headMultiplier: 3, hitZone: 'body', critMode: 'normal',
      weaponRank: 30, masteryRank: 0, warframeRank: 30, warframeForma: 0,
    };
    for (const [key, fallback] of Object.entries(defaults)) if (build[key] == null) build[key] = fallback;
    const requiredStrings = ['weapon', 'warframe', 'companion', 'focusSchool', 'parazon', 'enemy', 'hitZone', 'critMode'];
    if (requiredStrings.some(key => typeof build[key] !== 'string')) throw new Error('This saved loadout is missing required selections.');
    if (!['primary', 'secondary', 'melee'].includes(build.selectedWeaponSlot)) throw new Error('This saved loadout has an invalid weapon slot.');
    if (!isPlainRecord(build.loadoutWeapons) || ['primary', 'secondary', 'melee'].some(key => typeof build.loadoutWeapons[key] !== 'string')) throw new Error('This saved loadout has invalid equipped weapons.');
    if (!isPlainRecord(build.weaponRanks) || Object.values(build.weaponRanks).some(value => !Number.isFinite(value)) || !isPlainRecord(build.weaponCatalysts) || Object.values(build.weaponCatalysts).some(value => typeof value !== 'boolean')) throw new Error('This saved loadout has invalid weapon rank or Catalyst settings.');
    const requiredRecords = ['weaponBuilds', 'weaponModes', 'warframeBuilds', 'activeWarframeAugments', 'companionBuilds', 'companionWeaponBuilds'];
    if (requiredRecords.some(key => !isPlainRecord(build[key]))) throw new Error('This saved loadout has invalid build data.');
    if (!['companion', 'weapon'].includes(build.companionView)) throw new Error('This saved loadout has an invalid companion view.');
    if (!isPlainRecord(build.companionWeaponSelections) || Object.values(build.companionWeaponSelections).some(value => typeof value !== 'string')) throw new Error('This saved loadout has invalid companion weapon selections.');
    for (const [name, petBuild] of Object.entries(build.companionBuilds)) if (!name || !isPlainRecord(petBuild) || !isSavedSlotList(petBuild.slots, 10)) throw new Error('This saved loadout has invalid companion mods.');
    for (const [name, weaponBuild] of Object.entries(build.companionWeaponBuilds)) if (!name || !isPlainRecord(weaponBuild) || !isSavedSlotList(weaponBuild.slots, 8) || typeof weaponBuild.stance !== 'string') throw new Error('This saved loadout has invalid companion weapon mods.');
    if (!isSavedSlotList(build.slots, 8) || !isSavedSlotList(build.warframeSlots, 8)) throw new Error('This saved loadout has an invalid mod-slot layout.');
    if (!Array.isArray(build.targetStatusTypes) || build.targetStatusTypes.some((status: unknown) => typeof status !== 'string' || !conditionOverloadStatusTypes.includes(status))) throw new Error('This saved loadout has invalid target status types.');
    if (!isSavedSlotList(build.parazonSlots, 3)) throw new Error('This saved loadout has invalid Parazon mod slots.');
    if (!isSavedSlot(build.warframeExilus) || !isSavedSlot(build.auraSlot) || (build.auraSlot2 != null && !isSavedSlot(build.auraSlot2))) throw new Error('This saved loadout has invalid Aura or Exilus slot data.');
    if (!Array.isArray(build.activeAbilities) || build.activeAbilities.length !== 4 || build.activeAbilities.some((item: any) => !isPlainRecord(item) || typeof item.kind !== 'string' || typeof item.active !== 'boolean' || typeof item.subsumed !== 'boolean' || !Number.isFinite(item.stacks))) throw new Error('This saved loadout has invalid ability settings.');
    if (!Number.isInteger(build.slingStrengthRank) || build.slingStrengthRank < 0 || build.slingStrengthRank > 3 || typeof build.slingStrengthUnlocked !== 'boolean' || typeof build.slingStrengthActive !== 'boolean') throw new Error('This saved loadout has invalid Focus settings.');
    if (!Number.isInteger(build.phoenixTalonsRank) || build.phoenixTalonsRank < 0 || build.phoenixTalonsRank > 3 || typeof build.phoenixTalonsUnlocked !== 'boolean') throw new Error('This saved loadout has invalid Focus settings.');
    if (!Number.isFinite(build.level) || !Number.isFinite(build.simulationSeconds) || !Number.isFinite(build.targetSequenceCount) || !Number.isFinite(build.headMultiplier) || !Number.isFinite(build.weaponRank) || !Number.isFinite(build.masteryRank) || !Number.isFinite(build.warframeRank) || !Number.isFinite(build.warframeForma) || !Number.isFinite(build.slamCharges) || !Number.isFinite(build.heavyComboMultiplier)) throw new Error('This saved loadout has invalid numeric settings.');
    const requiredFlags = ['steelPath', 'targetPrimed', 'catalyst', 'includeFrameMods', 'includeAbilities', 'includeAuras', 'includeShards', 'includeArcanes', 'includeCompanionEffects', 'powerDrainReady'];
    if (requiredFlags.some(key => typeof build[key] !== 'boolean') || typeof build.growingPowerActive !== 'boolean') throw new Error('This saved loadout has invalid calculation settings.');
    for (const [weaponName, weaponSlots] of Object.entries(build.weaponBuilds)) {
      if (!weaponName || !isSavedSlotList(weaponSlots, 8)) throw new Error('This saved loadout has invalid saved weapon mods.');
    }
    for (const frameBuild of Object.values(build.warframeBuilds)) {
      if (!isPlainRecord(frameBuild) || !isSavedSlotList(frameBuild.slots, 8) || !isSavedSlot(frameBuild.exilus) || !isSavedSlot(frameBuild.aura) || (frameBuild.aura2 != null && !isSavedSlot(frameBuild.aura2)) || !Array.isArray(frameBuild.abilities) || frameBuild.abilities.length !== 4 || frameBuild.abilities.some((item: any) => !isPlainRecord(item) || typeof item.kind !== 'string' || typeof item.active !== 'boolean' || typeof item.subsumed !== 'boolean' || !Number.isFinite(item.stacks))) throw new Error('This saved loadout has invalid saved Warframe mods or abilities.');
    }
    if (!Array.isArray(build.frameArcanes) || build.frameArcanes.length !== 2 || build.frameArcanes.some((item: any) => !isPlainRecord(item) || typeof item.name !== 'string' || typeof item.active !== 'boolean' || (item.rank != null && (!Number.isInteger(item.rank) || item.rank < 0 || item.rank > 5)))) throw new Error('This saved loadout has invalid Warframe Arcane settings.');
    if (!isPlainRecord(build.rivenBuilds) || Object.values(build.rivenBuilds).some((item: any) => !isPlainRecord(item) || typeof item.enabled !== 'boolean' || !Number.isInteger(item.rank) || typeof item.modPolarity !== 'string' || typeof item.slotPolarity !== 'string' || !Array.isArray(item.traits) || item.traits.some((trait: any) => !isPlainRecord(trait) || typeof trait.statId !== 'string' || !Number.isFinite(trait.value) || typeof trait.negative !== 'boolean'))) throw new Error('This saved loadout has invalid Riven settings.');
    return build;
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
      const build = validateLoadoutSnapshot(await invoke<unknown>('load_loadout', { name }));
      weapon = build.weapon; selectedWeaponSlot = build.selectedWeaponSlot; activeScreen = 'simulation';
      loadoutWeapons = build.loadoutWeapons; weaponBuilds = build.weaponBuilds; weaponRanks = build.weaponRanks ?? {}; weaponCatalysts = build.weaponCatalysts ?? {}; weaponModes = build.weaponModes;
      weaponExilusBuilds = build.weaponExilusBuilds ?? {}; weaponExilusAdapters = build.weaponExilusAdapters ?? {}; weaponArcaneConfigs = build.weaponArcaneConfigs ?? {};
      incarnonConfigs = build.incarnonConfigs ?? {}; adversaryWeaponConfigs = build.adversaryWeaponConfigs ?? {};
      targetStatusTypes = build.targetStatusTypes ?? build.incarnonConfigs?.[build.weapon]?.statusTypes ?? [];
      slamCharges = build.slamCharges; heavyComboMultiplier = build.heavyComboMultiplier;
      warframe = build.warframe; warframeBuilds = build.warframeBuilds; warframeSlots = build.warframeSlots;
      warframeExilus = build.warframeExilus; warframeRank = build.warframeRank; warframeForma = build.warframeForma;
      auraSlot = build.auraSlot; auraSlot2 = build.auraSlot2 ?? build.warframeBuilds?.[build.warframe]?.aura2 ?? { mod: '', rank: 0, polarity: '' }; activeAbilities = build.activeAbilities; activeWarframeAugments = build.activeWarframeAugments;
      companion = build.companion; companionView = build.companionView ?? 'companion'; companionBuilds = build.companionBuilds ?? {}; companionWeaponBuilds = build.companionWeaponBuilds ?? {}; companionWeaponSelections = build.companionWeaponSelections ?? {}; focusSchool = build.focusSchool; slingStrengthRank = build.slingStrengthRank; slingStrengthUnlocked = build.slingStrengthUnlocked; slingStrengthActive = build.slingStrengthActive; phoenixTalonsRank = build.phoenixTalonsRank; phoenixTalonsUnlocked = build.phoenixTalonsUnlocked; parazon = build.parazon; parazonSlots = build.parazonSlots; powerDrainReady = build.powerDrainReady;
      shards = normalizeShards(build.shards); frameArcanes = normalizeFrameArcanes(build.frameArcanes);
      enemy = build.enemy; level = build.level; steelPath = build.steelPath;
      targetPrimed = build.targetPrimed; hitZone = build.hitZone; critMode = build.critMode;
      simulationSeconds = build.simulationSeconds; targetSequenceCount = build.targetSequenceCount ?? 1; headMultiplier = build.headMultiplier; slots = build.slots;
      rivenBuilds = build.rivenBuilds; weaponRank = build.weaponRank; masteryRank = build.masteryRank;
      catalyst = build.catalyst; includeFrameMods = build.includeFrameMods; includeAbilities = build.includeAbilities;
      includeAuras = build.includeAuras; includeShards = build.includeShards; includeArcanes = build.includeArcanes;
      includeCompanionEffects = build.includeCompanionEffects; growingPowerActive = build.growingPowerActive;
      await loadMods(weapon);
      if (companion) await loadCompanion(companion);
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
  function makeBuildRequest(requestedCritMode = critMode === 'both' ? 'noncrit' : critMode) {
    return {
          weapon, enemy, level: Number(level), steelPath, hitZone, critMode: requestedCritMode, targetPrimed, targetStatusTypes, developerTrace: import.meta.env.DEV && developerTraceCapture, headshotMultiplier: Number(headMultiplier), samples: 30, simulationSeconds: Number(simulationSeconds), targetCount: Number(targetSequenceCount), attackMode,
          incarnonAdapterInstalled: currentIncarnonConfig.adapterInstalled,
          valenceElement: currentAdversaryWeaponConfig.element || null,
          valenceBonusPct: weaponProfile?.adversary ? Number(currentAdversaryWeaponConfig.bonusPct) : 0,
          slamCapacitorCharges: Number(slamCharges), heavyAttackComboMultiplier: Number(effectiveComboMultiplier),
          mods: [...slots.slice(0, virtualRivenSlot ? 7 : 8).filter(s => s.mod && !isRivenMod(s.mod)).map(s => ({ name: s.mod, rank: s.rank })), ...(currentWeaponExilusAdapterInstalled && isWeaponExilusDamageSupported() ? [{ name: currentWeaponExilus.mod, rank: currentWeaponExilus.rank }] : [])],
          loadoutBonuses,
          enemyArmorReductionPct: Number(enemyArmorReductionPct),
          loadoutContext: {
      warframe, warframeRank, warframeForma, warframeCapacity, warframeDrain,
      warframeMods: [...warframeSlots, warframeExilus, ...equippedAuraSlots], abilityStrength, activeAbilities, activeWarframeAugments, targetPrimed, incarnonConfig: currentIncarnonConfig,
      weapons: loadoutWeapons, selectedWeaponSlot, companion, focusSchool, parazon, parazonMods: parazonSlots, powerDrainReady: powerDrainEquipped && powerDrainReady, adversaryWeapon: currentAdversaryWeaponConfig,
            aura, shards, frameArcanes, riven: currentRiven,
            includeFrameMods, includeAbilities, includeAuras, includeShards, includeArcanes, includeCompanionEffects,
          },
        };
  }
  async function copyDeveloperTrace() {
    if (!developerTraceText) return;
    try {
      await navigator.clipboard.writeText(developerTraceText);
      developerTraceMessage = 'Trace copied. Paste it into the debugging conversation.';
    } catch {
      developerTraceMessage = 'Clipboard access failed. Select and copy the JSON below.';
    }
  }
  async function calculate() {
    if (!data) return;
    if (weaponProfile?.adversary && !currentAdversaryWeaponConfig.element) {
      error = `Set the ${weaponProfile.adversary.family} weapon's bonus element before calculating.`;
      return;
    }
    loading = true; error = ''; result = null; developerTraceEntries = []; developerTraceMessage = '';
    try {
      const request = makeBuildRequest();
      if (critMode === 'both') {
        const criticalRequest = { ...request, critMode: 'crit' };
        const normalRequest = { ...request, critMode: 'normal' };
        const capturedAt = new Date().toISOString();
        const [nonCrit, critical, normal] = await Promise.all([
          invoke<Result>('build_result', { request }),
          invoke<Result>('build_result', { request: criticalRequest }),
          invoke<Result>('build_result', { request: normalRequest }),
        ]);
        developerTraceEntries = [
          { capturedAt, label: 'Non-critical comparison', request, response: nonCrit },
          { capturedAt, label: 'Critical comparison', request: criticalRequest, response: critical },
          { capturedAt, label: 'Normal simulation', request: normalRequest, response: normal },
        ];
        selectedDeveloperTrace = 0;
        selectedDeveloperTraceRun = 0;
        result = { ...normal, critComparison: {
          nonCrit: Number(nonCrit.simulation?.runs?.[0]?.firstHitDamage ?? 0),
          critical: Number(critical.simulation?.runs?.[0]?.firstHitDamage ?? 0),
          ...(Number(normal.case?.attackProfile?.exaltedHeavyWaveCount ?? 1) > 1 ? {
            attackNonCrit: Number(nonCrit.simulation?.runs?.[0]?.firstAttackDamage ?? 0),
            attackCritical: Number(critical.simulation?.runs?.[0]?.firstAttackDamage ?? 0),
          } : {}),
        } };
      } else {
        const capturedAt = new Date().toISOString();
        const response = await invoke<Result>('build_result', { request });
        developerTraceEntries = [{ capturedAt, label: 'Damage simulation', request, response }];
        selectedDeveloperTrace = 0;
        selectedDeveloperTraceRun = 0;
        result = response;
      }
    } catch (e) { error = String(e); }
    finally { loading = false; }
  }
  $effect(() => {
    if (!data || !weaponProfile) return;
    const request = makeBuildRequest('normal');
    const generation = ++statsPreviewGeneration;
    const timer = window.setTimeout(async () => {
      try {
        const stats = await invoke<Record<string, any>>('preview_weapon_stats', { request });
        if (generation === statsPreviewGeneration) {
          previewWeaponStats = stats;
          previewWeaponStatsError = '';
        }
      } catch (e) {
        if (generation === statsPreviewGeneration) {
          previewWeaponStats = null;
          previewWeaponStatsError = String(e);
        }
      }
    }, 90);
    return () => window.clearTimeout(timer);
  });
  function recalculateVisibleResult() {
    if (result) void calculate();
  }
  function scrollModCollection(event: WheelEvent) {
    if (Math.abs(event.deltaY) <= Math.abs(event.deltaX)) return;
    event.preventDefault();
    (event.currentTarget as HTMLDivElement).scrollLeft += event.deltaY;
  }

  function themedSelect(select: HTMLSelectElement) {
    const parent = select.parentElement;
    if (!parent) return;
    const originalRect = select.getBoundingClientRect();
    const originalStyle = getComputedStyle(select);
    const parentStyle = getComputedStyle(parent);
    const rowFlex = parentStyle.display === 'flex' && parentStyle.flexDirection === 'row';
    const growsInRow = rowFlex && Number.parseFloat(originalStyle.flexGrow) > 0;
    const originalWidth = Math.max(0, originalRect.width);
    const originalHeight = Math.max(0, originalRect.height);
    const shardColorControl = select.classList.contains('shard-color-control');
    const shardUpgradeControl = select.classList.contains('shard-upgrade-control');
    const warframeSelectControl = select.classList.contains('warframe-select-control');
    const shardSizedControl = shardColorControl || shardUpgradeControl;
    const shardColorStyle = shardSizedControl ? {
      height: originalStyle.height,
      flex: originalStyle.flex,
      minWidth: originalStyle.minWidth,
      maxWidth: originalStyle.maxWidth,
      padding: originalStyle.padding,
      font: originalStyle.font,
      letterSpacing: originalStyle.letterSpacing,
      color: originalStyle.color,
      backgroundColor: originalStyle.backgroundColor,
      border: originalStyle.border,
      borderRadius: originalStyle.borderRadius,
    } : null;
    const wrapper = document.createElement('div');
    wrapper.className = 'polaria-select';
    if (shardColorControl) wrapper.classList.add('polaria-shard-color-select');
    if (shardUpgradeControl) wrapper.classList.add('polaria-shard-upgrade-select');
    const trigger = document.createElement('button');
    trigger.type = 'button';
    trigger.className = 'polaria-select-trigger';
    trigger.setAttribute('aria-haspopup', 'listbox');
    const menu = document.createElement('div');
    menu.className = 'polaria-select-menu';
    if (shardColorControl) menu.classList.add('polaria-shard-color-menu');
    if (shardUpgradeControl) menu.classList.add('polaria-shard-upgrade-menu');
    if (warframeSelectControl) menu.classList.add('polaria-warframe-select-menu');
    menu.hidden = true;
    const search = document.createElement('input');
    search.className = 'polaria-select-search';
    search.type = 'search';
    search.placeholder = 'Filter options…';
    search.setAttribute('aria-label', 'Filter options');
    const list = document.createElement('div');
    list.className = 'polaria-select-options';
    list.setAttribute('role', 'listbox');
    menu.append(search, list);
    parent.insertBefore(wrapper, select);
    wrapper.append(trigger, select);
    document.body.append(menu);
    const previousStyle = select.getAttribute('style');
    const previousTabIndex = select.getAttribute('tabindex');
    const previousAriaHidden = select.getAttribute('aria-hidden');
    select.style.position = 'absolute';
    select.style.opacity = '0';
    select.style.pointerEvents = 'none';
    select.style.inset = '0 auto auto 0';
    select.tabIndex = -1;
    select.setAttribute('aria-hidden', 'true');

    const labelText = () => select.getAttribute('aria-label') || select.closest('label')?.querySelector('span')?.textContent?.trim() || 'Choose an option';
    const polarityIcon = (value: string) => ({
      AP_ATTACK: '/mod-assets/polarities/madurai.png',
      AP_DEFENSE: '/mod-assets/polarities/vazarin.png',
      AP_TACTIC: '/mod-assets/polarities/naramon.png',
      AP_POWER: '/mod-assets/polarities/zenurik.png',
      AP_UNIVERSAL: '/mod-assets/polarities/universal.png'
    } as Record<string, string>)[value];
    const hasPolarityIcons = Array.from(select.options).some(option => Boolean(polarityIcon(option.value)));
    const longestOptionLength = Math.max(0, ...Array.from(select.options, option => option.textContent?.trim().length ?? 0));
    const longestWarframeOptionWidth = (() => {
      const canvas = document.createElement('canvas');
      const context = canvas.getContext('2d');
      if (!context) return 0;
      context.font = originalStyle.font;
      const longest = Math.max(0, ...Array.from(select.options)
        .map(option => context.measureText(option.textContent?.trim() ?? '').width));
      return Math.ceil(longest + (Number.parseFloat(originalStyle.paddingLeft) || 0) + 44);
    })();
    const matchedMenuWidth = () => Math.min(
      warframeSelectControl
        ? longestWarframeOptionWidth
        : Math.max(originalWidth, shardColorControl ? 150 : 0, shardUpgradeControl ? 300 : 0, Math.min(shardUpgradeControl ? 440 : 360, longestOptionLength * 6.2 + 28)),
      window.innerWidth - 16,
    );
    const addPolarityIcon = (target: HTMLElement, value: string) => {
      const src = polarityIcon(value);
      if (!src) return;
      const image = document.createElement('img');
      image.className = 'polaria-polarity-icon';
      image.src = src;
      image.alt = '';
      image.setAttribute('aria-hidden', 'true');
      target.append(image);
    };
    const copyDimensions = () => {
      const style = shardColorStyle ?? getComputedStyle(select);
      const wrapperWidth = matchedMenuWidth();
      const keepRowFlex = rowFlex && growsInRow && !hasPolarityIcons && wrapperWidth <= originalWidth;
      wrapper.style.setProperty('width', keepRowFlex ? '0px' : `${wrapperWidth}px`, shardSizedControl ? 'important' : '');
      wrapper.style.height = `${originalHeight || Number.parseFloat(style.height) || 30}px`;
      wrapper.style.setProperty('flex', keepRowFlex ? style.flex : (shardSizedControl ? `0 0 ${wrapperWidth}px` : '0 0 auto'), shardSizedControl ? 'important' : '');
      wrapper.style.setProperty('min-width', keepRowFlex ? style.minWidth : `${wrapperWidth}px`, shardSizedControl ? 'important' : '');
      wrapper.style.setProperty('max-width', shardSizedControl ? 'none' : style.maxWidth, shardSizedControl ? 'important' : '');
      trigger.style.height = '100%';
      trigger.style.width = '100%';
      trigger.style.boxSizing = 'border-box';
      trigger.style.flex = '1 1 auto';
      trigger.style.padding = style.padding;
      // The source select reserves right padding for its native chevron. The
      // replacement has its own arrow, so copy the left inset but keep that
      // arrow close to the right edge.
      trigger.style.paddingRight = '8px';
      trigger.style.font = style.font;
      trigger.style.letterSpacing = style.letterSpacing;
      trigger.style.color = style.color;
      trigger.style.backgroundColor = style.backgroundColor;
      trigger.style.border = style.border;
      trigger.style.borderRadius = style.borderRadius;
    };
    const sync = () => {
      const selected = select.selectedOptions[0];
      trigger.replaceChildren();
      if (selected) addPolarityIcon(trigger, selected.value);
      const value = document.createElement('span');
      value.className = 'polaria-select-value';
      value.textContent = selected?.textContent?.trim() || 'Choose an option';
      trigger.append(value);
      const arrow = document.createElement('i');
      arrow.textContent = menu.hidden ? '⌄' : '⌃';
      trigger.append(arrow);
      trigger.setAttribute('aria-label', labelText());
      trigger.setAttribute('aria-expanded', String(!menu.hidden));
      trigger.disabled = select.disabled;
      trigger.title = selected?.textContent?.trim() || '';
    };
    const renderOptions = () => {
      list.replaceChildren();
      search.hidden = select.options.length < 20;
      const query = search.hidden ? '' : search.value.trim().toLocaleLowerCase();
      for (const option of Array.from(select.options)) {
        if (option.hidden || (query && !option.textContent?.toLocaleLowerCase().includes(query))) continue;
        const item = document.createElement('button');
        item.type = 'button';
        item.className = 'polaria-select-option';
        item.setAttribute('role', 'option');
        item.setAttribute('aria-selected', String(option.selected));
        addPolarityIcon(item, option.value);
        const optionLabel = document.createElement('span');
        optionLabel.textContent = option.textContent?.trim() || option.value;
        item.append(optionLabel);
        item.disabled = option.disabled;
        if (option.selected) item.classList.add('selected');
        item.addEventListener('click', () => {
          if (option.disabled) return;
          select.value = option.value;
          select.dispatchEvent(new Event('input', { bubbles: true }));
          select.dispatchEvent(new Event('change', { bubbles: true }));
          menu.hidden = true;
          search.value = '';
          sync();
        });
        list.append(item);
      }
      if (!list.childElementCount) {
        const empty = document.createElement('div');
        empty.className = 'polaria-select-empty';
        empty.textContent = 'No matching options';
        list.append(empty);
      }
    };
    const closeMenu = () => {
      menu.hidden = true;
      sync();
    };
    const closeOnOutside = (event: PointerEvent) => {
      if (!wrapper.contains(event.target as Node) && !menu.contains(event.target as Node)) closeMenu();
    };
    const closeOnPageScroll = (event: Event) => {
      if (!menu.contains(event.target as Node)) closeMenu();
    };
    const placeMenu = () => {
      const rect = trigger.getBoundingClientRect();
      const menuWidth = rect.width;
      menu.style.position = 'fixed';
      menu.style.left = `${Math.max(8, Math.min(rect.left, window.innerWidth - menuWidth - 8))}px`;
      menu.style.width = `${menuWidth}px`;
      menu.style.maxWidth = `${Math.min(440, window.innerWidth - 16)}px`;
      menu.style.maxHeight = `${Math.min(420, window.innerHeight * 0.52)}px`;
      const menuHeight = Math.min(menu.scrollHeight, 420, window.innerHeight * 0.52);
      const below = rect.bottom + 3;
      const top = below + menuHeight <= window.innerHeight - 8 || rect.top < menuHeight + 8
        ? Math.min(below, window.innerHeight - menuHeight - 8)
        : rect.top - menuHeight - 3;
      menu.style.top = `${Math.max(8, top)}px`;
    };
    const open = () => {
      if (select.disabled) return;
      sync();
      menu.hidden = !menu.hidden;
      search.value = '';
      renderOptions();
      sync();
      if (!menu.hidden) {
        placeMenu();
        if (!search.hidden) requestAnimationFrame(() => search.focus());
      }
    };
    trigger.addEventListener('click', event => {
      event.preventDefault();
      open();
    });
    search.addEventListener('input', renderOptions);
    search.addEventListener('keydown', event => { if (event.key === 'Escape') { closeMenu(); trigger.focus(); } });
    select.addEventListener('change', sync);
    const observer = new MutationObserver(() => { renderOptions(); sync(); copyDimensions(); });
    observer.observe(select, { childList: true, subtree: true, attributes: true, attributeFilter: ['disabled', 'label', 'value', 'selected', 'hidden'] });
    document.addEventListener('pointerdown', closeOnOutside);
    window.addEventListener('resize', copyDimensions);
    window.addEventListener('scroll', closeOnPageScroll, true);
    copyDimensions();
    sync();

    return {
      destroy() {
        observer.disconnect();
        document.removeEventListener('pointerdown', closeOnOutside);
        window.removeEventListener('resize', copyDimensions);
        window.removeEventListener('scroll', closeOnPageScroll, true);
        select.removeEventListener('change', sync);
        if (previousStyle === null) select.removeAttribute('style'); else select.setAttribute('style', previousStyle);
        if (previousTabIndex === null) select.removeAttribute('tabindex'); else select.setAttribute('tabindex', previousTabIndex);
        if (previousAriaHidden === null) select.removeAttribute('aria-hidden'); else select.setAttribute('aria-hidden', previousAriaHidden);
        parent.insertBefore(select, wrapper);
        wrapper.remove();
        menu.remove();
      }
    };
  }

</script>

<svelte:head><title>Polaria</title><meta name="description" content="Local Warframe weapon build simulator" /></svelte:head>

<div class="scale-viewport" class:scale-active={isScaledAppScreen}>
<main class:scaled-canvas={isScaledAppScreen} style={isScaledAppScreen ? `--canvas-height:${interfaceCanvasHeight}px;zoom:${interfaceScale};width:${interfaceCanvas.width}px;min-height:${interfaceCanvasHeight}px` : ''}>
  <header class="topbar">
    <div class="brand"><div class="mark">P</div><div><h1>Polaria</h1></div></div>
    {#if ['primary', 'secondary', 'melee'].includes(activeScreen)}<div class="topbar-page-title"><div class="eyebrow">LOADOUT / {selectedWeaponSlot.toUpperCase()}</div><h2>Weapon & mods</h2></div>
    {:else if activeScreen === 'exalted'}<div class="topbar-page-title"><div class="eyebrow">LOADOUT / EXALTED WEAPON</div><h2>{weapon}</h2></div>
    {:else if activeScreen === 'warframe'}<div class="topbar-page-title"><div class="eyebrow">LOADOUT / WARFRAME</div><h2>Warframe configuration</h2></div>
    {:else if activeScreen === 'companion'}<div class="topbar-page-title"><div class="eyebrow">LOADOUT / COMPANION</div><h2>Companion configuration</h2></div>
    {:else if activeScreen === 'companionWeapon'}<div class="topbar-page-title"><div class="eyebrow">LOADOUT / COMPANION WEAPON</div><h2>{companion ? companionHasClaws ? `${companion} Claws` : companionWeaponName || `${companion} Weapon` : 'Companion weapon'}</h2></div>
    {:else if activeScreen === 'focus'}<div class="topbar-page-title"><div class="eyebrow">LOADOUT / FOCUS</div><h2>Focus school</h2></div>
    {:else if activeScreen === 'parazon'}<div class="topbar-page-title"><div class="eyebrow">LOADOUT / PARAZON</div><h2>Parazon configuration</h2></div>
    {:else if activeScreen === 'loadouts'}<div class="topbar-page-title"><div class="eyebrow">CONFIGURATIONS / LOADOUTS</div><h2>Saved loadouts</h2></div>
    {:else if activeScreen === 'simulation'}<div class="topbar-page-title"><div class="eyebrow">DAMAGE SIMULATION</div><h2>Enemy setup</h2></div>{/if}
    <div class="catalog-search">
      <div class="catalog-search-row"><input aria-label="Search all game data" type="search" value={catalogQuery} oninput={(event) => updateCatalogSearch(event.currentTarget.value)} placeholder="Search weapons, mods, frames, abilities…"/><select use:themedSelect aria-label="Filter catalog category" value={catalogCategory} onchange={(event) => setCatalogCategory(event.currentTarget.value)}><option value="">All</option>{#each [['weapon','Weapons'],['mod','Mods'],['warframe','Warframes'],['ability','Abilities'],['enemy','Enemies'],['companion','Companions'],['companion_item','Companion items'],['arcane','Arcanes'],['focus_upgrade','Focus'],['incarnon','Incarnons'],['incarnon_perk','Evolution perks']] as [value,label]}<option {value}>{label}</option>{/each}</select></div>
      {#if catalogQuery.trim().length >= 2}<div class="catalog-results" role="listbox" aria-label="Catalog search results">
        {#if catalogHits.length === 0}<p class="catalog-empty">No matching records yet…</p>{/if}
        {#each catalogHits as hit}<button class="catalog-result" class:catalog-result-active={selectedCatalogHit?.id === hit.id} onclick={() => selectedCatalogHit = selectedCatalogHit?.id === hit.id ? null : hit}><span class="catalog-kind">{hit.category.replaceAll('_',' ')}</span><b>{plainGameText(hit.name)}</b><small><RichGameText text={hit.summary || 'Open record for indexed source data.'}/></small></button>{/each}
        {#if selectedCatalogHit}<div class="catalog-detail"><div><b>{plainGameText(selectedCatalogHit.name)}</b><span>{selectedCatalogHit.source} snapshot</span></div><p><RichGameText text={selectedCatalogHit.summary}/></p><pre>{plainGameText(JSON.stringify(selectedCatalogHit.payload, null, 2))}</pre></div>{/if}
      </div>{/if}
    </div>
    <div class="status"><span class="pulse"></span> {data?.indexedRecords?.toLocaleString() ?? '…'} indexed records <span class="separator">/</span> local SQLite {#if updatesSupported}<button class="update-button" class:update-available={updateStatus === 'available'} class:update-error={updateStatus === 'error'} disabled={updateStatus === 'checking' || updateStatus === 'installing'} title={updateStatus === 'error' ? updateError : updateStatus === 'available' ? `Install update ${pendingUpdate?.version}` : 'Check for Polaria updates'} aria-live="polite" onclick={handleUpdateButton}>{updateStatus === 'checking' ? 'CHECKING…' : updateStatus === 'available' ? `INSTALL ${pendingUpdate?.version}` : updateStatus === 'installing' ? (updateProgress ? `INSTALLING ${updateProgress}%` : 'INSTALLING…') : updateStatus === 'current' ? 'UP TO DATE' : updateStatus === 'error' ? 'RETRY UPDATE' : 'CHECK UPDATES'}</button>{/if}</div>
  </header>
  {#if error}<div class="error">{error}</div>{/if}
  {#if !data && !error}<div class="loading">Loading the local catalogs…</div>{/if}

  <div class="workbench" class:rail-collapsed={railCollapsed}>
  <aside class="loadout-rail" aria-label="Loadout navigation">
    <div class="rail-heading"><button class="rail-toggle ui-icon-control ui-icon-button" aria-label={railCollapsed ? 'Expand loadout menu' : 'Collapse loadout menu'} aria-expanded={!railCollapsed} title={railCollapsed ? 'Expand menu' : 'Collapse menu'} onclick={() => railCollapsed = !railCollapsed}>{railCollapsed ? '›' : '‹'}</button>{#if !railCollapsed}<div class="eyebrow">LOADOUT</div><span>CONFIG 1</span>{/if}</div>
    <button aria-label="Warframe" title={`Warframe · ${warframe || 'Select frame'}`} class:rail-active={activeScreen === 'warframe'} class="rail-item" onclick={() => activeScreen = 'warframe'}><span class="rail-icon frame-icon">✦</span><span class="rail-copy"><b>WARFRAME</b><small>{warframe || 'Select frame'}</small></span><i>›</i></button>
    {#each exaltedWeaponOptions as option, index (option.name)}
      <button aria-label={`Exalted weapon · ${option.name}`} title={`${option.name} · ${warframe}`} class:rail-active={activeScreen === 'exalted' && weapon === option.name} class="rail-item exalted-weapon-nav" onclick={() => editExaltedWeapon(option)}><span class="rail-icon">{exaltedWeaponOptions.length > 1 ? (index === 0 ? 'Ⅰ' : 'Ⅱ') : '⌁'}</span><span class="rail-copy"><b>EXALTED WEAPON</b><small>{option.name}</small></span><i>›</i></button>
    {/each}
    <button aria-label="Primary" title={`Primary · ${loadoutWeapons.primary}`} class:rail-active={activeScreen === 'primary'} class="rail-item" onclick={() => editWeaponSlot('primary')}><span class="rail-icon">Ⅰ</span><span class="rail-copy"><b>PRIMARY</b><small>{loadoutWeapons.primary}</small></span><i>›</i></button>
    <button aria-label="Secondary" title={`Secondary · ${loadoutWeapons.secondary}`} class:rail-active={activeScreen === 'secondary'} class="rail-item" onclick={() => editWeaponSlot('secondary')}><span class="rail-icon">Ⅱ</span><span class="rail-copy"><b>SECONDARY</b><small>{loadoutWeapons.secondary}</small></span><i>›</i></button>
    <button aria-label="Melee" title={`Melee · ${loadoutWeapons.melee}`} class:rail-active={activeScreen === 'melee'} class="rail-item" onclick={() => editWeaponSlot('melee')}><span class="rail-icon">Ⅲ</span><span class="rail-copy"><b>MELEE</b><small>{loadoutWeapons.melee}</small></span><i>›</i></button>
    <button aria-label="Companion" title={`Companion · ${companion || 'None equipped'}`} class:rail-active={activeScreen === 'companion'} class="rail-item" onclick={() => { companionView = 'companion'; activeScreen = 'companion'; }}><span class="rail-icon">◇</span><span class="rail-copy"><b>COMPANION</b><small>{companion || 'None equipped'}</small></span><i>›</i></button>
    {#if companionHasWeapon}<button aria-label="Companion weapon" title={`${companion} ${companionHasClaws ? 'Claws' : 'Weapon'}`} class:rail-active={activeScreen === 'companionWeapon'} class="rail-item companion-weapon-nav" onclick={() => { saveCompanionBuild(); companionView = 'weapon'; activeScreen = 'companionWeapon'; search = ''; }}><span class="rail-icon">⌁</span><span class="rail-copy"><b>COMPANION WEAPON</b><small>{companionHasClaws ? `${companion} Claws` : companionWeaponName || 'Choose weapon'}</small></span><i>›</i></button>{/if}
    <button aria-label="Focus" title={`Focus · ${focusSchool}`} class:rail-active={activeScreen === 'focus'} class="rail-item" onclick={() => activeScreen = 'focus'}><span class="rail-icon">⌘</span><span class="rail-copy"><b>FOCUS</b><small>{focusSchool}</small></span><i>›</i></button>
    <button aria-label="Parazon" title={`Parazon · ${parazon}`} class:rail-active={activeScreen === 'parazon'} class="rail-item" onclick={() => activeScreen = 'parazon'}><span class="rail-icon">▱</span><span class="rail-copy"><b>PARAZON</b><small>{parazon}</small></span><i>›</i></button>
    <div class="rail-divider"></div>
    <button aria-label="Damage simulation" title="Damage simulation" class:rail-active={activeScreen === 'simulation'} class="rail-simulate" onclick={() => activeScreen = 'simulation'}><span>⌖</span><span class="rail-sim-label">DAMAGE SIMULATION</span><i>↗</i></button>
    <button aria-label="Saved loadouts" title="Saved loadouts" class:rail-active={activeScreen === 'loadouts'} class="rail-item saved-loadouts-nav" onclick={() => activeScreen = 'loadouts'}><span class="rail-icon">▤</span><span class="rail-copy"><b>SAVED LOADOUTS</b><small>{savedLoadouts.length} saved</small></span><i>›</i></button>
  </aside>

  <div class="layout" class:sim-layout={activeScreen === 'simulation'}>
    {#if ['primary', 'secondary', 'melee', 'exalted'].includes(activeScreen)}
    <div class="build-column">
    <section class="panel build-panel">
      <div class="weapon-header-row">
      {#if activeScreen === 'exalted'}<div class="weapon-select-row exalted-weapon-heading"><span>EXALTED · {selectedWeaponSlot.toUpperCase()}</span><b>{weapon}</b></div>{:else}<div class="weapon-select-row"><span>{selectedWeaponSlot.toUpperCase()}</span><div class="weapon-picker-control">
        <button class="weapon-picker-trigger" aria-haspopup="listbox" aria-expanded={weaponPickerOpen} onclick={() => { weaponPickerOpen = !weaponPickerOpen; weaponPickerSearch = ''; }}><span class="weapon-picker-name">{weapon}</span><i>{weaponPickerOpen ? '⌃' : '⌄'}</i></button>
        <span class="weapon-picker-measure" aria-hidden="true"><span>{longestWeaponChoice}</span><i>⌄</i></span>
        {#if weaponPickerOpen}
          <div class="weapon-picker-menu">
            <label class="weapon-picker-search"><span>⌕</span><input aria-label="Search weapons" placeholder="Search {selectedWeaponSlot} weapons…" bind:value={weaponPickerSearch} onkeydown={(event) => { if (event.key === 'Escape') weaponPickerOpen = false; }}/></label>
            <div class="weapon-picker-options" role="listbox" aria-label={`${selectedWeaponSlot} weapons`}>
              {#each weaponPickerChoices.filter(item => !weaponPickerSearch || item.toLowerCase().includes(weaponPickerSearch.toLowerCase())) as item}
                <button role="option" aria-selected={item === weapon} class:chosen={item === weapon} onclick={() => chooseWeaponFromPicker(item)}>{item}{#if item === weapon}<span>✓</span>{/if}</button>
              {:else}<p class="weapon-picker-empty">No matching weapons.</p>{/each}
            </div>
          </div>
        {/if}
      </div></div>{/if}
      <div class="catalyst-toggle weapon-header-controls"><label>WEAPON RANK <input type="number" min="0" max={weaponProfile?.adversary?.maximumRank ?? 30} bind:value={weaponRank}/></label><label>MASTERY RANK <input type="number" min="0" max="30" bind:value={masteryRank}/></label><label class="catalyst-check"><input type="checkbox" bind:checked={catalyst} disabled={weaponProfile?.weaponClass === 'Exalted Weapon'}/><span class="switch" aria-hidden="true"></span><span>Orokin Catalyst</span></label><label class="catalyst-check arcane-adapter-check"><input type="checkbox" checked={currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ adapterInstalled: e.currentTarget.checked })}/><span class="switch" aria-hidden="true"></span><span>Arcane Adapter</span></label><label class="catalyst-check exilus-adapter-check"><input type="checkbox" checked={currentWeaponExilusAdapterInstalled} onchange={(e) => { weaponExilusAdapters = { ...weaponExilusAdapters, [weapon]: e.currentTarget.checked }; result = null; }}/><span class="switch" aria-hidden="true"></span><span>Exilus Adapter</span></label>{#if weaponProfile?.incarnon}{#if weaponProfile.incarnon.requiresAdapter}<label class="catalyst-check incarnon-genesis-check"><input type="checkbox" checked={currentIncarnonConfig.adapterInstalled} onchange={(e) => { updateIncarnonConfig({ adapterInstalled: e.currentTarget.checked }); if (!e.currentTarget.checked) incarnonEditorOpen = false; }}/><span class="switch" aria-hidden="true"></span><span>Incarnon Genesis</span></label>{:else}<span class="incarnon-native-label">Native Incarnon</span>{/if}{#if !weaponProfile?.incarnon?.requiresAdapter || currentIncarnonConfig.adapterInstalled}<label class="incarnon-mode-control"><span>{weaponProfile?.isMelee ? 'ATTACK' : 'MODE'}</span><select use:themedSelect class="incarnon-mode-dropdown" aria-label={weaponProfile?.isMelee ? 'Melee attack mode' : 'Fire mode'} value={attackMode} onchange={(event) => setAttackMode(event.currentTarget.value)}>{#each weaponProfile.attackModes.filter(mode => !mode.isIncarnon || !weaponProfile?.incarnon?.requiresAdapter || currentIncarnonConfig.adapterInstalled) as mode}<option value={mode.id}>{mode.label}</option>{/each}</select></label><button class="incarnon-edit-button" onclick={() => incarnonEditorOpen = true}>EDIT</button>{/if}{/if}<div class="capacity-input"><b>{totalDrain} <i>/ {capacity}</i></b><span class="tag">CAPACITY</span></div></div>
      </div>
      {#if weaponProfile?.adversary}
        {@const innateTypes = Object.keys(weaponProfile.baseDamageByType ?? {}).join(' · ')}
        <section class="adversary-config" aria-label={`${weaponProfile.adversary.family} weapon bonus`}>
          <div class="subsection-heading"><b>{weaponProfile.adversary.family.toUpperCase()} WEAPON BONUS</b><small>Variant-specific damage and rank cap</small></div>
          <div class="adversary-fields">
            <label class="field compact"><span>VALENCE BONUS ELEMENT</span><select use:themedSelect value={currentAdversaryWeaponConfig.element} onchange={(event) => updateAdversaryWeaponConfig({ element: event.currentTarget.value })}><option value="">Choose element</option>{#each weaponProfile.adversary.bonusTypes as element}<option value={element}>{element}</option>{/each}</select></label>
            <label class="field compact"><span>BONUS DAMAGE <small>25–60%</small></span><input type="number" min={weaponProfile.adversary.minimumBonusPct} max={weaponProfile.adversary.maximumBonusPct} step="0.1" value={currentAdversaryWeaponConfig.bonusPct} onchange={(event) => updateAdversaryWeaponConfig({ bonusPct: Math.max(weaponProfile!.adversary!.minimumBonusPct, Math.min(weaponProfile!.adversary!.maximumBonusPct, Number(event.currentTarget.value))) })}/></label>
          </div>
          <p class="fineprint">Enter the bonus shown on your weapon. {weaponProfile.adversary.family === 'Coda' ? 'Coda rolls this bonus from the shop rotation.' : 'Kuva and Tenet bonuses come from the progenitor, except shop-offered Tenet weapons.'} The bonus is added to base damage before weapon elemental mods. This weapon can reach rank {weaponProfile.adversary.maximumRank} after five Forma.</p>
          {#if innateTypes}<p class="fineprint">Public Export innate damage: {innateTypes}. These types are already included in the weapon profile.</p>{/if}
        </section>
      {/if}
      {#if weaponProfile && weaponProfile.isMelee}
        {#if !weaponProfile.incarnon}<label class="field melee-mode"><span>MELEE ATTACK</span><select use:themedSelect value={attackMode} onchange={(event) => setAttackMode(event.currentTarget.value)}>{#each weaponProfile.attackModes as mode}<option value={mode.id}>{mode.label}</option>{/each}</select></label>{/if}
        {#if selectedAttack}<div class="attack-meta">{#if selectedAttack.radius > 0}<span>RADIAL RANGE <b>{(selectedAttack.radius + ((weaponProfile.slamCapacitor && selectedAttack.isSlam) ? slamCharges * weaponProfile.slamCapacitor.rangeBonusPerCharge : 0)).toFixed(1)} m</b></span>{/if}{#if selectedAttack.windUp > 0}<span>WIND-UP <b>{selectedAttack.windUp.toFixed(2)} s</b></span>{/if}{#if weaponProfile.range}<span>WEAPON RANGE <b>{weaponProfile.range.toFixed(1)} m</b></span>{/if}{#if selectedAttack.forcedProcs?.length}<span>FORCED EFFECTS <b>{selectedAttack.forcedProcs.join(', ')}</b></span>{/if}</div>{/if}
        {#if weaponProfile.slamCapacitor && selectedAttack?.isSlam}
          <label class="field mechanic-field"><span>SLAM CAPACITOR CHARGES</span><select use:themedSelect value={slamCharges} onchange={(e) => { slamCharges = Number(e.currentTarget.value); result = null; }}>{#each Array.from({length: weaponProfile.slamCapacitor.maxCharges + 1}, (_, i) => i) as count}<option value={count}>{count} {count === 1 ? 'charge' : 'charges'} · +{count * weaponProfile.slamCapacitor.damageBonusPerCharge}% damage</option>{/each}</select><small>Consumed by this slam · +{slamCharges * weaponProfile.slamCapacitor.rangeBonusPerCharge} m radial range</small></label>
        {/if}
        {#if selectedAttack?.isHeavyAttack}
          <label class="field mechanic-field"><span>HEAVY ATTACK COMBO MULTIPLIER</span><select use:themedSelect value={heavyComboMultiplier} onchange={(e) => { heavyComboMultiplier = Number(e.currentTarget.value); result = null; }}>{#each Array.from({length: 12}, (_, i) => i + 1) as tier}<option value={tier}>{tier}× damage</option>{/each}</select><small>At 0 combo the multiplier is 1×. Ready Steel’s +24 initial combo starts at 2×.{#if heavyAttackEfficiencyPct > 0} This build retains {heavyAttackEfficiencyPct}% of remaining combo after each heavy attack (up to 90%).{/if}</small></label>
        {/if}
      {/if}

      <div class="weapon-slot-layout">
        <aside class="weapon-stats-panel">
            <div class="subsection-heading"><b>WEAPON STATS</b><small>Modded · {weaponProfile?.name ?? weapon}</small></div>
            <div class="weapon-stats-scroll">
              {#if previewWeaponStatsError}<p class="weapon-stats-error">Mod preview unavailable: {previewWeaponStatsError}</p>{/if}
              {#if weaponProfile}
                {@const stats = previewWeaponStats}
                {@const damageTypes = stats?.finalDamageTypes ?? weaponProfile.baseDamageByType ?? {}}
                <div class="weapon-stats-damage"><span>MODDED DAMAGE</span><b>{Number(stats?.totalFinalDamage ?? weaponProfile.baseDamageTotal ?? 0).toFixed(1)}</b></div>
                {#each Object.entries(damageTypes).filter(([, amount]) => Number(amount) > 0) as [kind, amount]}
                  <div class="weapon-stat-row"><span>{kind}</span><b>{Number(amount).toFixed(1)}</b></div>
                {/each}
                <div class="weapon-stats-divider"></div>
                <div class="weapon-stat-row"><span>Critical chance</span><b>{Number(stats?.finalCritChance ?? ((weaponProfile.criticalChance ?? 0) * 100)).toFixed(1)}%</b></div>
                <div class="weapon-stat-row"><span>Critical multiplier</span><b>{Number(stats?.finalCritMultiplier ?? weaponProfile.criticalMultiplier ?? 1).toFixed(2)}×</b></div>
                <div class="weapon-stat-row"><span>Status chance</span><b>{Number(stats?.finalStatusChance ?? ((weaponProfile.statusChance ?? 0) * 100)).toFixed(1)}%</b></div>
                <div class="weapon-stat-row"><span>{weaponProfile.isMelee ? 'Attack speed' : 'Fire rate'}</span><b>{Number(stats?.finalFireRate ?? weaponProfile.fireRate ?? 0).toFixed(2)}/s</b></div>
                {#if !weaponProfile.isMelee}<div class="weapon-stat-row"><span>Multishot</span><b>{Number(stats?.finalMultishot ?? weaponProfile.multishot ?? 1).toFixed(2)}×</b></div><div class="weapon-stat-row"><span>Magazine</span><b>{stats?.magazineSize ?? weaponProfile.magazineSize ?? '—'}</b></div><div class="weapon-stat-row"><span>Reload</span><b>{Number(stats?.reloadTime ?? weaponProfile.reloadTime ?? 0).toFixed(2)} s</b></div>{/if}
                {#if weaponProfile.isMelee}<div class="weapon-stats-divider"></div><div class="weapon-stat-row"><span>Range</span><b>{weaponProfile.range ? `${weaponProfile.range.toFixed(1)} m` : '—'}</b></div><div class="weapon-stat-row"><span>Follow-through</span><b>{weaponProfile.followThrough?.toFixed(2) ?? '—'}</b></div>{/if}
              {/if}
            </div>
        </aside>
        <div class="slots weapon-slots-grid">
          {#each slots.slice(0, virtualRivenSlot ? 7 : 8) as slot, i}
            <div class="slot-row" class:slot-filled={Boolean(slot.mod)} class:drop-match={draggedModName && slotDropFeedback(slot) === 'match'} class:drop-mismatch={draggedModName && slotDropFeedback(slot) === 'mismatch'} class:drop-neutral={draggedModName && slotDropFeedback(slot) === 'neutral'} role="group" aria-label={`Mod slot ${i + 1}; drop a mod here`} ondragover={allowModDrop} ondrop={(event) => dropMod(event, i)}>
              <div class="slot-content">
                <div class="slot-options">
                  <select use:themedSelect aria-label={`Polarity in slot ${i + 1}`} bind:value={slot.polarity} onchange={() => { if (isRivenMod(slot.mod)) updateRiven({ slotPolarity: slot.polarity }); saveCurrentWeaponBuild(); result = null; }}>
                    {#each polarities as p}<option value={p.key}>{p.label}</option>{/each}
                  </select>
                  {#if slot.mod && isRivenMod(slot.mod)}<button type="button" class="riven-slot-edit" aria-label="Edit Riven stats" onclick={() => { updateRiven({ enabled: true, rank: slot.rank, slotPolarity: slot.polarity }); rivenEditorOpen = true; }}>EDIT</button>{/if}
                  {#if slot.mod}
                    <label class="rank-control">RANK <input aria-label={`Rank for ${slot.mod}`} type="number" min="0" max={maxWeaponModRank(slot.mod)} value={slot.rank} onchange={(e) => setRank(i, e.currentTarget.value)} /></label>
                  {/if}
                </div>
                {#if slot.mod}
                  {@const equippedMod = mods.find(mod => mod.name === slot.mod)}
                  {#if equippedMod}<ModCard mod={equippedMod} rank={slot.rank} variant="equipped" equipped previewScale={interfaceScale} displayStats={isRivenMod(equippedMod.name) ? currentRivenDisplayStats : weaponModDisplayStats(equippedMod, slot.rank)} maxRankOverride={isRivenMod(equippedMod.name) ? 8 : undefined} drainOverride={isRivenMod(equippedMod.name) ? 10 + slot.rank : undefined} onRemove={() => removeMod(i)} onDragStart={(event) => startModDrag(event, equippedMod.name, { area: 'weapon', index: i })} onDragEnd={endModDrag}/>{/if}
                {:else}
                  <div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty mod slot</b><small>Drop a mod here</small></div>
                {/if}
              </div>
            </div>
          {/each}
        </div>
        <aside class="weapon-special-slots">
          <div class="slot-row weapon-arcane-slot" class:slot-filled={currentWeaponArcane.name !== 'none'} role="group" aria-label="Weapon Arcane slot">
            <div class="slot-content">
              <button class="slot-dropzone arcane-slot-button" disabled={!currentWeaponArcane.adapterInstalled} onclick={openWeaponArcanePicker}>
                <img class="arcane-slot-icon" src={currentWeaponArcane.name === 'none' ? emptyArcaneIcon : weaponArcaneIcon(currentWeaponArcane.name)} alt="" />
                <b>{currentWeaponArcane.name === 'none' ? 'Empty Arcane slot' : currentWeaponArcane.name}</b>
                <small>{currentWeaponArcane.name === 'none' ? 'Select an Arcane' : 'Click to change Arcane'}</small>
              </button>
              <div class="slot-options">
                {#if currentWeaponArcane.name !== 'none'}
                  <label class="rank-control">RANK <input aria-label="Weapon Arcane rank" type="number" min="0" max={Math.max(0, (currentWeaponArcaneDefinition?.rankStats.length ?? 1) - 1)} value={currentWeaponArcane.rank} disabled={!currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ rank: Math.min(Math.max(0, (currentWeaponArcaneDefinition?.rankStats.length ?? 1) - 1), Math.max(0, Number(e.currentTarget.value) || 0)) })}/></label>
                {/if}
              </div>
            </div>
          </div>
          {#if currentWeaponArcane.name !== 'none'}
            <details class="weapon-arcane-settings">
              <summary>Arcane effect settings</summary>
              {#if currentWeaponArcaneDefinition && weaponArcaneModeled(currentWeaponArcaneDefinition)}
                {#if weaponArcaneRequiresCondition(currentWeaponArcaneDefinition, currentWeaponArcane.rank)}
                  <label class="steel-toggle arcane-condition-toggle"><input type="checkbox" checked={Boolean(currentWeaponArcane.conditionActive)} disabled={!currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ conditionActive: e.currentTarget.checked })}/><span class="switch"></span><span><b>{weaponArcaneConditionLabel(currentWeaponArcane.name)}</b><small>Scenario snapshot; activation and expiration are not simulated.</small></span></label>
                {:else}
                  <label class="field compact"><span>{weaponArcaneStackLabel(currentWeaponArcane.name)} · 0–{currentWeaponArcaneDefinition ? weaponArcaneStackLimit(currentWeaponArcaneDefinition, currentWeaponArcane.rank) : 0}</span><input type="number" min="0" max={currentWeaponArcaneDefinition ? weaponArcaneStackLimit(currentWeaponArcaneDefinition, currentWeaponArcane.rank) : 0} value={currentWeaponArcane.stacks} disabled={!currentWeaponArcane.adapterInstalled} onchange={(e) => updateWeaponArcane({ stacks: Number(e.currentTarget.value) || 0 })}/></label>
                {/if}
                {#if currentWeaponArcane.name.endsWith('Animosity')}<p class="fineprint">Configured stacks are spent on the next Heavy Attack in-game; the calculator treats them as active for the selected attack.</p>{:else if weaponArcaneRequiresCondition(currentWeaponArcaneDefinition, currentWeaponArcane.rank)}<p class="fineprint">This condition is applied only to the selected calculation. Its game trigger, duration, and expiration are not simulated.</p>{:else}<p class="fineprint">Configured stacks are held for the whole simulation. Their game triggers, timers, and decay are not simulated yet.</p>{/if}
              {:else if currentWeaponArcaneDefinition}
                <p class="fineprint arcane-model-gap"><RichGameText text={`${currentWeaponArcaneDefinition.rankStats[Math.min(currentWeaponArcane.rank, currentWeaponArcaneDefinition.rankStats.length - 1)]?.join(' ')} This Arcane is saved in the loadout, but its effect is not yet applied to damage results.`}/></p>
              {/if}
            </details>
          {/if}
          <div class="slot-row weapon-exilus-slot" class:slot-filled={Boolean(currentWeaponExilus.mod)} role="group" aria-label="Exilus mod slot 9; drop a compatible mod here" ondragover={allowModDrop} ondrop={dropWeaponExilusMod}>
            <div class="slot-content">
              <div class="slot-options"><select use:themedSelect aria-label="Exilus slot polarity" value={currentWeaponExilus.polarity} disabled={!currentWeaponExilusAdapterInstalled} onchange={(e) => updateWeaponExilus({ polarity: e.currentTarget.value })}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select>{#if currentWeaponExilus.mod}<label class="rank-control">RANK <input type="number" min="0" max={weaponExilusMods.find(m => m.name === currentWeaponExilus.mod)?.maxRank ?? 0} value={currentWeaponExilus.rank} onchange={(e) => updateWeaponExilus({ rank: Math.max(0, Math.min(weaponExilusMods.find(m => m.name === currentWeaponExilus.mod)?.maxRank ?? 0, Number(e.currentTarget.value) || 0)) })}/></label>{/if}</div>
              {#if currentWeaponExilus.mod}
                {@const weaponExilusMod = weaponExilusMods.find(mod => mod.name === currentWeaponExilus.mod)}
                {#if weaponExilusMod}<ModCard mod={weaponExilusMod} rank={currentWeaponExilus.rank} variant="equipped" equipped previewScale={interfaceScale} onRemove={() => updateWeaponExilusMod('')}/>{/if}
              {:else}<div class="slot-dropzone"><img class="exilus-slot-icon" src="/mod-assets/ExilusIcon.png" alt=""/><b>Empty Exilus slot</b><small>Drop an Exilus mod here</small></div>{/if}
              {#if currentWeaponExilus.mod && !isWeaponExilusDamageSupported()}<p class="fineprint">This Exilus mod is saved and its effect is not supported by the damage model yet.</p>{/if}
            </div>
          </div>
        </aside>
      </div>
      <section class="mod-library" aria-label="Available mods">
        <div class="subsection-heading"><b>MOD COLLECTION</b><small>{availableMods.length} available · drag to equip</small></div>
        <div class="mod-tray-toolbar">
          <label class="search"><span>⌕</span><input aria-label="Search compatible mods" placeholder="Find a mod…" bind:value={search}/></label>
          <div class="mod-polarity-filters" aria-label="Filter by mod polarity">
            <button class:active={modPolarityFilter === ''} title="All polarities" aria-label="Show all mods" onclick={() => modPolarityFilter = ''}>ALL</button>
            {#each [{key:'AP_ATTACK',label:'V',name:'Madurai'}, {key:'AP_DEFENSE',label:'D',name:'Vazarin'}, {key:'AP_TACTIC',label:'—',name:'Naramon'}, {key:'AP_POWER',label:'••',name:'Zenurik'}, {key:'AP_UNIVERSAL',label:'◇',name:'Universal'}, {key:'none',label:'○',name:'No polarity'}] as filter}
              <button class:active={modPolarityFilter === filter.key} title={filter.name} aria-label={`Filter ${filter.name} mods`} onclick={() => modPolarityFilter = filter.key}>{filter.label}</button>
            {/each}
          </div>
          <label class="mod-sort"><span>SORT</span><select use:themedSelect aria-label="Sort mods" bind:value={modSort}><option value="drain">Drain</option><option value="name">Name</option></select></label>
        </div>
        <div class="mod-library-grid" onwheel={scrollModCollection} aria-label="Mod collection; scroll vertically to browse horizontally">
          {#each selectedMods as mod (mod.name)}
            {@const alreadyEquipped = slots.some(slot => slot.mod === mod.name) || currentWeaponExilus.mod === mod.name}
            <ModCard {mod} rank={mod.maxRank} variant="library" previewScale={interfaceScale} displayStats={weaponModDisplayStats(mod, mod.maxRank)} equipped={alreadyEquipped} onDragStart={(event) => startModDrag(event, mod.name)} onDragEnd={endModDrag} onActivate={() => equipFirstOpenSlot(mod.name)}/>
          {/each}
        </div>
      </section>
      <p class="fineprint">Only mods accepted by this weapon’s compatibility rules are listed. Capacity uses Public Export base drain and rank; polarity cost is a preview and special mod rules are not applied.</p>
    </section>
    </div>
    {:else if activeScreen === 'warframe'}
    <div class="build-column">
    <section class="panel squad-panel">
      <div class="frame-editor-scroll">
      <div class="frame-rank-row"><div class="frame-select-row"><span>WARFRAME</span><select use:themedSelect class="warframe-select-control" aria-label="Warframe" value={warframe} onchange={(e) => changeWarframe(e.currentTarget.value)}><option value="">Choose a Warframe</option>{#each data?.warframes ?? [] as frame}<option value={frame}>{frame}</option>{/each}</select></div><label>FRAME RANK <input type="number" min="0" max="30" bind:value={warframeRank} onchange={() => result = null}/></label><label>FORMA COUNT <input type="number" min="0" max="100" bind:value={warframeForma} onchange={() => result = null}/></label><button type="button" class="incarnon-edit-button" onclick={() => shardEditorOpen = true}>ARCHON SHARDS</button><button type="button" class="incarnon-edit-button" onclick={() => frameArcaneEditorOpen = true}>WARFRAME ARCANES</button></div>
      {#snippet auraSlotCard(index: number)}
        {@const slot = index === 0 ? auraSlot : auraSlot2}
        {@const equippedAuraMod = auraMods.find(mod => mod.name === slot.mod)}
        <div class="frame-special-card">
          {#if !jadeHasSecondAura}<div class="subsection-heading"><b>AURA</b><small>One slot</small></div>{/if}
          <div class="frame-special-mod" role="group" aria-label={`${jadeHasSecondAura ? `Aura ${index + 1}` : 'Aura'} mod slot; drop an Aura mod here`} ondragover={allowModDrop} ondrop={(event) => dropFrameMod(event, index === 0 ? 'aura' : 'aura2')}>
            {#if equippedAuraMod}<ModCard mod={equippedAuraMod} rank={slot.rank} variant="equipped" equipped previewScale={interfaceScale} onRemove={() => setAuraMod('', index)}/>
            {:else}<div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty Aura slot</b><small>Drop an Aura mod here</small></div>{/if}
            <div class="slot-options" class:jade-special-options={jadeHasSecondAura}>{#if jadeHasSecondAura}<b class="jade-special-label">AURA</b>{/if}<select use:themedSelect aria-label={`${jadeHasSecondAura ? `Aura ${index + 1}` : 'Aura'} polarity`} value={slot.polarity} onchange={(event) => setAuraPolarity(index, event.currentTarget.value)}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select>{#if equippedAuraMod}<label class="rank-control">RANK <input aria-label="Aura mod rank" type="number" min="0" max={equippedAuraMod.maxRank} value={slot.rank} onchange={(event) => setAuraRank(index, Number(event.currentTarget.value))}/></label>{/if}</div>
          </div>
          {#if slot.mod === 'Growing Power'}<label class="steel-toggle"><input type="checkbox" bind:checked={growingPowerActive} onchange={() => result = null}/><span class="switch"></span><span><b>Growing Power active</b><small>Enable after a weapon status effect.</small></span><span class="tag">CONDITIONAL</span></label>{/if}
        </div>
      {/snippet}
      {#snippet exilusSlotCard()}
        <div class="frame-special-card">
          {#if !jadeHasSecondAura}<div class="subsection-heading"><b>EXILUS</b><small>Utility mods</small></div>{/if}
          <div class="frame-special-mod" role="group" aria-label="Warframe Exilus mod slot; drop an Exilus mod here" ondragover={allowModDrop} ondrop={(event) => dropFrameMod(event, 'exilus')}>
            {#if warframeExilus.mod}{@const frameExilusMod = exilusMods.find(mod => mod.name === warframeExilus.mod)}{#if frameExilusMod}<ModCard mod={frameExilusMod} rank={warframeExilus.rank} variant="equipped" equipped previewScale={interfaceScale} onRemove={() => setExilusMod('')}/>{/if}
            {:else}<div class="slot-dropzone"><img class="exilus-slot-icon" src="/mod-assets/ExilusIcon.png" alt=""/><b>Empty Exilus slot</b><small>Drop an Exilus mod here</small></div>{/if}
            <div class="slot-options" class:jade-special-options={jadeHasSecondAura}>{#if jadeHasSecondAura}<b class="jade-special-label">EXILUS</b>{/if}<select use:themedSelect aria-label="Exilus polarity" bind:value={warframeExilus.polarity} onchange={() => { saveCurrentWarframeBuild(); result = null; }}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select>{#if warframeExilus.mod}<label class="rank-control">RANK <input aria-label="Warframe Exilus rank" type="number" min="0" max={exilusMods.find(m => m.name === warframeExilus.mod)?.maxRank ?? 0} value={warframeExilus.rank} onchange={(event) => { warframeExilus.rank = Math.max(0, Math.min(exilusMods.find(m => m.name === warframeExilus.mod)?.maxRank ?? 0, Number(event.currentTarget.value) || 0)); saveCurrentWarframeBuild(); result = null; }}/></label>{/if}</div>
          </div>
        </div>
      {/snippet}
      <div class="frame-loadout-layout" class:jade-frame-layout={jadeHasSecondAura}>
        <aside class="frame-stats-panel">
          <div class="subsection-heading"><b>WARFRAME STATS</b><small>{warframe}</small></div>
          {#if warframeStatValues}
            <div class="frame-vitals-list">
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Health'} aria-pressed={frameSearchStat === 'Health'} title="Show mods that affect Health" onclick={() => filterFrameModsByStat('Health')}><span>Health</span><b style:color={frameStatColor(warframeStatValues.health, warframeBaseStatValues?.health ?? warframeStatValues.health)}>{warframeStatValues.health.toLocaleString()}</b></button>
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Shield'} aria-pressed={frameSearchStat === 'Shield'} title="Show mods that affect Shield" onclick={() => filterFrameModsByStat('Shield')}><span>Shield</span><b style:color={frameStatColor(warframeStatValues.shield, warframeBaseStatValues?.shield ?? warframeStatValues.shield)}>{warframeStatValues.shield.toLocaleString()}</b></button>
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Armor'} aria-pressed={frameSearchStat === 'Armor'} title="Show mods that affect Armor" onclick={() => filterFrameModsByStat('Armor')}><span>Armor</span><b style:color={frameStatColor(warframeStatValues.armor, warframeBaseStatValues?.armor ?? warframeStatValues.armor)}>{warframeStatValues.armor.toLocaleString()}</b></button>
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Energy'} aria-pressed={frameSearchStat === 'Energy'} title="Show mods that affect Energy" onclick={() => filterFrameModsByStat('Energy')}><span>Energy</span><b style:color={frameStatColor(warframeStatValues.energy, warframeBaseStatValues?.energy ?? warframeStatValues.energy)}>{warframeStatValues.energy.toLocaleString()}</b></button>
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Sprint Speed'} aria-pressed={frameSearchStat === 'Sprint Speed'} title="Show mods that affect Sprint Speed" onclick={() => filterFrameModsByStat('Sprint Speed')}><span>Sprint Speed</span><b style:color={frameStatColor(warframeStatValues.sprintSpeed, warframeBaseStatValues?.sprintSpeed ?? warframeStatValues.sprintSpeed)}>{warframeStatValues.sprintSpeed.toFixed(2)}</b></button>
            </div>
            <div class="frame-ability-stats">
              <b>ABILITY</b>
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Duration'} aria-pressed={frameSearchStat === 'Duration'} title="Show mods that affect Ability Duration" onclick={() => filterFrameModsByStat('Duration')}><span>Duration</span><b style:color={frameStatColor(warframeStatValues.duration, warframeBaseStatValues?.duration ?? warframeStatValues.duration)}>{warframeStatValues.duration}%</b></button>
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Efficiency'} aria-pressed={frameSearchStat === 'Efficiency'} title="Show mods that affect Ability Efficiency" onclick={() => filterFrameModsByStat('Efficiency')}><span>Efficiency</span><b style:color={frameStatColor(warframeStatValues.efficiency, warframeBaseStatValues?.efficiency ?? warframeStatValues.efficiency)}>{warframeStatValues.efficiency}%</b></button>
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Range'} aria-pressed={frameSearchStat === 'Range'} title="Show mods that affect Ability Range" onclick={() => filterFrameModsByStat('Range')}><span>Range</span><b style:color={frameStatColor(warframeStatValues.range, warframeBaseStatValues?.range ?? warframeStatValues.range)}>{warframeStatValues.range}%</b></button>
              <button type="button" class="weapon-stat-row frame-stat-filter" class:active={frameSearchStat === 'Strength'} aria-pressed={frameSearchStat === 'Strength'} title="Show mods that affect Ability Strength" onclick={() => filterFrameModsByStat('Strength')}><span>Strength</span><b style:color={frameStatColor(warframeStatValues.strength, warframeBaseStatValues?.strength ?? warframeStatValues.strength)}>{warframeStatValues.strength}%</b></button>
            </div>
          {/if}
          <div class="frame-ability-grid">
            <div class="frame-ability-tile passive-tile" role="img" aria-label={`Warframe passive: ${plainGameText(currentPassive)}`}>
              <span class="frame-ability-icon passive-ability-icon" aria-hidden="true">✦</span>
              <span class="frame-ability-tooltip"><b>Warframe Passive</b><RichGameText class="frame-ability-copy" text={currentPassive}/>{#if warframe.toLowerCase().replace(/ (prime|umbra)$/i, '') === 'nova'}<small>Changes mission resources; not modeled in direct-hit damage.</small>{/if}</span>
            </div>
            {#each Array.from({ length: 4 }, (_, i) => i) as i}
              {@const effect = activeAbilities[i]}
              {@const nativeAbility = baseAbilitySlots[i]}
              {@const shownAbility = abilityForTile(effect, i)}
              {@const abilityName = shownAbility?.abilityName ?? nativeAbility?.abilityName ?? `Ability ${i + 1}`}
              {@const abilityStatsRows = abilityScalingRows(shownAbility, effect.subsumed)}
              <button type="button" class="frame-ability-tile" aria-label={`Configure ${abilityName}`} onpointerenter={showAbilityTooltip} onpointerleave={hideAbilityTooltip} onfocus={showAbilityTooltip} onblur={hideAbilityTooltip} onclick={() => abilityEditorSlot = i}>
                <span class="frame-ability-icon">{#if abilityIconUrl(shownAbility)}<img src={abilityIconUrl(shownAbility)} alt="" onerror={(event) => event.currentTarget.setAttribute('hidden', '')}/>{/if}<small>{i + 1}</small></span>
                <span class="frame-ability-tooltip ability-tooltip" popover="manual">
                  <span class="ability-tooltip-heading"><b>{abilityName.toUpperCase()}</b><small>{warframeRank >= 30 ? 'MAX RANK' : `FRAME RANK ${warframeRank}`}</small></span>
                  {#if abilityIconUrl(shownAbility)}<span class="ability-tooltip-art"><img class="ability-tooltip-backdrop" src={abilityIconUrl(shownAbility)} alt="" onerror={(event) => event.currentTarget.setAttribute('hidden', '')}/><img class="ability-tooltip-emblem" src={abilityIconUrl(shownAbility)} alt="" onerror={(event) => event.currentTarget.setAttribute('hidden', '')}/></span>{/if}
                  <RichGameText class="frame-ability-copy" text={shownAbility?.description ?? nativeAbility?.description ?? 'Ability details are not available.'}/>
                  {#if abilityStatsRows.length}<span class="ability-tooltip-scaling"><b>ABILITY STATS · MAX ABILITY RANK</b><span class="ability-tooltip-scaling-grid">
                    {#each abilityStatsRows as stat}
                      <span class:positive={stat.favorable} class:negative={stat.changed && !stat.favorable}><span>{stat.label}</span><b style:color={stat.changed ? (stat.favorable ? '#65d38e' : '#ff737b') : null}>{stat.value}</b></span>
                    {/each}
                  </span></span>{/if}
                  {#if effect.subsumed}<small>Helminth replacement · {helminthChoices.find(choice => choice.kind === effect.kind)?.from}</small>{/if}
                </span>
                {#if effect.subsumed}<i class="frame-ability-infused">H</i>{/if}
              </button>
            {/each}
          </div>
        </aside>
        <div class="frame-main-mods">
          {#if jadeHasSecondAura}
            <div class="jade-special-slots" aria-label="Jade special mod slots">
              {@render auraSlotCard(0)}
              {@render exilusSlotCard()}
              {@render auraSlotCard(1)}
            </div>
          {/if}
          <div class="slots weapon-slots-grid frame-slots-grid">
            {#each warframeSlots as slot, i}
              <div class="slot-row" class:drop-match={draggedModName && frameSlotDropFeedback(slot) === 'match'} class:drop-mismatch={draggedModName && frameSlotDropFeedback(slot) === 'mismatch'} class:drop-neutral={draggedModName && frameSlotDropFeedback(slot) === 'neutral'} role="group" aria-label={`Warframe mod slot ${i + 1}; drop a mod here`} ondragover={allowModDrop} ondrop={(event) => dropFrameMod(event, i)}>
                <div class="slot-content">
                  {#if slot.mod}
                    {@const frameMod = normalFrameMods.find(mod => mod.name === slot.mod)}
                    {#if frameMod}<ModCard mod={frameMod} rank={slot.rank} variant="equipped" equipped previewScale={interfaceScale} displayStats={frameModDisplayStats(frameMod, slot.rank)} onRemove={() => setWarframeMod(i, '')} onDragStart={(event) => startModDrag(event, frameMod.name, { area: 'warframe', index: i })} onDragEnd={endModDrag}/>{/if}
                  {:else}<div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty Warframe slot</b><small>Drop a mod here</small></div>{/if}
                  <div class="slot-options"><select use:themedSelect aria-label={`Warframe polarity ${i + 1}`} bind:value={slot.polarity} onchange={() => { saveCurrentWarframeBuild(); result = null; }}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select>{#if slot.mod}<label class="rank-control">RANK <input aria-label={`Rank for ${slot.mod}`} type="number" min="0" max={normalFrameMods.find(m => m.name === slot.mod)?.maxRank ?? 0} value={slot.rank} onchange={(e) => { slot.rank = Math.max(0, Math.min(normalFrameMods.find(m => m.name === slot.mod)?.maxRank ?? 0, Number(e.currentTarget.value) || 0)); saveCurrentWarframeBuild(); result = null; }}/></label>{/if}</div>
                </div>
              </div>
            {/each}
          </div>
        </div>
        {#if !jadeHasSecondAura}<aside class="frame-special-slots">{@render auraSlotCard(0)}{@render exilusSlotCard()}</aside>{/if}
      </div>
      <div class="ability-config">
        {#each weaponAugments as augment}
          <label class="steel-toggle"><input type="checkbox" checked={Boolean(activeWarframeAugments[augment.slot.mod])} onchange={(e) => { activeWarframeAugments = { ...activeWarframeAugments, [augment.slot.mod]: e.currentTarget.checked }; result = null; }}/><span class="switch"></span><span><b>{augment.slot.mod}</b><small>Active {augment.element} weapon infusion · {frameModStat(augment.slot, `${augment.element} Damage`)}% × Ability Strength</small></span><span class="tag">AUGMENT</span></label>
        {/each}
      </div>
      </div>
      <section class="mod-library frame-mod-library" aria-label="Available Warframe mods">
        <div class="subsection-heading"><b>MOD COLLECTION</b><small>{frameSearchStat ? `${availableFrameMods.length} mods affect ${frameSearchStat}` : `${availableFrameMods.length} available · click or drag to equip`}{#if frameSearchStat}<button type="button" class="clear-frame-filter" onclick={() => frameSearch = ''}>CLEAR FILTER</button>{/if}</small></div>
        <div class="search"><span>⌕</span><input aria-label="Search compatible Warframe mods by name or stat" placeholder="Find mods by name or stat…" bind:value={frameSearch}/><small>{availableFrameMods.length}</small></div>
        <div class="mod-library-grid" onwheel={scrollModCollection} aria-label="Warframe mod collection; scroll vertically to browse horizontally">
          {#each framePickerMods as mod (mod.name)}
            {@const alreadyEquipped = isFrameModEquipped(mod.name)}
            <ModCard {mod} rank={mod.maxRank} variant="library" previewScale={interfaceScale} displayStats={frameModDisplayStats(mod, mod.maxRank, true)} equipped={alreadyEquipped} onDragStart={(event) => startModDrag(event, mod.name)} onDragEnd={endModDrag} onActivate={() => equipFrameMod(mod.name)}/>
          {/each}
        </div>
      </section>
    </section>
    </div>
    {:else if activeScreen === 'companion' || activeScreen === 'companionWeapon'}
    <div class="build-column companion-page">
      <section class="panel companion-panel">
        <div class="companion-header">
          <label class="field"><span>COMPANION</span><select use:themedSelect aria-label="Select companion" value={companion} onchange={(event) => selectCompanion(event.currentTarget.value)}><option value="">None equipped</option>{#each data?.companions ?? [] as item}<option value={item}>{item}</option>{/each}</select></label>
          {#if activeScreen === 'companionWeapon'}<div class="companion-screen-label">{companionHasClaws ? 'CLAW WEAPON' : 'COMPANION WEAPON'}</div>{/if}
        </div>
        {#if !companion}
          <div class="companion-empty"><b>Select a companion to configure its build.</b><small>Companion mods and companion weapons are stored as separate loadouts.</small></div>
        {:else}
          <div class="companion-build-layout">
            <aside class="companion-stats panel">
              <div class="subsection-heading"><b>{companionView === 'weapon' ? companionHasClaws ? 'CLAW WEAPON' : 'WEAPON STATS' : 'COMPANION STATS'}</b><small>{companionView === 'weapon' ? companionHasClaws ? `${companion} Claws` : companionWeaponName || 'Choose a weapon' : companion}</small></div>
              {#if companionView === 'weapon' && companionHasClaws}
                <p class="fineprint">Panzer Claws are equipped by this companion. Their claw weapon profile is not included in the current Public Export catalog yet; mods and stance can be configured separately.</p>
              {:else if companionView === 'weapon' && companionWeaponProfile}
                <div class="weapon-stats-damage"><span>BASE DAMAGE</span><b>{Number(companionWeaponProfile.baseDamageTotal ?? 0).toFixed(1)}</b></div>
                {#each Object.entries(companionWeaponProfile.baseDamageByType ?? {}).filter(([, amount]) => Number(amount) > 0) as [kind, amount]}<div class="weapon-stat-row"><span>{kind}</span><b>{Number(amount).toFixed(1)}</b></div>{/each}
                <div class="weapon-stat-row"><span>Critical chance</span><b>{Number(companionWeaponProfile.criticalChance ?? 0) * 100}%</b></div><div class="weapon-stat-row"><span>Critical multiplier</span><b>{Number(companionWeaponProfile.criticalMultiplier ?? 1).toFixed(2)}×</b></div><div class="weapon-stat-row"><span>Status chance</span><b>{Number(companionWeaponProfile.statusChance ?? 0) * 100}%</b></div><div class="weapon-stat-row"><span>Fire rate</span><b>{Number(companionWeaponProfile.fireRate ?? 0).toFixed(2)}/s</b></div>
              {:else if companionView === 'weapon' && companionIsRobotic}
                <p class="fineprint">Choose the Sentinel or robotic companion weapon equipped in-game to load its stats and compatible mods.</p>
              {:else if companionProfile}
                {#if companionStatValues}<div class="frame-vitals-list"><div class="weapon-stat-row"><span>Health</span><b>{companionStatValues.health.toLocaleString()}</b></div><div class="weapon-stat-row"><span>Shield</span><b>{companionStatValues.shield.toLocaleString()}</b></div><div class="weapon-stat-row"><span>Armor</span><b>{companionStatValues.armor.toLocaleString()}</b></div><div class="weapon-stat-row"><span>Recovery Time</span><b>{companionStatValues.recoveryTime}s</b></div></div>{/if}
                {#if companionIsVulpaphyla}
                  <section class="companion-genetics" aria-label="Vulpaphyla inherited genetics">
                    <div class="subsection-heading"><b>VULPAPHYLA GENETICS</b><small>{companionGenetics.mutagens.length === 4 && companionGenetics.antigens.length === 4 ? '4×4' : `${companionGenetics.mutagens.length} mutagens · ${companionGenetics.antigens.length} antigens`}</small></div>
                    <div class="genetics-columns">
                      <fieldset><legend>MUTAGENS</legend>{#each VULPAPHYLA_MUTAGENS as item}
                        <label><input type="checkbox" checked={companionGenetics.mutagens.includes(item.name)} onchange={(event) => toggleCompanionGene('mutagens', item.name, event.currentTarget.checked)}/><span><b>{item.name}</b><small>{item.resistances.join(' + ')} resistance</small></span></label>
                      {/each}</fieldset>
                      <fieldset><legend>ANTIGENS</legend>{#each VULPAPHYLA_ANTIGENS as item}
                        <label><input type="checkbox" checked={companionGenetics.antigens.includes(item.name)} onchange={(event) => toggleCompanionGene('antigens', item.name, event.currentTarget.checked)}/><span><b>{item.name}</b><small>{item.polarity} polarity</small></span></label>
                      {/each}</fieldset>
                    </div>
                    {#if companionGeneticResistances.length}<div class="genetics-resistance"><b>RESISTANCES</b><div>{#each companionGeneticResistances as resistance}<span>{resistance.damage}<strong>{resistance.percent}%</strong></span>{/each}</div></div>{/if}
                    {#if companionGenetics.antigens.length}<div class="genetics-polarities"><b>INNATE POLARITIES</b><span>{companionGenetics.antigens.map(name => VULPAPHYLA_ANTIGENS.find(item => item.name === name)?.polarity).filter(Boolean).join(' · ')}</span></div>{/if}
                  </section>
                {/if}
                {#if companionProfile.description}<p class="fineprint">{plainGameText(companionProfile.description)}</p>{/if}
              {/if}
            </aside>
            <div class="companion-equipment">
              {#if companionView === 'weapon' && companionIsRobotic}
                <label class="field companion-stance"><span>COMPANION WEAPON</span><select use:themedSelect aria-label="Select companion weapon" value={companionWeaponName} onchange={(event) => selectCompanionWeapon(event.currentTarget.value)}><option value="">Choose companion weapon</option>{#each data?.companionWeapons ?? [] as item}<option value={item}>{item}</option>{/each}</select></label>
              {:else if companionView === 'weapon' && companionHasClaws}
                <label class="field companion-stance"><span>STANCE</span><select use:themedSelect aria-label="Claw stance" value={companionClawStance} onchange={(event) => { companionClawStance = event.currentTarget.value; saveCompanionClawBuild(); }}><option value="">Choose stance</option>{#each companionStances as stance}<option value={stance.name}>{stance.name}</option>{/each}</select></label>
              {/if}
              <div class="companion-slot-grid" class:claw-slots={companionView === 'weapon'}>
                {#each (companionView === 'weapon' ? companionClawSlots : companionSlots) as slot, index}
                  {@const collection = companionView === 'weapon' ? companionWeaponMods : companionMods}
                  {@const equipped = collection.find(mod => mod.name === slot.mod)}
                  <div class="companion-slot" class:drop-match={draggedModName && companionDropFeedback(slot) === 'match'} class:drop-mismatch={draggedModName && companionDropFeedback(slot) === 'mismatch'} class:drop-neutral={draggedModName && companionDropFeedback(slot) === 'neutral'} role="group" aria-label={`${companionView === 'weapon' ? companionHasClaws ? 'Claw' : 'Companion weapon' : 'Companion'} mod slot ${index + 1}; drop a mod here`} ondragover={allowModDrop} ondrop={(event) => dropCompanionMod(event, index)} oncontextmenu={(event) => { if (slot.mod) { event.preventDefault(); clearCompanionMod(index); } }}>
                    <div class="slot-options"><select use:themedSelect aria-label={`${companionView === 'weapon' ? 'Weapon' : 'Companion'} slot ${index + 1} polarity`} bind:value={slot.polarity} onchange={() => companionView === 'weapon' ? saveCompanionClawBuild() : saveCompanionBuild()}>{#each polarities as polarity}<option value={polarity.key}>{polarity.label}</option>{/each}</select>{#if slot.mod}<label class="rank-control">RANK <input aria-label={`Rank for ${slot.mod}`} type="number" min="0" max={equipped?.maxRank ?? 0} bind:value={slot.rank} onchange={() => companionView === 'weapon' ? saveCompanionClawBuild() : saveCompanionBuild()}/></label>{/if}</div>
                    {#if equipped}<ModCard mod={equipped} rank={slot.rank} variant="equipped" equipped previewScale={interfaceScale} onRemove={() => clearCompanionMod(index)} onDragStart={(event) => startModDrag(event, equipped.name, { area: companionView === 'weapon' ? 'companionClaws' : 'companion', index })} onDragEnd={endModDrag}/>{:else}<div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty {companionView === 'weapon' ? companionHasClaws ? 'claw' : 'weapon' : 'companion'} slot</b><small>Drop a mod here</small></div>{/if}
                  </div>
                {/each}
              </div>
            </div>
          </div>
        {/if}
      </section>
      {#if companion}
        <section class="mod-library companion-library" aria-label={companionView === 'weapon' ? companionHasClaws ? 'Claw mod collection' : 'Companion weapon mod collection' : 'Companion mod collection'}>
          <div class="subsection-heading"><b>{companionView === 'weapon' ? companionHasClaws ? 'CLAW MOD COLLECTION' : 'COMPANION WEAPON MOD COLLECTION' : 'COMPANION MOD COLLECTION'}</b><small>{visibleCompanionMods.length} available · drag to equip</small></div>
          <label class="search"><span>⌕</span><input aria-label="Search companion mods" placeholder="Find a mod…" bind:value={search}/><small>{visibleCompanionMods.length}</small></label>
          <div class="companion-mod-grid" aria-label="Available companion mods">
            {#each visibleCompanionMods as mod (mod.name)}
              {@const equipped = (companionView === 'weapon' ? companionClawSlots : companionSlots).some(slot => slot.mod === mod.name) || (companionView === 'weapon' && companionHasClaws && companionClawStance === mod.name)}
              <ModCard {mod} rank={mod.maxRank} variant="library" previewScale={interfaceScale} {equipped} onDragStart={(event) => startModDrag(event, mod.name)} onDragEnd={endModDrag} onActivate={() => { if (equipped) return; if (mod.kind === 'STANCE' && companionView === 'weapon' && companionHasClaws) { companionClawStance = mod.name; saveCompanionClawBuild(); } else { const target = companionView === 'weapon' ? companionClawSlots : companionSlots; const free = target.findIndex(slot => !slot.mod); if (free >= 0) equipCompanionMod(free, mod.name); } }}/>
            {:else}<p class="fineprint">No compatible mods match this search.</p>{/each}
          </div>
        </section>
      {/if}
    </div>
    {:else if activeScreen === 'focus'}
    <div class="build-column focus-page">
      <section class="panel">
        <label class="field"><span>ACTIVE SCHOOL</span><select use:themedSelect bind:value={focusSchool} onchange={() => { slingStrengthActive = false; result = null; }}>{#each focusSchools as school}<option>{school}</option>{/each}</select></label>
        <p class="fineprint">The selected school and its unlocked nodes are part of this scenario. Toggle a proc only when it was active for the ability cast you are modeling.</p>
      </section>
      {#if data?.focusCatalog.available && selectedFocusSchool}
        <section class="panel focus-catalog-panel">
          <div class="subsection-heading"><b>{selectedFocusSchool.name.toUpperCase()} · FOCUS TREE</b><small>{selectedFocusSchool.nodes.length} current nodes · schema v{data.focusCatalog.schemaVersion}</small></div>
          <div class="focus-data-grid">
            {#each selectedFocusSchool.nodes as node (node.nodeId)}
              {@const ranks = Array.isArray(node.publicExport.levelStats) ? node.publicExport.levelStats : []}
              <article class="focus-data-node">
                <div class="focus-data-node-heading"><b>{node.name}</b><span>{node.rankCount} ranks</span></div>
                <small>{node.branch}</small>
                {#if node.mechanics.effectClass && node.mechanics.effectClass !== 'other_focus_upgrade'}
                  <p>{node.mechanics.effectClass.replaceAll('_', ' ')}{#if node.mechanics.trigger}<span> · {node.mechanics.trigger.replaceAll('_', ' ')}</span>{/if}</p>
                {:else}
                  <p class="focus-data-unmodeled">Rank effects are sourced; mechanics not yet curated.</p>
                {/if}
                {#if ranks.length}<details><summary>Rank values</summary><ol>{#each ranks as rank, rankIndex}<li><b>Rank {rankIndex}</b><span>{(rank.stats ?? []).join(' · ')}</span></li>{/each}</ol></details>{/if}
              </article>
            {/each}
          </div>
          {#if selectedFocusSchool.artifact}<p class="fineprint">Tauron artifact: {selectedFocusSchool.artifact.name}. {selectedFocusSchool.payload.artifactModel?.modSlots ?? 6} mod slots and {selectedFocusSchool.payload.artifactModel?.arcaneSlots ?? 1} Arcane slot.</p>{/if}
        </section>
      {:else}
        <section class="panel focus-data-unavailable"><b>Focus tree data needs a schema v5 artifact.</b><p>This app is still using an older pinned data release. The v5 reader is ready; update the bundled Polaria-data release to include Focus school tables.</p></section>
      {/if}
      {#if focusSchool === 'Madurai'}
        <section class="panel focus-node-panel">
          <div class="subsection-heading"><b>MADURAI · PHOENIX TALONS</b><small>{phoenixTalonsUnlocked ? `+${currentPhoenixTalonsBonus}% physical damage` : 'Not unlocked'}</small></div>
          <div class="focus-node-controls">
            <label class="steel-toggle"><input type="checkbox" checked={phoenixTalonsUnlocked} onchange={(event) => { phoenixTalonsUnlocked = event.currentTarget.checked; result = null; }}/><span class="switch"></span><span><b>Phoenix Talons unlocked</b><small>Applies physical damage to Warframe and Exalted weapons; it does not boost damaging abilities.</small></span></label>
            <label class="field"><span>NODE RANK</span><select use:themedSelect bind:value={phoenixTalonsRank} disabled={!phoenixTalonsUnlocked} onchange={() => result = null}>{#each phoenixTalonsRanks as bonus, index}<option value={index}>Rank {index + 1} · +{bonus}% physical damage</option>{/each}</select></label>
          </div>
        </section>
        <section class="panel focus-node-panel">
          <div class="subsection-heading"><b>MADURAI · SLING STRENGTH</b><small>{slingStrengthUnlocked ? `+${currentSlingStrength.bonus}% for ${currentSlingStrength.duration}s` : 'Not unlocked'}</small></div>
          <div class="focus-node-controls">
            <label class="steel-toggle"><input type="checkbox" checked={slingStrengthUnlocked} onchange={(event) => { slingStrengthUnlocked = event.currentTarget.checked; if (!slingStrengthUnlocked) slingStrengthActive = false; result = null; }}/><span class="switch"></span><span><b>Sling Strength unlocked</b><small>Unlock this Madurai Focus node.</small></span></label>
            <label class="field"><span>NODE RANK</span><select use:themedSelect bind:value={slingStrengthRank} disabled={!slingStrengthUnlocked} onchange={() => result = null}>{#each slingStrengthRanks as rank, index}<option value={index}>Rank {index} · +{rank.bonus}% · {rank.duration}s</option>{/each}</select></label>
            <label class="steel-toggle" class:focus-effect-active={slingStrengthActive}>
              <input type="checkbox" checked={slingStrengthActive} disabled={!slingStrengthUnlocked} onchange={(event) => { slingStrengthActive = event.currentTarget.checked; result = null; }}/><span class="switch"></span><span><b>Sling Strength proc active for cast</b><small>Assumes a Chained Sling, then a switch back to the Warframe. Ability Strength is snapshotted when cast.</small></span>
            </label>
          </div>
          <div class="focus-strength-readout"><span>Ability Strength for the modeled cast</span><b>{abilityStrength}%</b></div>
        </section>
      {/if}
    </div>
    {:else if activeScreen === 'parazon'}
    <div class="build-column parazon-page">
      <section class="panel parazon-build-panel">
        <div class="subsection-heading parazon-heading"><b>PARAZON MODS</b><small>{parazonSlots.filter(slot => slot.mod).length} / 3 equipped</small></div>
        <div class="slots weapon-slots-grid parazon-slots-grid" aria-label="Parazon mod slots">
          {#each parazonSlots as slot, index}
            {@const equipped = parazonMods.find(mod => mod.name === slot.mod)}
            <div class="slot-row parazon-slot" class:slot-filled={Boolean(slot.mod)} class:drop-neutral={Boolean(draggedModName)} role="group" aria-label={`Parazon mod slot ${index + 1}; drop a Parazon mod here`} ondragover={allowModDrop} ondrop={(event) => dropParazonMod(event, index)}>
              {#if equipped}
                <div class="parazon-slot-controls"><span>SLOT {index + 1}</span>{#if equipped.maxRank > 0}<label class="rank-control">RANK <input aria-label={`Rank for ${equipped.name}`} type="number" min="0" max={equipped.maxRank} value={slot.rank} onchange={(event) => { parazonSlots[index] = { ...slot, rank: Math.max(0, Math.min(equipped.maxRank, Number(event.currentTarget.value) || 0)) }; parazonSlots = [...parazonSlots]; result = null; }}/></label>{/if}</div>
                <ModCard mod={equipped} rank={slot.rank} variant="equipped" equipped previewScale={interfaceScale} onRemove={() => clearParazonMod(index)} onDragStart={(event) => startModDrag(event, equipped.name, { area: 'parazon', index })} onDragEnd={endModDrag}/>
              {:else}
                <div class="parazon-slot-label">SLOT {index + 1}</div>
                <div class="slot-dropzone"><span class="empty-mod-mark">＋</span><b>Empty Parazon slot</b><small>Drop a Parazon mod here</small></div>
              {/if}
            </div>
          {/each}
        </div>
      </section>
      {#if powerDrainEquipped}
        <label class="steel-toggle parazon-power-drain"><input type="checkbox" checked={powerDrainReady} onchange={(event) => { powerDrainReady = event.currentTarget.checked; result = null; }}/><span class="switch"></span><span><b>Power Drain ready for next cast</b><small>Turn this on after a Mercy kill. The next modeled ability cast gets +50% Ability Strength.</small></span><span class="tag">MERCY</span></label>
      {/if}
      <section class="mod-library parazon-library" aria-label="Available Parazon mods">
        <div class="subsection-heading"><b>PARAZON MOD COLLECTION</b><small>{visibleParazonMods.length} available · click or drag to equip</small></div>
        <label class="search"><span>⌕</span><input aria-label="Search Parazon mods" placeholder="Find a Parazon mod…" bind:value={parazonSearch}/><small>{visibleParazonMods.length}</small></label>
        <div class="parazon-mod-grid" aria-label="Available Parazon mods">
          {#each visibleParazonMods as mod (mod.name)}
            {@const equipped = parazonSlots.some(slot => slot.mod === mod.name)}
            <ModCard {mod} rank={mod.maxRank} variant="library" previewScale={interfaceScale} {equipped} onDragStart={(event) => startModDrag(event, mod.name)} onDragEnd={endModDrag} onActivate={() => equipFirstParazonSlot(mod.name)}/>
          {:else}<p class="fineprint">No Parazon mods match this search.</p>{/each}
        </div>
      </section>
    </div>
    {:else if activeScreen === 'loadouts'}
    <div class="loadouts-page">
      <section class="panel loadouts-intro">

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

        <div class="target-grid">
          <label class="field"><span>WEAPON SLOT</span><select use:themedSelect value={simulationWeaponChoice} onchange={(e) => chooseSimulationWeapon(e.currentTarget.value)}><option value="primary">Primary · {loadoutWeapons.primary}</option><option value="secondary">Secondary · {loadoutWeapons.secondary}</option><option value="melee">Melee · {loadoutWeapons.melee}</option>{#each exaltedWeaponOptions as option (option.name)}<option value={`exalted:${option.name}`}>Exalted · {option.name}</option>{/each}</select></label>
          <label class="field"><span>ENEMY</span><select use:themedSelect bind:value={enemy} onchange={() => result = null}>{#each data?.enemies ?? [] as item}<option>{item}</option>{/each}</select></label>
          <label class="field"><span>ENEMY LEVEL</span><input type="number" min="1" max="999" bind:value={level} onchange={() => result = null}/></label>
        </div>
        {#if weaponProfile && weaponProfile.attackModes.length > 1}
          <label class="field compact"><span>{weaponProfile.isMelee ? 'MELEE ATTACK' : 'FIRE MODE'}</span><select use:themedSelect value={attackMode} onchange={(event) => setAttackMode(event.currentTarget.value)}>{#each weaponProfile.attackModes.filter(mode => !mode.isIncarnon || !weaponProfile?.incarnon?.requiresAdapter || currentIncarnonConfig.adapterInstalled) as mode}<option value={mode.id}>{mode.label}</option>{/each}</select></label>
          {#if selectedAttack?.forcedProcs?.length}<p class="fineprint">Guaranteed status effects: {selectedAttack.forcedProcs.join(', ')}{#if selectedAttack.backbeatForcedProcCount} · Backbeat timing adds {selectedAttack.backbeatForcedProcCount} guaranteed effects (not simulated){/if}{#if selectedAttack.ammoCostPerAttack} · {selectedAttack.ammoCostPerAttack} Backbeat charges per cast{/if}</p>{/if}
        {/if}
        <label class="steel-toggle"><input type="checkbox" bind:checked={steelPath} onchange={() => result = null}/><span class="switch"></span><span><b>Steel Path</b><small>Apply Steel Path health and shield scaling</small></span><span class="tag">OPTIONAL</span></label>
        {#if weaponProfile?.adversary}<div class="adversary-summary"><b>{weaponProfile.adversary.family} Valence bonus</b><span>{currentAdversaryWeaponConfig.element ? `${currentAdversaryWeaponConfig.element} · ${Number(currentAdversaryWeaponConfig.bonusPct).toFixed(1)}%` : 'Set on the weapon screen before calculating'}</span><small>Native damage types are included from the weapon profile.</small></div>{/if}
        {#if canPrimeSelectedTarget}<label class="steel-toggle"><input type="checkbox" checked={targetPrimed} onchange={(event) => { targetPrimed = event.currentTarget.checked; recalculateVisibleResult(); }}/><span class="switch"></span><span><b>Target primed by Molecular Prime</b><small>Apply +100% damage vulnerability (×2 damage)</small></span><span class="tag">TARGET</span></label>{/if}
        {#if hasFatalAffliction || hasConditionOverload}
          <div class="subsection-heading"><b>STATUS TYPES ON TARGET</b><small>{hasConditionOverload ? `Condition Overload adds ${conditionOverloadPctForReadout}% melee damage per selected type` : 'Fatal Affliction adds 40% direct damage per type'}</small></div>
          <p class="fineprint">These statuses are already affecting the target before the first hit. Each active type counts once for Condition Overload; new types applied during the simulation count on later hits.</p>
          <div class="include-grid">{#each conditionOverloadStatusTypes as status}<label><input aria-label={`Target status type ${status}`} type="checkbox" checked={targetStatusTypes.includes(status)} onchange={(event) => setTargetStatusType(status, event.currentTarget.checked)}/>{status}</label>{/each}</div>
        {/if}
        {#if conditionalIncarnonEffects.length > 0}
          <div class="subsection-heading"><b>INCARNON PERK CONDITIONS</b><small>Applied to this calculation only</small></div>
          <div class="include-grid">{#each conditionalIncarnonEffects as item}<label title={plainGameText(item.effect.sourceText)}><input type="checkbox" checked={currentIncarnonConfig.activeConditions.includes(item.id)} onchange={(event) => setIncarnonCondition(item.id, event.currentTarget.checked)}/>{item.option.name}: {plainGameText(item.effect.condition ?? '')}</label>{#if item.effect.stackMax}<label class="field compact"><span>{item.option.name} stacks (0–{item.effect.stackMax})</span><input type="number" min="0" max={item.effect.stackMax} value={currentIncarnonConfig.conditionStacks[item.id] ?? 0} onchange={(event) => setIncarnonConditionStacks(item.id, Number(event.currentTarget.value), item.effect.stackMax!)}/></label>{/if}{/each}</div>
        {/if}
        <div class="divider"></div>
        <div class="eyebrow">HIT CONDITIONS</div>
        <div class="segmented"><button class:active={hitZone === 'body'} onclick={() => { hitZone = 'body'; result = null; }}>Body</button><button class:active={hitZone === 'head'} onclick={() => { hitZone = 'head'; result = null; }}>Head</button></div>
        {#if hitZone === 'head'}<label class="field compact"><span>HEADSHOT MULTIPLIER <small>Editable assumption</small></span><input type="number" min="1" step="0.1" bind:value={headMultiplier} onchange={() => result = null}/></label>{/if}
        <label class="field compact"><span>CRITICAL HIT</span><select use:themedSelect bind:value={critMode} onchange={() => result = null}><option value="normal">Use weapon’s normal crit chance</option><option value="both">Show non-critical and critical</option></select></label>
        <label class="field compact"><span>SIMULATION DURATION</span><select use:themedSelect bind:value={simulationSeconds} onchange={() => result = null}><option value={5}>5 seconds</option><option value={10}>10 seconds</option><option value={20}>20 seconds</option><option value={30}>30 seconds</option></select></label>
        {#if killStackingMultishotMod}
          <label class="field compact"><span>CONSECUTIVE TARGETS</span><input type="number" min="1" max="100" bind:value={targetSequenceCount} onchange={(event) => { targetSequenceCount = Math.max(1, Math.min(100, Math.trunc(Number(event.currentTarget.value) || 1))); result = null; }}/><small>Same enemy repeats after each kill. {killStackingMultishotMod} gains one stack per kill, up to {killStackingMultishotMod === 'Galvanized Chamber' ? 5 : 4}; stacks last 20 seconds.</small></label>
        {/if}
        <div class="divider"></div><div class="eyebrow">INCLUDE IN THIS CALCULATION</div>
        <div class="include-grid"><label><input type="checkbox" bind:checked={includeFrameMods} onchange={() => result = null}/> Warframe mods, passives & Ability Strength</label><label><input type="checkbox" bind:checked={includeAbilities} onchange={() => result = null}/> Active ability buffs</label><label><input type="checkbox" bind:checked={includeAuras} onchange={() => result = null}/> Aura effects</label><label><input type="checkbox" bind:checked={includeShards} onchange={() => result = null}/> Archon Shards</label><label><input type="checkbox" bind:checked={includeArcanes} onchange={() => result = null}/> Warframe Arcanes</label><label><input type="checkbox" bind:checked={includeCompanionEffects} onchange={() => result = null}/> Companion effects</label></div>
        {#if activeAbilities.some(effect => effect.kind !== 'none' && effect.kind !== 'molecularPrime')}
          <div class="ability-buff-controls">
            <div class="eyebrow">MODELED ABILITY BUFFS</div>
            {#each activeAbilities as effect, i}
              {@const configuredAbility = abilityForTile(effect, i)}
              {#if effect.kind !== 'none' && effect.kind !== 'molecularPrime'}
                <label class="steel-toggle"><input type="checkbox" checked={effect.active} onchange={(event) => { activeAbilities[i].active = event.currentTarget.checked; saveCurrentWarframeBuild(); result = null; }}/><span class="switch"></span><span><b>{configuredAbility?.abilityName ?? helminthChoices.find(choice => choice.kind === effect.kind)?.name ?? ('Ability ' + (i + 1))}</b><small>Include its modeled effect in damage calculations.</small></span><span class="tag">BUFF</span></label>
              {/if}
            {/each}
          </div>
        {/if}
        {#if import.meta.env.DEV}<label class="developer-capture"><input aria-label="Capture detailed developer trace" type="checkbox" bind:checked={developerTraceCapture} onchange={() => { result = null; developerTraceEntries = []; developerTraceMessage = ''; }}/><span><b>Capture detailed developer trace</b><small>Include per-hit damage factors and target state in the result.</small></span></label>{/if}
        <button class="calculate" disabled={!data || loading || Boolean(weaponProfile?.adversary && !currentAdversaryWeaponConfig.element)} onclick={calculate}>{loading ? 'Calculating…' : 'Calculate first hit'}<span>↗</span></button>
      </section>

      <section class="panel results-panel">
        <div class="panel-heading"><div><div class="eyebrow">03 / READOUT</div><h3>Damage preview</h3></div><span class="readout-dot"></span></div>
        {#if result}
          {#if result.critComparison}
            <div class="crit-comparison"><div><span>NON-CRITICAL</span><b>{Math.round(result.critComparison.nonCrit).toLocaleString()}<small>damage</small></b></div><div><span>CRITICAL</span><b>{Math.round(result.critComparison.critical).toLocaleString()}<small>damage</small></b></div></div>
            {#if result.critComparison.attackNonCrit !== undefined && result.critComparison.attackCritical !== undefined}
              <div class="heavy-attack-total"><span>TWO-WAVE HEAVY ATTACK TOTAL</span><b>{Math.round(result.critComparison.attackNonCrit).toLocaleString()} <small>non-critical</small><i>·</i> {Math.round(result.critComparison.attackCritical).toLocaleString()} <small>critical</small></b><p>Each wave rolls its own critical hit and status effects. A real heavy attack can land between these all-hit outcomes.</p></div>
            {/if}
          {:else}
            <div class="damage-number">{Math.round(firstHit).toLocaleString()}<small>damage</small></div>
          {/if}
          <div class="result-caption">Simulated {Number(result.case?.attackProfile?.exaltedHeavyWaveCount ?? 1) > 1 ? 'one heavy-attack wave' : result.case?.attackProfile?.isContinuousBeam ? 'first beam tick' : weaponProfile?.isMelee ? 'melee hit' : 'first hit'} · target starts with no status stacks · {result.case?.attackProfile?.label ?? hitZone} · {hitZone}{Number(result.case?.attackProfile?.exaltedHeavyWaveCount ?? 1) > 1 ? ` · ${result.case.attackProfile.exaltedHeavyWaveCount} waves per heavy attack` : ''}{result.case?.simulationParams?.heavyAttackComboMultiplier > 1 ? ` · ${result.case.simulationParams.heavyAttackComboMultiplier}× combo` : ''} · {critMode === 'normal' ? 'normal crit roll' : 'non-critical and critical hits'}</div>
          {#if simulationReadout}
            <section class="combat-readout" aria-label="Combat simulation results">
              <div class="combat-heading"><div><div class="field-label">FULL COMBAT SIMULATION</div><b>{simulationReadout.duration}s{targetSequenceCount > 1 ? ` · up to ${targetSequenceCount} targets` : ' on target'}</b></div><span>{simulationReadout.samples} runs</span></div>
              <div class="combat-summary"><div><small>AVERAGE DAMAGE / SEC</small><b>{Math.round(simulationReadout.dps).toLocaleString()}</b></div><div><small>TOTAL DAMAGE</small><b>{Math.round(simulationReadout.total).toLocaleString()}</b></div>{#if result.case?.attackProfile?.isHeavyAttack && Number(result.case?.weaponStats?.[0]?.lifeStealOnHeavyAttackPct ?? 0) > 0}<div><small>POTENTIAL HEALING</small><b>{Math.round(simulationReadout.totalHealing).toLocaleString()}</b></div>{/if}<div><small>{targetSequenceCount > 1 ? 'AVERAGE TARGETS KILLED' : 'TIME TO KILL'}</small><b>{targetSequenceCount > 1 ? `${simulationReadout.targetsKilled.toFixed(1)} / ${targetSequenceCount}` : `${simulationReadout.kills}/${simulationReadout.samples} killed`}</b></div></div>
              {#if killStackingMultishotMod}<p class="simulation-note">{killStackingMultishotMod}: {simulationReadout.killTriggeredMultishotStacks.toFixed(1)} average stacks at the end of the sequence (each stack decays after 20 seconds without a kill).</p>{/if}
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
                {#if calculation.appliedAbilityBaseDamage > 0}<div class="calc-step"><b>2 · Apply Exalted Blade rank and Ability Strength</b><code>{calculation.appliedAbilityBaseDamage.toFixed(0)} rank {calculation.appliedAbilityBaseDamage >= 250 ? '3' : calculation.appliedAbilityBaseDamage >= 200 ? '2' : calculation.appliedAbilityBaseDamage >= 125 ? '1' : '0'} ability damage → {calculation.attackBase.toFixed(2)} heavy-attack base × {calculation.abilityStrength.toFixed(2)} Ability Strength = {calculation.abilityScaledBase.toFixed(2)}</code><small>Ability Strength multiplies Exalted Blade damage separately from weapon damage mods.</small></div>{/if}
                {#if calculation.valenceElement}<div class="calc-step"><b>{calculation.appliedAbilityBaseDamage > 0 ? '3' : '2'} · Add {weaponProfile?.adversary?.family} Valence bonus</b><code>{calculation.attackBase.toFixed(2)} × {calculation.valenceBonusPct.toFixed(1)}% = {calculation.valenceBaseDamage.toFixed(2)} {calculation.valenceElement} base damage</code><small>The bonus is part of weapon base damage, so weapon elemental mods scale from it.</small></div>{/if}
                <div class="calc-step"><b>{(calculation.valenceElement ? 3 : 2) + (calculation.appliedAbilityBaseDamage > 0 ? 1 : 0)} · Apply base damage mods</b><code>{(calculation.abilityScaledBase + calculation.valenceBaseDamage * calculation.abilityStrength).toFixed(2)} × {calculation.baseDamageFactor.toFixed(3)} = {calculation.moddedBase.toFixed(2)} modded base damage</code><small>{calculation.damageBonusPct >= 0 ? '+' : ''}{calculation.damageBonusPct.toFixed(1)}% from equipped weapon and loadout damage bonuses.</small></div>
                {#if result.case?.loadoutBonusEffects?.length}<div class="calc-step"><b>Active loadout effects</b>{#each result.case.loadoutBonusEffects as effect}<code>{effect.source}: {#if effect.kind === 'corrosiveStatusStackBonus'}+{Number(effect.value).toFixed(0)} maximum Corrosive stacks{:else}{effect.value > 0 ? '+' : ''}{Number(effect.value).toFixed(1)}% {effect.kind}{effect.element ? ` · ${effect.element}` : ''}{/if}</code>{/each}<small>Corrosive stack bonuses raise the maximum stack count; they do not pre-apply Corrosive procs. Ability effects use configured Ability Strength and active state.</small></div>{/if}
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
                  <div class="calc-step"><b>Immediate Electricity proc</b><code>(modded-base seed + 1) × 0.5 × Electricity, faction, status, and hit multipliers = {calculation.predictedProc.toFixed(2)} after target defenses</code><small>The Wiki's tick accumulator adds its fixed +1 before the status coefficient; faction damage, matching Electricity bonuses, and status damage bonuses then scale the proc.</small></div>
                {/if}
              </div>
            </details>
          {/if}
          {#if import.meta.env.DEV && developerTraceCapture && developerTraceEntries.length}
            <details class="developer-trace">
              <summary>Developer trace · exact request and engine events</summary>
              <p class="fineprint">Includes the exact UI request, the prepared engine case, and the selected deterministic run’s per-hit/status log. Copy this JSON when reporting a calculation mismatch.</p>
              <div class="developer-trace-controls">
                {#if developerTraceEntries.length > 1}
                  <label><span>SIMULATION CALL</span><select use:themedSelect aria-label="Developer trace simulation call" value={String(selectedDeveloperTrace)} onchange={(event) => { selectedDeveloperTrace = Number(event.currentTarget.value); selectedDeveloperTraceRun = 0; }}>
                    {#each developerTraceEntries as entry, index}<option value={index}>{entry.label}</option>{/each}
                  </select></label>
                {/if}
                {#if developerTraceRuns.length > 1}
                  <label><span>RUN</span><select use:themedSelect aria-label="Developer trace run" value={String(selectedDeveloperTraceRun)} onchange={(event) => { selectedDeveloperTraceRun = Number(event.currentTarget.value); }}>
                    {#each developerTraceRuns as run, index}<option value={index}>Run {index + 1} · seed {run.seed}</option>{/each}
                  </select></label>
                {/if}
                <button type="button" onclick={copyDeveloperTrace}>Copy trace JSON</button>
              </div>
              {#if developerTraceMessage}<p class="developer-trace-message" role="status">{developerTraceMessage}</p>{/if}
              <pre aria-label="Developer trace JSON">{developerTraceText}</pre>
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
  {#if shardEditorOpen}
    <div class="riven-editor-backdrop" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) shardEditorOpen = false; }}>
      <dialog open class="riven-editor shard-editor" aria-modal="true" aria-label="Configure Archon Shards" onkeydown={(event) => { if (event.key === 'Escape') shardEditorOpen = false; }}>
        <header><div><div class="eyebrow">WARFRAME LOADOUT</div><h2>Archon Shards</h2></div><button class="riven-editor-close" aria-label="Close Archon Shards" onclick={() => shardEditorOpen = false}>×</button></header>
        <div class="riven-editor-body">
          <p class="fineprint">Choose a shard color, its upgrade, and whether that shard is Tauforged.</p>
          <div class="shard-slots">
            {#each shards as shard, i}
              <div class="shard-row">
                <select use:themedSelect class="shard-color-control" aria-label={`Archon shard ${i + 1} color`} value={shard.color} onchange={(event) => setShardColor(shard, event.currentTarget.value)}>
                  <option value="">Choose color…</option>
                  {#each shardColors as color}<option value={color.value}>{color.label}</option>{/each}
                </select>
                <select use:themedSelect class="shard-upgrade-control" aria-label={`Archon shard ${i + 1} upgrade`} bind:value={shard.effect} disabled={!shard.color} onchange={() => result = null}>
                  <option value="none">Choose upgrade…</option>
                  {#each (shardPowerups[shard.color] ?? []) as option}<option value={option.value}>{option.label} · {shard.tauforged ? option.tauforgedBonus : option.normalBonus}</option>{/each}
                </select>
                <label class="shard-tau steel-toggle">
                  <input type="checkbox" bind:checked={shard.tauforged} disabled={!shard.color} onchange={(event) => { result = null; const row = event.currentTarget.closest('.shard-row'); requestAnimationFrame(() => row?.querySelector<HTMLSelectElement>('.shard-upgrade-control')?.dispatchEvent(new Event('change', { bubbles: true }))); }}/>
                  <span class="switch" aria-hidden="true"></span><span><b>Tauforged</b></span>
                </label>
                {#if shard.effect === 'violetMeleeCrit'}{@const maxEnergy = maxEnergyForScenario()}<p class="shard-energy">Max Energy {Number.isInteger(maxEnergy) ? maxEnergy : maxEnergy.toFixed(1)}: {maxEnergy > 500 ? 'double bonus active' : 'base bonus'}.</p>{/if}
              </div>
            {/each}
          </div>
        </div>
        <footer><span>Changes apply to this Warframe loadout.</span><button class="riven-editor-done" onclick={() => shardEditorOpen = false}>Done</button></footer>
      </dialog>
    </div>
  {/if}
  {#if frameArcaneEditorOpen}
    <div class="riven-editor-backdrop" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) frameArcaneEditorOpen = false; }}>
      <dialog open class="riven-editor frame-arcane-editor" aria-modal="true" aria-label="Configure Warframe Arcanes" onkeydown={(event) => { if (event.key === 'Escape') frameArcaneEditorOpen = false; }}>
        <header><div><div class="eyebrow">WARFRAME LOADOUT</div><h2>Warframe Arcanes</h2></div><button class="riven-editor-close" aria-label="Close Warframe Arcanes" onclick={() => frameArcaneEditorOpen = false}>×</button></header>
        <div class="riven-editor-body">
          <p class="fineprint">Choose up to two Arcanes. Turn on a modeled effect when its buff is active.</p>
          <div class="arcane-slots frame-arcane-slots">
            {#each frameArcanes as arcane, i}
              <div class="arcane-row"><span class="slot-index">{i + 1}</span><select use:themedSelect aria-label={`Warframe arcane ${i + 1}`} bind:value={arcane.name} onchange={() => result = null}>{#each arcaneChoices as choice}<option value={choice.value}>{choice.label}</option>{/each}</select>{#if arcane.name === 'arcaneBattery'}<label class="rank-control">RANK <input aria-label={`Arcane Battery rank ${i + 1}`} type="number" min="0" max="5" bind:value={arcane.rank} oninput={() => result = null}/></label><span class="fineprint">Passive: +0.05–0.30 Max Energy per Armor, up to 1,000.</span>{:else}<label class="shard-tau"><input type="checkbox" bind:checked={arcane.active} disabled={arcane.name === 'none' || arcane.name === 'other'} onchange={() => result = null}/> Buff active</label>{/if}</div>
            {/each}
          </div>
        </div>
        <footer><span>Changes apply to this Warframe loadout.</span><button class="riven-editor-done" onclick={() => frameArcaneEditorOpen = false}>Done</button></footer>
      </dialog>
    </div>
  {/if}
  {#if abilityEditorSlot !== null}
    {@const editorEffect = activeAbilities[abilityEditorSlot]}
    {@const editorNativeAbility = baseAbilitySlots[abilityEditorSlot]}
    {@const editorAbility = abilityForTile(editorEffect, abilityEditorSlot)}
    <div class="riven-editor-backdrop" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) abilityEditorSlot = null; }}>
      <dialog open class="riven-editor ability-editor" aria-modal="true" aria-label="Configure Warframe ability" onkeydown={(event) => { if (event.key === 'Escape') abilityEditorSlot = null; }}>
        <header><div><div class="eyebrow">WARFRAME ABILITY {abilityEditorSlot + 1}</div><h2>{editorAbility?.abilityName ?? editorNativeAbility?.abilityName ?? `Ability ${abilityEditorSlot + 1}`}</h2></div><button class="riven-editor-close" aria-label="Close ability settings" onclick={() => abilityEditorSlot = null}>×</button></header>
        <div class="riven-editor-body">
          <div class="ability-editor-summary">
            {#if abilityIconUrl(editorAbility)}<img src={abilityIconUrl(editorAbility)} alt="" onerror={(event) => event.currentTarget.setAttribute('hidden', '')}/>{/if}
            <p><RichGameText text={editorAbility?.description ?? editorNativeAbility?.description ?? 'Ability details are not available.'}/></p>
          </div>
          <label class="field"><span>HELMINTH ABILITY</span><select use:themedSelect aria-label="Choose a Helminth ability" value={editorEffect.subsumed ? editorEffect.kind : 'native'} onchange={(event) => setAbilityReplacement(abilityEditorSlot ?? 0, event.currentTarget.value)}>
            <option value="native">Keep {editorNativeAbility?.abilityName ?? 'native ability'}</option>
            {#each helminthChoices as choice}<option value={choice.kind} disabled={!canInfuseInSlot(choice.kind, abilityEditorSlot ?? 0) || abilityEffectKind(editorNativeAbility?.abilityName ?? '') === choice.kind}>{choice.name} · {choice.from}</option>{/each}
          </select></label>
          {#if editorEffect.subsumed}<p class="fineprint">This slot uses {helminthChoices.find(choice => choice.kind === editorEffect.kind)?.name} from {helminthChoices.find(choice => choice.kind === editorEffect.kind)?.from}. Only one Helminth ability can be equipped at a time.</p>{/if}
          {#if editorEffect.kind === 'molecularPrime'}<p class="fineprint">Primed target is configured in the damage simulation target settings.</p>
          {:else if editorEffect.kind !== 'none'}
            {#if editorEffect.kind === 'vexArmor'}<label class="field compact"><span>FURY STACKS (%)</span><input type="number" min="0" max={editorEffect.subsumed ? 137.5 : 275} step="0.1" bind:value={editorEffect.stacks} onchange={() => { saveCurrentWarframeBuild(); result = null; }}/></label>{/if}
          {:else}<p class="fineprint">This ability is recorded, but has no modeled weapon damage effect.</p>{/if}
        </div>
        <footer><span>Changes are saved with this Warframe loadout.</span><button class="riven-editor-done" onclick={() => abilityEditorSlot = null}>Done</button></footer>
      </dialog>
    </div>
  {/if}
  {#if rivenEditorOpen}
    <div class="riven-editor-backdrop" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) rivenEditorOpen = false; }}>
      <dialog open class="riven-editor" aria-modal="true" aria-label="Edit Riven stats" onkeydown={(event) => { if (event.key === 'Escape') rivenEditorOpen = false; }}>
        <header><div><div class="eyebrow">RIVEN MOD</div><h2>Edit {weapon} Riven</h2></div><button class="riven-editor-close" aria-label="Close Riven editor" onclick={() => rivenEditorOpen = false}>×</button></header>
        <div class="riven-editor-body">
          <div class="riven-meta">
            <label>RIVEN RANK <input aria-label="Riven rank" type="number" min="0" max="8" value={currentRiven.rank} onchange={(e) => { const rank = Math.max(0, Math.min(8, Number(e.currentTarget.value) || 0)); updateRiven({ rank }); if (rivenCardIndex >= 0) { slots[rivenCardIndex] = { ...slots[rivenCardIndex], rank }; saveCurrentWeaponBuild(); } }}/></label>
            <label>RIVEN POLARITY <select use:themedSelect value={currentRiven.modPolarity} onchange={(e) => updateRiven({ modPolarity: e.currentTarget.value })}><option value="">Select polarity</option><option value="AP_ATTACK">Madurai</option><option value="AP_DEFENSE">Vazarin</option><option value="AP_TACTIC">Naramon</option></select></label>
            <label>SLOT POLARITY <select use:themedSelect value={currentRiven.slotPolarity} onchange={(e) => { updateRiven({ slotPolarity: e.currentTarget.value }); if (rivenCardIndex >= 0) { slots[rivenCardIndex] = { ...slots[rivenCardIndex], polarity: e.currentTarget.value }; saveCurrentWeaponBuild(); } }}>{#each polarities as p}<option value={p.key}>{p.label}</option>{/each}</select></label>
            <span class="riven-drain">Capacity drain <b>{rivenDrain(currentRiven)}</b></span>
          </div>
          {#each currentRiven.traits as trait, i}
            {@const stat = rivenStats.find(item => item.id === trait.statId)}
            <div class="riven-trait">
              <label><span>ATTRIBUTE</span><select use:themedSelect aria-label={`Riven attribute ${i + 1}`} value={trait.statId} onchange={(e) => updateRivenTrait(i, { statId: e.currentTarget.value })}>{#each rivenStats as option}<option value={option.id} disabled={!rivenStatCanRoll(option, trait.negative) || currentRiven.traits.some((other, j) => j !== i && other.statId === option.id)}>{option.name}{!rivenStatCanRoll(option, trait.negative) ? (option.supported ? ' · not available on this weapon' : ' · not calculated') : ''}</option>{/each}</select></label>
              <label><span>DISPLAYED VALUE</span><input aria-label={`Riven value ${i + 1}`} type="number" step="0.1" value={trait.value} onchange={(e) => updateRivenTrait(i, { value: Number(e.currentTarget.value) || 0 })}/></label>
              <span class="riven-sign">{trait.negative ? 'Negative stat' : 'Positive stat'}</span>
              <button class="clear" aria-label="Remove Riven attribute" onclick={() => updateRiven({ traits: currentRiven.traits.filter((_, index) => index !== i) })}>×</button>
            </div>
            {#if stat && !stat.supported}<p class="fineprint">{stat.name} is recorded, but this attribute does not change the current damage simulation.</p>{/if}
          {/each}
          <div class="riven-actions"><button class="add-buff" onclick={() => addRivenTrait(false)} disabled={currentRiven.traits.filter(t => !t.negative).length >= 3}>Add positive attribute</button><button class="add-buff" onclick={() => addRivenTrait(true)} disabled={currentRiven.traits.some(t => t.negative)}>Add negative attribute</button></div>
          <p class="fineprint">Enter the Riven’s displayed values directly. Weapon-specific disposition was removed in Update 44.1.3; values are not randomly generated. Supported damage effects apply to the simulation; utility attributes remain visible but are not yet modeled.</p>
        </div>
        <footer><span>Changes apply to this weapon’s damage calculation.</span><button class="riven-editor-done" onclick={() => rivenEditorOpen = false}>Done</button></footer>
      </dialog>
    </div>
  {/if}
  {#if incarnonEditorOpen && weaponProfile?.incarnon && (!weaponProfile.incarnon.requiresAdapter || currentIncarnonConfig.adapterInstalled)}
    <div class="riven-editor-backdrop" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) incarnonEditorOpen = false; }}>
      <dialog open class="riven-editor incarnon-editor" aria-modal="true" aria-label="Edit Incarnon Genesis settings" onkeydown={(event) => { if (event.key === 'Escape') incarnonEditorOpen = false; }}>
        <header><div><div class="eyebrow">INCARNON GENESIS</div><h2>{weaponProfile.incarnon.adapterName} settings</h2></div><button class="riven-editor-close" aria-label="Close Incarnon settings" onclick={() => incarnonEditorOpen = false}>×</button></header>
        <div class="riven-editor-body">
          <p class="fineprint">Choose one installed evolution perk for each tier. Selections are saved with this weapon and used by the damage calculation.</p>
          <div class="subsection-heading"><b>INCARNON EVOLUTIONS</b><small>One perk per unlocked tier</small></div>
          {#each ['2', '3', '4', '5'] as tier}
            {#if (weaponProfile.incarnon.evolutions[tier] ?? []).length > 0}
              <label class="field compact incarnon-evolution-field"><span>EVOLUTION {['', 'I', 'II', 'III', 'IV', 'V'][Number(tier)]}</span><select use:themedSelect value={evolutionSelection(tier)} onchange={(event) => setEvolutionSelection(tier, event.currentTarget.value)}><option value="">No perk selected</option>{#each weaponProfile.incarnon.evolutions[tier] as perk}<option value={perk}>{perk}</option>{/each}</select></label>
            {/if}
          {/each}
          {#if !weaponProfile.incarnon.hasFormModes}<p class="fineprint">The current Wiki weapon module has no transformed attack profile for this melee weapon. Evolution options are listed, but Incarnon-form damage cannot be calculated from this snapshot.</p>{/if}
          {#if selectedEvolutionOptions.length > 0}<details class="calculation-breakdown"><summary>Selected evolution effects</summary>{#each selectedEvolutionOptions as option}<p class="fineprint"><b>{option.name}</b> · <RichGameText text={option.description}/></p>{#each option.effects as effect}<p class="fineprint">{#if supportedIncarnonEffectKinds.has(effect.kind)}Applied by simulator: {:else}Cataloged only: {/if}<RichGameText text={effect.sourceText}/></p>{/each}{/each}</details>{/if}
          {#each weaponProfile.incarnon.notes as note}<p class="fineprint">{note}</p>{/each}
        </div>
        <footer><span>Changes apply to this weapon’s damage calculation.</span><button class="riven-editor-done" onclick={() => incarnonEditorOpen = false}>Done</button></footer>
      </dialog>
    </div>
  {/if}
  {#if arcanePickerOpen}
    <div class="arcane-picker-backdrop">
      <div class="arcane-picker" role="dialog" aria-modal="true" aria-label="Choose a weapon Arcane" tabindex="0" onkeydown={(event) => { if (event.key === 'Escape') arcanePickerOpen = false; }}>
        <header><div><div class="eyebrow">WEAPON ARCANE</div><h2>Choose an Arcane</h2></div><button class="arcane-picker-close" aria-label="Close Arcane picker" onclick={() => arcanePickerOpen = false}>×</button></header>
        <div class="arcane-picker-body">
          <div class="arcane-picker-list" aria-label="Compatible Arcanes">
            <button class:chosen={arcanePreviewName === 'none'} onclick={() => arcanePreviewName = 'none'}><img class="arcane-glyph" src={emptyArcaneIcon} alt=""/><span><b>Empty Arcane slot</b><small>Remove the selected Arcane</small></span></button>
            {#each compatibleWeaponArcanes as arcane}
              <button class:chosen={arcanePreviewName === arcane.name} onclick={() => arcanePreviewName = arcane.name}><img class="arcane-glyph" src={weaponArcaneIcon(arcane.name)} alt=""/><span><b>{arcane.name}</b><small>{weaponArcaneModeled(arcane) ? 'Effect supported by the current model' : 'Saved in builds; effect not modeled yet'}</small></span></button>
            {/each}
          </div>
          <aside class="arcane-picker-details">
            {#if previewWeaponArcane}
              <img class="arcane-detail-icon" src={weaponArcaneIcon(previewWeaponArcane.name)} alt=""/><h3>{previewWeaponArcane.name}</h3>
              <p><RichGameText text={(previewWeaponArcane.rankStats[Math.min(currentWeaponArcane.rank, previewWeaponArcane.rankStats.length - 1)] ?? []).join(' ') || 'No rank description available.'}/></p>
              <div class="arcane-rank-list"><b>RANK EFFECTS</b>{#each previewWeaponArcane.rankStats as stats, index}<div><span>Rank {index}</span><RichGameText text={stats.join(' ') || '—'}/></div>{/each}</div>
            {:else}<div class="arcane-picker-empty"><span>＋</span><b>Select an Arcane to view its stats</b></div>{/if}
          </aside>
        </div>
        <footer><span>{compatibleWeaponArcanes.length} compatible Arcanes</span><button class="arcane-equip" onclick={() => { updateWeaponArcane({ name: arcanePreviewName || 'none', stacks: 0 }); arcanePickerOpen = false; }}>Equip selected</button></footer>
      </div>
    </div>
  {/if}
</main>
</div>

<style>
  :global(*){box-sizing:border-box} :global(body){margin:0;background:var(--app-bg);color:var(--app-text);font-family:Inter,ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;font-size:14px;color-scheme:dark} :global(button),:global(input),:global(select){font:inherit;color-scheme:dark}
  main{width:100%;max-width:none;margin:0;padding:0 12px}.topbar{height:56px;padding:0 4px;border-bottom:1px solid var(--app-line-soft);display:flex;align-items:center;justify-content:space-between}.brand{display:flex;align-items:center;gap:12px}.mark{width:34px;height:34px;border:1px solid var(--app-accent);color:var(--app-accent);display:grid;place-items:center;font-weight:800;font-size:18px;transform:rotate(45deg)}.mark::first-letter{transform:rotate(-45deg)}.eyebrow{font-size:10px;font-weight:800;letter-spacing:1.55px;color:var(--app-accent)}.brand h1{font-size:15px;margin:3px 0 0;letter-spacing:.1px}.status{color:var(--app-muted);font-size:11px;display:flex;align-items:center;gap:9px}.pulse,.readout-dot{height:7px;width:7px;background:var(--app-accent);border-radius:50%;box-shadow:0 0 12px color-mix(in srgb, var(--app-accent) 50%, transparent)}.separator{color:var(--app-line)}.layout{display:grid;grid-template-columns:1.02fr .98fr;gap:17px;align-items:start}.panel{background:var(--ed-panel);border:1px solid var(--app-line-soft);border-radius:var(--app-radius);padding:21px}.panel-heading{display:flex;justify-content:space-between;align-items:center;margin-bottom:20px}.panel-heading h3{margin:5px 0 0;font-size:17px;font-weight:600}.field{display:flex;flex-direction:column;gap:8px;margin-bottom:16px}.field>span,.field-label{font-size:10px;letter-spacing:1.1px;font-weight:750;color:var(--app-muted)}.field select,.field input,.rank-control input,.search input{color:var(--app-text);background:var(--app-control);border:1px solid var(--app-line);border-radius:var(--app-radius);padding:10px 11px;outline:none;min-width:0}.field select option{background:var(--app-control);color:var(--app-text)}.field select:focus,.field input:focus{border-color:var(--app-focus);box-shadow:0 0 0 1px color-mix(in srgb, var(--app-focus) 45%, transparent)}.steel-toggle small{display:block;color:var(--app-muted);font-size:11px;margin-top:4px}.capacity-input{display:flex;align-items:center;gap:12px}.capacity-input b{font-size:13px;color:var(--app-accent)}.capacity-input i{font-style:normal;color:var(--app-muted);font-weight:500}.catalyst-toggle{height:42px;display:flex;align-items:center;gap:9px;color:var(--app-text);font-size:11px}.tag{border:1px solid var(--app-line);border-radius:var(--app-radius);color:var(--app-muted);padding:4px 6px;font-size:9px;font-weight:800;letter-spacing:.8px}.slots{display:grid;gap:7px}.slot-row{display:flex;gap:9px;align-items:stretch}.slot-index{width:28px;display:grid;place-items:center;font-size:10px;color:var(--app-muted);border:1px solid var(--app-line-soft);border-radius:var(--app-radius)}.slot-content{flex:1;min-width:0;display:grid;gap:5px}.slot-options{display:flex;gap:6px;align-items:center;min-height:29px}.slot-options select{padding:6px 8px;font-size:11px;color:var(--app-text)}.rank-control{margin-left:auto;color:var(--app-muted);font-size:9px;letter-spacing:.7px;display:flex;align-items:center;gap:6px}.rank-control input{width:48px;padding:5px 6px;font-size:11px}.clear{background:none;border:0;color:var(--app-muted);font-size:18px;cursor:pointer;padding:0 7px}.search{margin-top:13px;border:1px solid var(--app-line);background:var(--app-control);border-radius:var(--app-radius);display:flex;align-items:center;padding:0 9px;gap:8px;color:var(--app-muted)}.search input{border:0;background:none;flex:1;padding:9px 0;font-size:12px}.search small{font-size:10px;color:var(--app-muted)}.fineprint{font-size:10px;line-height:1.55;color:var(--app-muted);margin:12px 0 0}.right-column{display:grid;gap:17px}.target-grid{display:grid;grid-template-columns:1.1fr 1fr .45fr;gap:12px}.steel-toggle{display:flex;align-items:center;gap:9px;padding:10px;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:var(--app-radius);cursor:pointer}.steel-toggle input{display:none}.switch{width:25px;height:14px;border-radius:10px;background:var(--app-line);position:relative;transition:.15s}.switch:after{content:"";position:absolute;left:2px;top:2px;width:10px;height:10px;background:var(--app-text);border-radius:50%;transition:.15s}.steel-toggle input:checked+.switch{background:color-mix(in srgb, var(--app-accent) 30%, var(--app-bg))}.steel-toggle input:checked+.switch:after{left:13px;background:var(--app-accent)}.steel-toggle b{font-size:12px}.steel-toggle .tag{margin-left:auto}.divider{height:1px;background:var(--ui-divider);margin:18px 0}.segmented{display:flex;background:var(--app-control);padding:3px;border:1px solid var(--app-line-soft);border-radius:var(--app-radius);margin:9px 0 14px}.segmented button{flex:1;background:transparent;border:0;color:var(--app-muted);padding:8px;border-radius:2px;font-size:12px;cursor:pointer}.segmented button.active{background:color-mix(in srgb, var(--app-accent) 14%, var(--app-bg));color:var(--app-text)}.compact{margin:12px 0}.compact>span{display:flex;justify-content:space-between}.compact>span small{font-size:10px;letter-spacing:0;color:var(--app-muted);font-weight:500}.compact input,.compact select{padding:9px 10px}.calculate{width:100%;border:1px solid var(--app-line);background:var(--app-accent);color:var(--ed-bg);border-radius:var(--app-radius);padding:12px 14px;text-align:left;font-weight:750;font-size:12px;cursor:pointer;margin-top:4px}.calculate span{float:right;font-size:15px;line-height:12px}.calculate:disabled{opacity:.65;cursor:default}.results-panel{min-height:300px}.results-panel .panel-heading{margin-bottom:13px}.empty-result{min-height:210px;border:1px dashed var(--app-line);border-radius:var(--app-radius);display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:20px}.crosshair{font-size:27px;color:var(--app-accent);margin-bottom:9px}.empty-result b{font-size:14px}.empty-result p{max-width:230px;color:var(--app-muted);font-size:11px;line-height:1.6}.damage-number{font-size:45px;font-weight:650;letter-spacing:-2px;color:var(--app-accent);display:flex;align-items:baseline;gap:9px}.damage-number small{font-size:11px;letter-spacing:.6px;text-transform:uppercase;color:var(--app-muted);font-weight:600}.result-caption{font-size:11px;color:var(--app-muted);margin-top:1px}.stat-grid{display:grid;grid-template-columns:1fr 1fr;border-top:1px solid var(--ui-divider);border-bottom:1px solid var(--ui-divider);margin:17px 0}.stat{padding:11px 7px;border-bottom:1px solid var(--ui-divider)}.stat:nth-child(odd){border-right:1px solid var(--ui-divider)}.stat:nth-child(n+3){border-bottom:0}.stat span{font-size:9px;letter-spacing:.9px;color:var(--app-muted);font-weight:750}.stat b{display:block;font-size:17px;margin-top:4px;font-weight:550}.stat i{font-size:11px;color:var(--app-muted);font-style:normal;margin-left:3px}.damage-types{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin:14px 0}.damage-types .field-label{grid-column:1/-1}.damage-types span{display:flex;justify-content:space-between;color:var(--app-text);font-size:11px}.damage-types b{color:var(--app-text);font-weight:550}details{border-top:1px solid var(--ui-divider);padding-top:12px;color:var(--app-text);font-size:11px}summary{cursor:pointer}details ul{padding-left:17px;color:var(--app-muted);line-height:1.6}.error{background:color-mix(in srgb, var(--ed-danger) 18%, var(--app-bg));border:1px solid var(--ed-danger);color:var(--ed-fg);border-radius:var(--app-radius);padding:11px 13px;margin:0 0 15px;font-size:11px}.loading{color:var(--app-muted);font-size:12px;padding:8px 0 18px}
  .catalyst-toggle label{display:flex;align-items:center;gap:5px;color:#818686;font-size:8px;letter-spacing:.6px}.catalyst-toggle label input[type=number]{width:38px;background:var(--app-control);border:1px solid #303436;color:#eee;border-radius:3px;padding:4px;font-size:10px}.catalyst-toggle label.catalyst-check{position:relative;gap:7px;font-size:9px;letter-spacing:0;color:#aeb2b0;cursor:pointer}.catalyst-check input[type=checkbox]{position:absolute;width:1px;height:1px;margin:0;opacity:0}.catalyst-check .switch{flex:none}.catalyst-check input:checked+.switch{background:color-mix(in srgb,var(--app-accent) 30%,var(--app-bg))}.catalyst-check input:checked+.switch:after{left:13px;background:var(--app-accent)}.catalyst-check input:focus-visible+.switch{outline:2px solid var(--app-focus);outline-offset:2px}.catalyst-toggle .capacity-input{margin-left:auto;gap:7px;white-space:nowrap}
  .incarnon-genesis-check{white-space:nowrap}.incarnon-native-label{color:#aeb2b0;font-size:9px;white-space:nowrap}.incarnon-edit-button{height:24px;padding:0 8px;border:1px solid var(--app-line);border-radius:var(--app-radius);background:var(--app-control);color:var(--app-text);font-size:8px;font-weight:800;letter-spacing:.5px;cursor:pointer}.incarnon-edit-button:hover{border-color:var(--app-focus);color:var(--app-focus)}.incarnon-evolution-field{margin:12px 0}.incarnon-editor .calculation-breakdown{margin-top:14px}
  .incarnon-mode-control{display:flex;align-items:center;gap:4px;color:#818686;font-size:8px;white-space:nowrap}.incarnon-mode-dropdown{width:128px;max-width:14vw;height:24px;padding:2px 6px;border:1px solid var(--app-line);border-radius:var(--app-radius);background:var(--app-control);color:var(--app-text);font-size:9px}
  .calculation-breakdown{margin-top:12px}.calculation-breakdown summary{color:var(--app-accent);font-weight:650}.calc-steps{display:grid;gap:10px;margin-top:12px}.calc-step{display:grid;gap:4px;padding-left:9px;border-left:2px solid var(--app-line-soft)}.calc-step b{font-size:10px;color:#d4d8d5}.calc-step code,.calc-result code{font:11px ui-monospace,SFMono-Regular,Consolas,monospace;color:#e5e9e5;overflow-wrap:anywhere}.calc-step small{font-size:10px;color:#a5aba8;line-height:1.45}.calc-result{display:flex;flex-direction:column;gap:5px;padding:9px;background:color-mix(in srgb, var(--app-accent) 8%, var(--app-bg));border:1px solid var(--app-line);border-radius:3px}.calc-result span{font-size:9px;letter-spacing:.8px;color:var(--app-accent);font-weight:750}
  .attack-meta{display:flex;flex-wrap:wrap;gap:12px;margin:-8px 0 15px;color:#aab1ad;font-size:10px}.attack-meta span{letter-spacing:.7px}.attack-meta b{color:var(--app-accent);font-weight:600;margin-left:4px}
  main{width:100%;max-width:none;margin:0;padding:0 12px}.workbench{display:grid;grid-template-columns:220px minmax(0,1fr);gap:17px;align-items:start}.layout{grid-template-columns:1fr;min-width:0}.layout.sim-layout{grid-template-columns:1fr}.right-column{grid-template-columns:1fr 1fr;align-items:start}.loadout-rail{position:sticky;top:14px;display:grid;gap:6px;padding:12px;background:var(--ed-panel);border:1px solid var(--app-line-soft);border-radius:5px}.rail-heading{display:flex;justify-content:space-between;align-items:center;padding:2px 3px 7px}.rail-heading>span{font-size:8px;color:#9da4a0;border:1px solid #363b3d;padding:4px 6px;border-radius:3px}.rail-item{width:100%;display:grid;grid-template-columns:35px minmax(0,1fr) 12px;gap:8px;align-items:center;text-align:left;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:3px;padding:7px;color:#e5e9e5;cursor:pointer}.rail-item:hover,.rail-item.rail-active{border-color:var(--app-focus);background:color-mix(in srgb, var(--app-accent) 8%, var(--app-bg))}.rail-icon{width:32px;height:32px;display:grid;place-items:center;border:1px solid #2c3949;color:#779de2;font-size:17px}.rail-icon.frame-icon{color:#f06bd4;border-color:#60365e}.rail-item b{display:block;font-size:9px;letter-spacing:.8px}.rail-item small{display:block;margin-top:3px;color:#a9b0ad;font-size:10px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.rail-item i{font-style:normal;color:#a6b0ab}.rail-divider{height:1px;background:var(--app-line-soft);margin:5px 0}.rail-simulate{display:flex;align-items:center;gap:8px;width:100%;padding:10px 8px;background:var(--app-accent);border:0;border-radius:3px;color:#171a0d;font-size:9px;font-weight:850;letter-spacing:.6px;text-align:left;cursor:pointer}.rail-simulate span{font-size:16px}.rail-simulate i{margin-left:auto;font-style:normal;font-size:14px}.weapon-select-row{display:flex;gap:8px;align-items:center;min-width:0;margin:6px 0}.weapon-select-row>span{font-size:9px;letter-spacing:.8px;color:#a8afac;font-weight:800}.frame-rank-row label{display:flex;align-items:center;gap:4px;color:#9ea6a2;font-size:8px;letter-spacing:.5px;white-space:nowrap}.frame-rank-row input{width:42px;padding:5px;background:var(--app-control);border:1px solid #414749;color:#f0f2ed;border-radius:3px;font-size:10px}.frame-rank-row{display:flex;align-items:center;flex-wrap:wrap;gap:12px;margin:8px 0}.ability-config{display:grid;gap:8px}.include-grid{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin:11px 0 14px}.include-grid label{display:flex;gap:6px;align-items:center;color:#c1c6c3;font-size:10px}.include-grid input{accent-color:var(--app-accent)}.right-column{display:grid;gap:17px;min-width:0}.build-column{display:grid;gap:17px;min-width:0}
  .mechanic-field{margin:-3px 0 15px}.mechanic-field small{color:#a6abaa;font-size:10px;margin-top:-3px}.proc-readout{font-size:11px;color:var(--app-accent);margin-top:5px}.crit-comparison{display:grid;grid-template-columns:1fr 1fr;border-top:1px solid var(--ui-divider);border-bottom:1px solid var(--ui-divider);margin:7px 0 10px}.crit-comparison>div{padding:10px 9px}.crit-comparison>div+div{border-left:1px solid var(--ui-divider)}.crit-comparison span{display:block;color:var(--app-muted);font-size:9px;font-weight:750;letter-spacing:.8px}.crit-comparison b{display:flex;align-items:baseline;gap:6px;color:var(--app-accent);font-size:30px;line-height:1.2}.crit-comparison small{color:var(--app-muted);font-size:9px;font-weight:600;text-transform:uppercase;letter-spacing:.4px}.heavy-attack-total{padding:9px 10px;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:var(--app-radius);margin:0 0 10px}.heavy-attack-total>span{display:block;color:var(--app-muted);font-size:9px;font-weight:750;letter-spacing:.8px}.heavy-attack-total>b{display:block;color:var(--app-accent);font-size:16px;margin-top:5px}.heavy-attack-total small{font-size:9px;color:var(--app-muted);font-weight:600;text-transform:uppercase}.heavy-attack-total i{font-style:normal;color:var(--app-muted);padding:0 5px}.heavy-attack-total p{font-size:10px;color:var(--app-muted);margin:6px 0 0}
  .build-column{display:grid;gap:17px;min-width:0}.subsection-heading{display:flex;justify-content:space-between;gap:8px;margin:17px 0 8px;color:#a8afac;font-size:9px;letter-spacing:.8px}.subsection-heading small{font-size:9px;letter-spacing:0;font-weight:500;color:#989f9c}.shard-slots,.arcane-slots{display:grid;gap:6px}.shard-row,.arcane-row{display:flex;gap:7px;align-items:center;min-width:0}.shard-row>select,.arcane-row>select{flex:1;min-width:0;padding:7px;background:var(--app-control);border:1px solid var(--app-line);color:#eff1ed;border-radius:3px;font-size:10px}.shard-tau{display:flex;align-items:center;gap:4px;color:#b8bfbb;font-size:9px;white-space:nowrap}.shard-tau input{accent-color:var(--app-accent)}

  @media(max-width:850px){main{padding:0 20px}.layout{grid-template-columns:1fr}.status{font-size:0}.status .pulse{font-size:initial}}
  @media(max-width:650px){.shard-row,.arcane-row{flex-wrap:wrap}}
  @media(max-width:480px){main{padding:0 12px}.topbar{height:70px}.panel{padding:15px}.target-grid{grid-template-columns:1fr 100px}.catalyst-toggle{gap:5px}}
  @media(max-width:900px){main{padding:0 18px}.workbench{grid-template-columns:178px minmax(0,1fr);gap:12px}.right-column{grid-template-columns:1fr}}
  @media(max-width:650px){.target-grid{grid-template-columns:1fr 1fr}.workbench{grid-template-columns:1fr}.loadout-rail{position:static;grid-template-columns:repeat(2,minmax(0,1fr))}.rail-heading,.rail-divider,.rail-simulate{grid-column:1/-1}.layout.sim-layout .right-column{grid-template-columns:1fr}.include-grid{grid-template-columns:1fr 1fr}}
  main{max-width:1600px;padding:0 24px}
  .topbar{height:68px}
  .workbench{grid-template-columns:196px minmax(0,1fr);gap:14px}
  .layout.sim-layout .right-column{grid-template-columns:minmax(0,1.65fr) minmax(330px,.9fr);gap:14px}
  .layout.sim-layout .panel{padding:18px}

  .target-panel .field{gap:6px;margin-bottom:12px}
  .target-panel .steel-toggle{padding:8px 10px}
  .target-panel .divider{margin:14px 0}
  .target-panel .include-grid{gap:6px;margin:9px 0 12px}
  .target-panel .ability-buff-controls{display:grid;gap:7px;margin:9px 0 12px}.target-panel .ability-buff-controls>.eyebrow{margin:0}
  .results-panel .stat-grid{margin:12px 0}
  @media(max-width:1000px){.layout.sim-layout .right-column{grid-template-columns:1fr}}
  @media(max-width:900px){main{padding:0 18px}.workbench{grid-template-columns:178px minmax(0,1fr);gap:12px}}
  @media(max-width:650px){.workbench{grid-template-columns:1fr}.layout.sim-layout .right-column{grid-template-columns:1fr}}
  main{width:100%;max-width:none;margin:0;padding:0 12px}
  .topbar{height:56px;padding:0 4px}
  .brand h1{font-size:14px}
  .workbench{grid-template-columns:208px minmax(0,1fr);min-height:calc(100vh - 72px);margin-top:8px;gap:12px;align-items:stretch}
  .workbench.rail-collapsed{grid-template-columns:64px minmax(0,1fr)}
  .loadout-rail{height:calc(100vh - 72px);top:12px;align-content:start;padding:9px;gap:6px}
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
  .shard-editor{width:min(760px,94vw);height:min(430px,80vh)}
  .frame-arcane-editor{width:min(620px,92vw);height:min(300px,72vh)}.frame-arcane-slots{gap:10px}.frame-arcane-slots .arcane-row{padding:9px;border:1px solid var(--app-line-soft);background:var(--app-control);border-radius:var(--app-radius)}.frame-arcane-slots .arcane-row .slot-index{flex:none;height:30px}
  .shard-editor .shard-slots{gap:9px}.shard-editor .shard-row{display:grid;grid-template-columns:minmax(110px,.75fr) minmax(300px,1.5fr) auto;gap:8px;align-items:center;padding:8px;border:1px solid var(--app-line-soft);background:var(--app-control);border-radius:var(--app-radius)}.shard-editor .shard-row>select{width:100%;height:34px;padding:0 9px}.shard-editor .shard-tau{padding:7px 8px;white-space:nowrap}.shard-editor .shard-tau input{display:block;position:absolute;width:1px;height:1px;margin:0;opacity:0}.shard-editor .shard-tau .switch{flex:none}.shard-editor .shard-tau input:checked+.switch{background:color-mix(in srgb,var(--app-accent) 30%,var(--app-bg))}.shard-editor .shard-tau input:checked+.switch:after{left:13px;background:var(--app-accent)}.shard-editor .shard-tau input:focus-visible+.switch{outline:2px solid var(--app-focus);outline-offset:2px}.shard-editor .shard-tau b{font-size:10px}.shard-editor .shard-energy{grid-column:1/-1;display:block;margin:0;color:var(--app-muted);font-size:10px}
  @media(max-width:700px){.shard-editor .shard-row{grid-template-columns:minmax(108px,1fr) minmax(180px,1.5fr)}.shard-editor .shard-tau{grid-column:1/-1;justify-self:start}.shard-editor .shard-energy{grid-column:1/-1}}
  :global(.polaria-shard-color-menu .polaria-select-option span){white-space:nowrap;overflow-wrap:normal}
  :global(.polaria-shard-upgrade-menu .polaria-select-option span){white-space:nowrap;overflow-wrap:normal}
  :global(.polaria-warframe-select-menu .polaria-select-option span){white-space:nowrap;overflow-wrap:normal}
  .riven-editor-backdrop{position:fixed;z-index:1100;inset:0;display:grid;place-items:center;padding:20px;background:#03070bd9;backdrop-filter:blur(7px)}.riven-editor{position:relative;display:grid;grid-template-rows:auto minmax(0,1fr) auto;width:min(760px,94vw);height:min(620px,86vh);max-width:none;max-height:none;margin:0;padding:0;color:var(--app-text);border:1px solid var(--app-line);background:#0b1119;box-shadow:0 24px 80px #000d}.riven-editor>header,.riven-editor>footer{display:flex;align-items:center;justify-content:space-between;gap:14px;padding:14px 18px;border-bottom:1px solid var(--app-line-soft)}.riven-editor h2{margin:4px 0 0;font-size:18px}.riven-editor-close{width:34px;height:34px;border:1px solid var(--app-line);background:transparent;color:var(--app-text);font-size:22px;cursor:pointer}.riven-editor-body{overflow:auto;padding:16px 18px}.riven-editor .riven-meta{margin:0 0 15px}.riven-editor .riven-trait{grid-template-columns:minmax(0,1.4fr) minmax(120px,.7fr) auto 28px;padding:8px 0;border-top:1px solid var(--app-line-soft)}.riven-editor .fineprint{font-size:10px}.riven-editor>footer{border-top:1px solid var(--app-line-soft);border-bottom:0;color:var(--app-muted);font-size:10px}.riven-editor-done{height:34px;padding:0 18px;border:1px solid var(--app-focus);background:var(--app-focus);color:#06101a;font-weight:750;cursor:pointer}
  .adversary-config{margin:14px 0;padding:12px;border:1px solid var(--app-line-soft);background:color-mix(in srgb,var(--app-accent) 4%,var(--ed-panel));border-radius:var(--app-radius)}.adversary-fields{display:grid;grid-template-columns:minmax(0,1fr) 150px;gap:10px}.adversary-config .fineprint{margin:6px 0}.adversary-summary{display:grid;grid-template-columns:1fr auto;gap:4px 10px;margin-top:8px;padding:10px;border:1px solid var(--app-line-soft);background:var(--app-control);font-size:10px}.adversary-summary b{color:var(--app-text)}.adversary-summary span{color:var(--app-accent);text-align:right}.adversary-summary small{grid-column:1/-1;color:var(--app-muted)}
  @media(max-width:700px){.riven-meta{grid-template-columns:1fr 1fr}.riven-trait{grid-template-columns:1fr 100px 28px}.riven-sign{grid-column:1/3}}
  @media(max-width:600px){.riven-editor .riven-meta{grid-template-columns:1fr 1fr}.riven-editor .riven-trait{grid-template-columns:minmax(0,1fr) 90px 28px}.riven-editor .riven-sign{grid-column:1/3}}
  .combat-readout{margin:18px 0 15px;padding:13px;border:1px solid var(--app-line);background:color-mix(in srgb,var(--app-accent) 3%,var(--ed-panel));border-radius:var(--app-radius)}.combat-heading{display:flex;justify-content:space-between;align-items:center;margin-bottom:12px}.combat-heading b{display:block;margin-top:4px;font-size:13px}.combat-heading>span{font-size:9px;color:var(--app-muted);border:1px solid var(--app-line);padding:4px 6px;border-radius:var(--app-radius)}.combat-summary{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin-bottom:12px}.combat-summary>div{padding:9px;background:var(--ed-bg);border:1px solid var(--app-line-soft);min-width:0}.combat-summary small{display:block;color:var(--app-muted);font-size:8px;font-weight:750;letter-spacing:.7px}.combat-summary b{display:block;margin-top:4px;font-size:17px;color:var(--app-accent)}.combat-summary>div:last-child{grid-column:1/-1}.combat-summary>div:last-child b{font-size:13px;color:var(--app-text)}.timeline-title{display:flex;justify-content:space-between;gap:8px;align-items:baseline;margin:12px 0 5px}.timeline-title b{font-size:11px}.timeline-title span{font-size:8px;color:var(--app-muted);text-align:right}.timeline-chart{height:94px;display:flex;align-items:stretch;gap:3px;padding:6px 2px 0;border-bottom:1px solid var(--app-line-soft)}.timeline-column{flex:1;min-width:0;display:flex;flex-direction:column;align-items:center;justify-content:flex-end;gap:4px}.timeline-column i{display:block;width:75%;min-height:2px;background:var(--app-accent);border-radius:2px 2px 0 0}.timeline-column small{font-size:7px;color:var(--app-muted)}.timeline-rows{display:grid;grid-template-columns:1fr 1fr;gap:0 10px;margin-top:8px}.timeline-rows>div{display:grid;grid-template-columns:24px 1fr auto;gap:4px;align-items:center;padding:5px 0;border-bottom:1px solid var(--app-line-soft);font-size:9px}.timeline-rows span,.timeline-rows small{color:var(--app-muted)}.timeline-rows b{text-align:right;font-size:10px;font-weight:650}.simulation-note{margin:10px 0 0;color:var(--app-muted);font-size:9px;line-height:1.45}
  @media(max-width:700px){.timeline-rows{grid-template-columns:1fr}}
  .loadout-save{height:40px;padding:0 16px;border:1px solid var(--app-line);border-radius:var(--app-radius);background:var(--app-accent);color:var(--ed-bg);font-size:10px;font-weight:800;cursor:pointer;white-space:nowrap}.loadout-save span{margin-left:18px;font-size:14px}.loadouts-page{display:grid;align-content:start;gap:14px;width:100%;min-width:0}.loadouts-intro>p{max-width:620px;margin:-5px 0 18px;color:var(--app-muted);font-size:12px;line-height:1.55}.loadout-create-row{display:flex;align-items:end;gap:10px;max-width:780px}.loadout-create-row .field{flex:1;margin:0}.loadout-create-row input{height:40px}.loadout-message{margin-top:12px;color:var(--app-accent);font-size:10px}.saved-list-panel{min-height:260px}.saved-loadout-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(245px,1fr));gap:10px}.saved-loadout-card{display:flex;flex-direction:column;justify-content:space-between;gap:22px;min-height:125px;padding:14px;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:var(--app-radius)}.saved-loadout-card.saved-loadout-active{border-color:var(--app-focus)}.saved-loadout-card-title{display:flex;align-items:flex-start;gap:11px;min-width:0}.saved-loadout-mark{display:grid;place-items:center;flex:0 0 34px;height:34px;border:1px solid var(--app-line);color:var(--app-accent);font-size:17px}.saved-loadout-card h4{margin:0;color:var(--app-text);font-size:13px;font-weight:650;overflow-wrap:anywhere}.saved-loadout-card small{display:block;margin-top:6px;color:var(--app-muted);font-size:9px}.saved-loadout-actions{display:flex;gap:7px}.loadout-open,.loadout-remove{height:32px;padding:0 11px;border:1px solid var(--app-line);border-radius:var(--app-radius);font-size:9px;font-weight:750;cursor:pointer}.loadout-open{flex:1;background:var(--app-accent);color:var(--ed-bg)}.loadout-remove{background:transparent;color:var(--app-muted)}.loadouts-empty{display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:190px;padding:25px;border:1px dashed var(--app-line);text-align:center}.loadouts-empty>span{color:var(--app-accent);font-size:25px}.loadouts-empty>b{margin-top:10px;font-size:13px}.loadouts-empty>p{max-width:370px;color:var(--app-muted);font-size:11px;line-height:1.5}
  @media(max-width:700px){.loadout-create-row{align-items:stretch;flex-direction:column}.loadout-create-row .field{width:100%}.loadout-create-row .loadout-save{width:100%;text-align:left}}
  .weapon-slot-layout{display:grid;grid-template-columns:minmax(0,4fr) minmax(210px,1.15fr);gap:10px;align-items:start}.weapon-slots-grid{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:9px;align-content:start}.weapon-slots-grid .slot-row{display:flex;flex-direction:column;gap:4px;min-width:0}.weapon-slots-grid .slot-content{width:100%}.weapon-slots-grid .slot-options{flex-wrap:wrap}.weapon-special-slots{display:grid;gap:10px;min-width:0}
  @media(max-width:740px){.weapon-slot-layout{grid-template-columns:1fr}.weapon-special-slots{grid-template-columns:1fr 1fr}}
  @media(max-width:600px){.weapon-slots-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.weapon-special-slots{grid-template-columns:1fr}}
  .weapon-slots-grid{overflow:visible;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px;row-gap:12px}.weapon-slots-grid .slot-row{position:relative;z-index:1;display:grid;grid-template-columns:minmax(0,1fr);gap:0;align-items:start;min-width:0;min-height:170px;padding:6px;background:color-mix(in srgb,var(--app-accent) 2%,#0a0e13);border:1px solid var(--app-line-soft)}.weapon-slots-grid .slot-row:hover,.weapon-slots-grid .slot-row:focus-within{z-index:12}.weapon-slots-grid .slot-content{display:flex;flex-direction:column;align-items:flex-start;gap:6px;width:100%;min-width:0}.weapon-slots-grid .slot-options{display:flex;flex-wrap:wrap;align-items:center;gap:5px;width:100%;min-height:25px}.weapon-slots-grid .slot-options select{height:24px;max-width:100%;padding:3px 6px;font-size:9px}.weapon-slots-grid .rank-control{margin-left:auto;font-size:8px}.weapon-slots-grid .rank-control input{width:48px;height:22px;padding:2px 4px;font-size:10px}
  .riven-slot-edit{height:24px;padding:0 6px;border:1px solid var(--app-line);border-radius:var(--app-radius);background:var(--app-control);color:var(--app-text);font-size:8px;font-weight:800;letter-spacing:.4px;cursor:pointer}.riven-slot-edit:hover{border-color:var(--app-focus);color:var(--app-focus)}
  .weapon-special-slots .weapon-arcane-slot{display:grid;grid-template-columns:minmax(0,1fr);gap:0;min-width:0;min-height:110px;padding:5px;background:linear-gradient(145deg,#0e1720,#0a1016);border:1px solid color-mix(in srgb,var(--app-line) 75%,transparent)}.weapon-arcane-slot .slot-content{display:flex;flex-direction:column;align-items:flex-start;gap:4px;width:100%;min-width:0}.weapon-arcane-slot .slot-options{display:flex;flex-wrap:wrap;align-items:center;justify-content:flex-end;gap:5px;width:100%;min-height:22px}.weapon-arcane-slot .slot-dropzone{min-height:78px;border-radius:4px;background:linear-gradient(145deg,#141b23,#10161d);font-size:10px}
  .weapon-special-slots .weapon-exilus-slot{display:grid;grid-template-columns:minmax(0,1fr);gap:0;min-width:0;min-height:110px;padding:5px;background:linear-gradient(145deg,#0e1720,#0a1016);border:1px solid color-mix(in srgb,var(--app-line) 75%,transparent)}.weapon-exilus-slot .slot-content{display:flex;flex-direction:column;align-items:flex-start;gap:4px;width:100%;min-width:0}.weapon-exilus-slot .slot-options{display:flex;flex-wrap:wrap;align-items:center;gap:5px;width:100%;min-height:22px}.weapon-exilus-slot .slot-options select{height:22px;max-width:100%;padding:3px 6px;font-size:9px}.weapon-exilus-slot .slot-dropzone{min-height:78px;border-radius:4px;background:linear-gradient(145deg,#141b23,#10161d);font-size:10px}
  .slot-dropzone{width:100%;min-height:110px;box-sizing:border-box;flex-wrap:wrap;align-content:center;gap:5px 8px;padding:12px;border:1px dashed color-mix(in srgb,var(--app-line) 75%,transparent);border-radius:7px 4px 8px 5px;background:linear-gradient(145deg,#141b23,#0d1218 60%,#151c24);color:var(--app-muted);text-align:center}.slot-dropzone b,.slot-dropzone small{width:100%}.slot-dropzone b{font-size:10px}.slot-dropzone small{font-size:8px}.exilus-slot-icon{width:20px;height:15px;object-fit:contain;margin-bottom:2px}.slot-row:has(.slot-dropzone):hover .slot-dropzone{border-color:var(--app-accent);background:color-mix(in srgb,var(--app-accent) 10%,#0d1218)}
  .frame-special-mod{position:relative;z-index:1;display:flex;flex-direction:column;gap:5px;align-items:stretch;overflow:visible;margin:0}.frame-special-mod:hover,.frame-special-mod:focus-within{z-index:12}
  .frame-special-mod > :global(.mod-card-host.equipped){width:min(190px,100%);align-self:center}.frame-special-mod>.slot-dropzone{width:min(190px,100%);max-width:100%;min-width:0;aspect-ratio:190 / 145;align-self:center}.frame-slots-grid .slot-row{min-height:170px}
  .mod-library{position:sticky;bottom:0;z-index:30;margin:18px -12px -12px;padding:10px 12px 12px;border:1px solid var(--app-line);border-bottom:0;background:linear-gradient(180deg,color-mix(in srgb,var(--ed-panel) 92%,transparent),var(--ed-bg) 24%);box-shadow:0 -12px 24px #0008;backdrop-filter:blur(12px)}.mod-library .subsection-heading{margin:0 0 7px}.mod-library .subsection-heading small{color:var(--app-muted)}.mod-library .search{margin:0 0 7px}.mod-library-grid{display:grid;grid-auto-flow:column;grid-auto-columns:88px;grid-template-rows:repeat(2,164px);align-content:start;gap:7px;max-height:346px;overflow-x:auto;overflow-y:hidden;padding:3px 3px 8px;scrollbar-color:var(--app-line) transparent;scrollbar-width:thin}
  :global(.mod-library-grid > .mod-card-host.library){width:88px;height:164px;min-height:0}:global(.mod-library-grid .mod-card-face){height:164px}:global(.mod-library-grid .mod-card-face:hover),:global(.mod-library-grid .mod-card-face:focus-visible){outline:1px solid var(--app-accent);filter:brightness(1.12)}:global(.mod-library-grid .mod-card-host.is-equipped){opacity:.55}:global(.mod-library-grid .mod-card-host.is-equipped .mod-card-face){cursor:default}
  @media(max-width:700px){.weapon-slots-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.weapon-slots-grid .slot-row{min-height:170px}.mod-library{margin-left:-8px;margin-right:-8px;padding-left:8px;padding-right:8px}}
  @media(max-width:600px){.weapon-slots-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.weapon-slots-grid .slot-row{min-height:160px}.mod-library-grid{grid-template-rows:repeat(2,150px);grid-auto-columns:80px;height:318px;max-height:318px}.slot-dropzone{min-height:100px}:global(.mod-library-grid > .mod-card-host.library),:global(.mod-library-grid .mod-card-face){width:80px;height:150px}}
  /* Keep the gear editor at game-like dimensions; the inventory scrolls inside its own viewport. */
  .layout{min-width:0}
  .layout:not(.sim-layout){grid-template-columns:minmax(0,1fr)}
  .build-column,.build-panel,.weapon-slot-layout,.weapon-stats-panel,.weapon-slots-grid,.weapon-special-slots{min-width:0;max-width:100%}
  .weapon-slot-layout{width:100%;max-width:none;grid-template-columns:minmax(245px,1.15fr) minmax(520px,3fr) minmax(225px,.8fr);gap:12px;align-items:start}
  .weapon-stats-panel{align-self:stretch;padding:11px;border:1px solid var(--app-line-soft);background:color-mix(in srgb,var(--app-accent) 3%,var(--ed-panel));border-radius:var(--app-radius)}
  .weapon-stats-panel .subsection-heading{margin:2px 0 12px}
  .weapon-stats-damage{display:flex;align-items:center;justify-content:space-between;padding:9px 0;border-bottom:1px solid var(--app-line-soft)}
  .weapon-stats-damage span,.weapon-stat-row span{color:var(--app-muted);font-size:10px}
  .weapon-stats-damage b{color:var(--app-accent);font-size:17px}
  .weapon-stat-row{display:flex;align-items:center;justify-content:space-between;gap:8px;padding:7px 0;border-bottom:1px solid color-mix(in srgb,var(--app-line-soft) 65%,transparent)}
  .weapon-stat-row b{color:var(--app-text);font-size:11px;font-weight:600;text-align:right}
  .weapon-stats-divider{height:1px;margin:9px 0;background:var(--app-line-soft)}
  .weapon-slots-grid{width:100%;max-width:none;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px;row-gap:12px}
  .weapon-special-slots{grid-template-columns:minmax(0,1fr)}
  .frame-slots-grid{width:100%;max-width:958px}
  .jade-special-slots{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:8px;min-width:0;margin-bottom:10px}
  .jade-special-slots .frame-special-card{min-width:0;padding:5px;background:linear-gradient(145deg,#0e1720,#0a1016);border:1px solid color-mix(in srgb,var(--app-line) 75%,transparent)}
  .jade-special-options{justify-content:flex-start!important}
  .jade-special-label{color:var(--app-muted);font-size:8px;letter-spacing:.6px}
  .mod-library{position:relative;inset:auto;width:100%;min-width:0;max-width:100%;margin:18px 0 0;padding:10px;border:1px solid var(--app-line);border-radius:var(--app-radius);overflow:visible}
  .mod-library-grid{display:grid;width:100%;min-width:0;max-width:100%;grid-auto-flow:column;grid-auto-columns:88px;grid-template-rows:repeat(2,164px);height:346px;max-height:346px;overflow-x:auto;overflow-y:hidden;overscroll-behavior-x:contain;touch-action:pan-x;padding:3px 3px 8px}
  @media(max-width:1280px){.weapon-slot-layout{grid-template-columns:minmax(0,1fr) minmax(220px,.65fr)}.weapon-stats-panel{grid-column:1/-1;display:grid;grid-template-columns:repeat(4,minmax(0,1fr));column-gap:18px}.weapon-stats-panel .subsection-heading,.weapon-stats-damage,.weapon-stats-divider{grid-column:1/-1}.weapon-stats-panel .subsection-heading{margin-bottom:6px}}
  @media(max-width:740px){.weapon-slot-layout{grid-template-columns:minmax(0,1fr)}.weapon-special-slots{grid-template-columns:1fr 1fr}.weapon-stats-panel{grid-template-columns:repeat(2,minmax(0,1fr))}.weapon-slot-layout{max-width:100%}}
  @media(max-width:700px){.weapon-slots-grid,.frame-slots-grid{grid-template-columns:repeat(2,minmax(0,1fr));max-width:100%}}
  @media(max-height:780px){.mod-library-grid{grid-template-rows:repeat(2,132px);height:282px;max-height:282px}:global(.mod-library-grid > .mod-card-host.library),:global(.mod-library-grid .mod-card-face){height:132px}}
  /* Weapon upgrade screen proportions: stats rail, 4×2 slots, special slots, then a short inventory dock. */
  .weapon-stats-panel{min-height:100%;background:linear-gradient(180deg,#0d151e,#0a0f15)}
  .weapon-slots-grid{gap:8px;row-gap:10px}
  .weapon-slots-grid .slot-row{min-height:110px;padding:5px;background:linear-gradient(145deg,#0e1720,#0a1016);border-color:color-mix(in srgb,var(--app-line) 75%,transparent)}
  .weapon-slots-grid .slot-content{gap:4px}
  .weapon-slots-grid .slot-options{min-height:22px}
  .weapon-slots-grid .slot-options select{height:22px}
  .weapon-slots-grid .slot-dropzone{min-height:78px;border-radius:4px;background:linear-gradient(145deg,#141b23,#10161d);font-size:10px}
  .weapon-slots-grid .slot-dropzone{width:min(190px,100%);min-height:0;aspect-ratio:190 / 145;align-self:center}
  .slots .slot-row.drop-match{border-color:#5bd98c;box-shadow:0 0 0 1px #5bd98c55,inset 0 0 20px #2bcb6d24}
  .slots .slot-row.drop-mismatch{border-color:#ee5766;box-shadow:0 0 0 1px #ee576655,inset 0 0 20px #d8314b20}
  .slots .slot-row.drop-neutral{border-color:var(--app-accent);box-shadow:0 0 0 1px color-mix(in srgb,var(--app-accent) 45%,transparent)}
  .mod-library{position:sticky;bottom:0;z-index:40;width:auto;max-width:none;max-height:264px;margin:12px -10px -10px;padding:9px 10px 8px;border:1px solid var(--app-line);border-radius:3px 3px 0 0;background:linear-gradient(180deg,#111923f5,#080d13 28%);box-shadow:0 -10px 24px #000b;backdrop-filter:blur(14px)}
  .mod-library .subsection-heading{margin:0 0 6px}
  .mod-tray-toolbar{display:grid;grid-template-columns:minmax(160px,.9fr) minmax(260px,1.3fr) minmax(110px,.55fr);align-items:center;gap:12px;margin-bottom:7px}
  .mod-tray-toolbar .search{display:flex;align-items:center;gap:6px;min-width:0;margin:0;padding:4px 8px;border:1px solid var(--app-line-soft);background:#080e15}
  .mod-tray-toolbar .search input{width:100%;padding:5px 2px;border:0;background:transparent;font-size:11px}
  .mod-polarity-filters{display:flex;justify-content:center;gap:5px}
  .mod-polarity-filters button{min-width:25px;height:24px;padding:0 6px;border:1px solid var(--app-line-soft);background:#0b1118;color:var(--app-muted);font-size:10px;cursor:pointer}
  .mod-polarity-filters button.active{border-color:var(--app-focus);background:color-mix(in srgb,var(--app-focus) 24%,#0b1118);color:var(--app-focus)}
  .mod-sort{display:flex;align-items:center;justify-content:flex-end;gap:8px;color:var(--app-muted);font-size:9px;letter-spacing:.7px}
  .mod-sort select{min-width:84px;padding:5px 8px;border:1px solid var(--app-line-soft);background:#0b1118;color:var(--app-text);font-size:10px}
  /* Reserve the frame bleed in each row; keep the card face at its normal size. */
  .mod-library-grid{grid-auto-columns:190px;grid-template-rows:repeat(2,132px);height:290px;max-height:290px;gap:13px 12px;overflow-x:auto;overflow-y:hidden;scrollbar-color:#285271 transparent;padding:13px 3px 0;margin-top:-10px}
  :global(.mod-library-grid > .mod-card-host.library){width:190px;height:145px;min-height:0;margin-top:-13px}:global(.mod-library-grid .mod-card-face){position:absolute;top:13px;left:0;width:190px;height:102px}
  :global(.mod-library-grid > .mod-card-host.is-equipped){filter:grayscale(.45);opacity:.42}
  .arcane-slot-button{font:inherit;cursor:pointer}.arcane-slot-button:disabled{opacity:.5;cursor:not-allowed}.weapon-arcane-slot .slot-dropzone:hover:not(:disabled){border-color:var(--app-accent);background:color-mix(in srgb,var(--app-accent) 10%,#0d1218)}.weapon-arcane-settings{min-width:0;padding:7px;border:1px solid var(--app-line-soft);background:color-mix(in srgb,var(--app-accent) 3%,var(--ed-panel));border-radius:var(--app-radius)}.weapon-arcane-settings summary{color:var(--app-muted);font-size:9px;cursor:pointer}.weapon-arcane-settings .field.compact{margin:8px 0}.weapon-arcane-settings .steel-toggle{margin-top:8px;padding:7px}.weapon-arcane-settings .fineprint{font-size:9px;margin:6px 0 0}
  .arcane-picker-backdrop{position:fixed;z-index:1000;inset:0;display:grid;place-items:center;padding:24px;background:#03070bd9;backdrop-filter:blur(8px)}
  .arcane-picker{display:grid;grid-template-rows:auto minmax(0,1fr) auto;width:min(980px,94vw);height:min(680px,88vh);border:1px solid var(--app-line);background:#0b1119;box-shadow:0 24px 80px #000d}
  .arcane-picker>header,.arcane-picker>footer{display:flex;align-items:center;justify-content:space-between;padding:15px 19px;border-bottom:1px solid var(--app-line-soft)}
  .arcane-picker h2{margin:4px 0 0;font-size:19px}.arcane-picker-close{width:34px;height:34px;border:1px solid var(--app-line);background:transparent;color:var(--app-text);font-size:22px;cursor:pointer}
  .arcane-picker-body{display:grid;grid-template-columns:minmax(300px,.9fr) minmax(0,1.3fr);min-height:0}
  .arcane-picker-list{overflow:auto;padding:14px;border-right:1px solid var(--app-line-soft)}
  .arcane-picker-list button{display:flex;align-items:center;gap:12px;width:100%;min-height:55px;margin-bottom:6px;padding:8px 11px;border:1px solid transparent;background:#101923;color:var(--app-text);text-align:left;cursor:pointer}
  .arcane-picker-list button:hover,.arcane-picker-list button.chosen{border-color:var(--app-focus);background:color-mix(in srgb,var(--app-focus) 10%,#101923)}
  .arcane-glyph{display:block;flex:0 0 34px;width:34px;height:34px;object-fit:contain;background:#0b1119}
  .arcane-slot-icon{width:42px;height:32px;object-fit:contain;margin-bottom:3px}
  .arcane-picker-list b,.arcane-picker-list small{display:block}.arcane-picker-list b{font-size:12px}.arcane-picker-list small{margin-top:4px;color:var(--app-muted);font-size:9px}
  .arcane-picker-details{overflow:auto;padding:22px 26px}.arcane-detail-icon{display:block;width:58px;height:58px;object-fit:contain;background:#0b1119}.arcane-picker-details h3{margin:12px 0 8px;font-size:18px}.arcane-picker-details p{color:var(--app-muted);font-size:12px;line-height:1.55}.arcane-rank-list{margin-top:18px;border-top:1px solid var(--app-line-soft)}.arcane-rank-list>b{display:block;padding:10px 0;color:var(--app-accent);font-size:10px;letter-spacing:.8px}.arcane-rank-list div{display:grid;grid-template-columns:70px 1fr;gap:12px;padding:8px 0;border-top:1px solid var(--app-line-soft);font-size:10px}.arcane-rank-list div span:first-child{color:var(--app-muted)}
  .arcane-picker-empty{display:grid;place-content:center;justify-items:center;gap:12px;height:100%;color:var(--app-muted);text-align:center}.arcane-picker-empty span{color:var(--app-focus);font-size:28px}.arcane-picker>footer{border-top:1px solid var(--app-line-soft);border-bottom:0;color:var(--app-muted);font-size:10px}.arcane-equip{height:36px;padding:0 16px;border:1px solid var(--app-focus);background:var(--app-focus);color:#06101a;font-weight:750;cursor:pointer}
  @media(max-width:1280px){.weapon-slot-layout{grid-template-columns:minmax(0,1fr) minmax(220px,.65fr)}.weapon-stats-panel{grid-column:1/-1;display:grid;grid-template-columns:repeat(4,minmax(0,1fr));column-gap:18px}.weapon-stats-panel .subsection-heading,.weapon-stats-damage,.weapon-stats-divider{grid-column:1/-1}.weapon-stats-panel .subsection-heading{margin-bottom:6px}}
  @media(max-width:740px){.weapon-slot-layout{grid-template-columns:minmax(0,1fr)}.weapon-special-slots{grid-template-columns:1fr 1fr}.weapon-stats-panel{grid-template-columns:repeat(2,minmax(0,1fr))}.mod-tray-toolbar{grid-template-columns:1fr;gap:5px}.mod-polarity-filters{justify-content:flex-start}.mod-library{max-height:236px}.mod-library-grid{grid-template-rows:repeat(2,88px);grid-auto-columns:124px;height:198px;max-height:198px;gap:9px 12px;padding:13px 3px 0;margin-top:-10px}:global(.mod-library-grid > .mod-card-host.library){width:124px;height:97px;margin-top:-9px}:global(.mod-library-grid .mod-card-face){top:9px;width:124px;height:68px}.arcane-picker-body{grid-template-columns:minmax(0,1fr)}.arcane-picker-list{max-height:40vh;border-right:0;border-bottom:1px solid var(--app-line-soft)}}
  @media(max-width:700px){.weapon-slots-grid,.frame-slots-grid{grid-template-columns:repeat(2,minmax(0,1fr));max-width:100%}.weapon-slots-grid .slot-row{min-height:105px}}
  @media(max-height:780px) and (min-width:741px){.mod-library{max-height:250px}.mod-library-grid{grid-auto-columns:142px;grid-template-rows:repeat(2,99px);height:221px;max-height:221px;gap:10px 12px;padding:13px 3px 0;margin-top:-10px}:global(.mod-library-grid > .mod-card-host.library){width:142px;height:109px;margin-top:-10px}:global(.mod-library-grid .mod-card-face){top:10px;width:142px;height:76px}}
  .workbench{height:calc(100vh - 72px)}
  .layout:not(.sim-layout){height:100%;align-items:stretch}
  .layout:not(.sim-layout) .build-column{height:100%}
  .layout:not(.sim-layout) .build-panel{display:flex;height:100%;flex-direction:column}
  .layout:not(.sim-layout) .build-panel{padding-left:11px}
  .layout:not(.sim-layout) .mod-library{margin-top:12px}
  .layout:not(.sim-layout) .build-panel .mod-library{margin-left:0}
  .mod-library{height:auto;max-height:none;overflow:visible;padding-bottom:12px}
  .mod-library-grid{scrollbar-width:none}
  :global(.mod-library-grid::-webkit-scrollbar){display:none}
  .slot-dropzone{display:flex;flex-direction:column;align-items:center;justify-content:center}
  .topbar{position:relative}
  .topbar-page-title{position:absolute;left:clamp(170px,15vw,250px);top:0;bottom:0;display:flex;flex-direction:column;justify-content:center;white-space:nowrap}
  .topbar-page-title .eyebrow{font-size:9px;letter-spacing:1.2px}
  .topbar-page-title h2{margin:2px 0 0;color:var(--app-text);font-size:14px;font-weight:600;line-height:1.15}
  @media(max-width:650px){.workbench{height:auto;min-height:0}.layout:not(.sim-layout),.layout:not(.sim-layout) .build-column,.layout:not(.sim-layout) .build-panel{height:auto}.layout:not(.sim-layout) .build-panel{display:block}.layout:not(.sim-layout) .mod-library{margin-top:12px}}
  @media(max-width:900px){.topbar-page-title{display:none}}
  /* Keep every native dropdown in Polaria's blue theme, including the opened option list. */
  select{color-scheme:dark;appearance:none;padding-right:25px!important;background-image:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='8' viewBox='0 0 12 8'%3E%3Cpath d='m1 1 5 5 5-5' fill='none' stroke='%2397a8b8' stroke-width='1.5'/%3E%3C/svg%3E");background-repeat:no-repeat;background-position:right 9px center;background-size:10px 7px}
  select option{background:#101923;color:#dce7f1}
  select:focus-visible{outline:1px solid var(--app-focus);outline-offset:1px}
  .weapon-header-row{display:flex;align-items:center;gap:14px;width:100%;min-width:0;margin:0 0 7px}.weapon-header-row .weapon-select-row{flex:0 0 auto;min-width:0;margin:6px 0}.weapon-header-controls{flex:1 1 auto;justify-content:flex-end;flex-wrap:wrap;min-width:0;gap:9px}.weapon-header-controls .capacity-input{margin-left:auto}
  .weapon-picker-control{position:relative;flex:0 1 auto;width:max-content;max-width:100%;min-width:min(420px,80vw)}.weapon-picker-trigger{position:absolute;inset:0;display:flex;align-items:center;justify-content:space-between;width:100%;min-width:0;min-height:40px;padding:8px 11px;background:var(--app-control);border:1px solid var(--app-line);border-radius:3px;color:var(--app-text);font-size:11px;text-align:left;cursor:pointer}.weapon-picker-name{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.weapon-picker-measure{display:flex;align-items:center;justify-content:space-between;gap:14px;min-height:40px;padding:8px 11px;box-sizing:border-box;visibility:hidden;white-space:nowrap;font-size:11px}.weapon-picker-measure i{font-style:normal}.weapon-picker-trigger:hover,.weapon-picker-trigger[aria-expanded="true"]{border-color:var(--app-focus);box-shadow:0 0 0 1px color-mix(in srgb,var(--app-focus) 24%,transparent)}.weapon-picker-trigger i{font-style:normal;color:var(--app-muted)}.weapon-picker-menu{position:absolute;z-index:80;top:calc(100% + 4px);left:0;width:100%;min-width:0;max-height:min(58vh,470px);display:flex;flex-direction:column;overflow:hidden;background:#0b1119;border:1px solid var(--app-focus);border-radius:4px;box-shadow:0 16px 42px #000c}.weapon-picker-search{display:flex;align-items:center;gap:8px;flex:0 0 auto;padding:8px 10px;border-bottom:1px solid var(--app-line-soft);color:var(--app-muted)}.weapon-picker-search input{width:100%;min-width:0;padding:7px 8px;background:#101923;border:1px solid var(--app-line-soft);border-radius:3px;color:var(--app-text);font-size:11px;outline:none}.weapon-picker-search input:focus{border-color:var(--app-focus)}.weapon-picker-options{overflow:auto;padding:4px;scrollbar-color:var(--app-line) #0b1119}.weapon-picker-options button{display:flex;align-items:center;justify-content:space-between;width:100%;min-height:31px;padding:6px 9px;border:1px solid transparent;border-radius:2px;background:transparent;color:var(--app-text);font-size:11px;text-align:left;cursor:pointer}.weapon-picker-options button:hover,.weapon-picker-options button.chosen{border-color:color-mix(in srgb,var(--app-focus) 60%,transparent);background:color-mix(in srgb,var(--app-focus) 15%,#101923)}.weapon-picker-options button span{color:var(--app-accent)}.weapon-picker-empty{margin:12px;padding:8px;color:var(--app-muted);font-size:10px}

  :global(.polaria-select){position:relative;display:flex;align-items:stretch;box-sizing:border-box;min-width:0;max-width:100%}:global(.polaria-select-trigger){position:relative;display:flex;align-items:center;justify-content:space-between;gap:12px;box-sizing:border-box;width:100%;min-width:0;max-width:100%;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;cursor:pointer;text-align:left}:global(.polaria-select-trigger:hover),:global(.polaria-select-trigger[aria-expanded="true"]){border-color:var(--app-focus)!important;box-shadow:0 0 0 1px color-mix(in srgb,var(--app-focus) 24%,transparent)}:global(.polaria-select-trigger:disabled){opacity:.5;cursor:not-allowed}:global(.polaria-select-trigger i){flex:0 0 auto;color:var(--app-muted);font-style:normal}:global(.polaria-select-value){flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis}:global(.polaria-polarity-icon){display:block;flex:0 0 16px;width:16px;height:16px;object-fit:contain}:global(.polaria-select-trigger .polaria-polarity-icon){width:14px;height:14px;flex-basis:14px}:global(.polaria-select-menu){position:fixed;z-index:120;top:calc(100% + 3px);left:0;max-width:min(440px,85vw);max-height:min(52vh,420px);display:flex;flex-direction:column;overflow:hidden;background:#0b1119;border:1px solid var(--app-focus);border-radius:3px;box-shadow:0 14px 36px #000c}:global(.polaria-select-menu[hidden]){display:none}:global(.polaria-select-search[hidden]){display:none}:global(.polaria-select-search){flex:0 0 auto;margin:5px;padding:8px 9px;background:#101923;border:1px solid var(--app-line-soft);border-radius:2px;color:var(--app-text);font:inherit;font-size:10px;outline:none}:global(.polaria-select-search:focus){border-color:var(--app-focus)}:global(.polaria-select-options){overflow:auto;overscroll-behavior:contain;padding:3px;scrollbar-color:var(--app-line) #0b1119}:global(.polaria-select-option){display:flex;align-items:center;gap:8px;width:100%;min-height:28px;padding:6px 9px;border:1px solid transparent;border-radius:2px;background:transparent;color:var(--app-text);font:inherit;font-size:10px;text-align:left;cursor:pointer}:global(.polaria-select-option:hover),:global(.polaria-select-option.selected){border-color:color-mix(in srgb,var(--app-focus) 60%,transparent);background:color-mix(in srgb,var(--app-focus) 15%,#101923)}:global(.polaria-select-option:disabled){opacity:.42;cursor:not-allowed}:global(.polaria-select-option span){min-width:0;overflow-wrap:anywhere}:global(.polaria-select-empty){padding:12px;color:var(--app-muted);font-size:10px}

  .weapon-stats-panel{height:396px;max-height:396px;box-sizing:border-box;display:flex;flex-direction:column;overflow:hidden}
  .weapon-stats-panel>.subsection-heading{flex:0 0 auto}
  .weapon-stats-scroll{flex:1 1 auto;min-height:0;overflow-y:auto;overscroll-behavior:contain;padding-right:3px;scrollbar-width:none}
  :global(.weapon-stats-scroll::-webkit-scrollbar){display:none}
  .weapon-stats-error{margin:0 0 7px;padding:6px;color:#e49b86;background:#271915;border:1px solid #63362b;font-size:9px;overflow-wrap:anywhere}
  @media(max-width:1280px){.weapon-stats-panel{grid-column:1/-1;display:flex;grid-template-columns:none}.weapon-stats-scroll{width:100%}}

  :global(.scale-viewport:not(.scale-active)){display:contents}
  :global(.scale-viewport.scale-active){position:fixed;z-index:0;inset:0;display:flex;align-items:flex-start;justify-content:center;overflow:auto;overscroll-behavior:contain;background:var(--app-bg)}
  :global(.scale-viewport.scale-active > main.scaled-canvas){flex:none;margin:0;padding:0 12px;max-width:none}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench{height:calc(var(--canvas-height) - 72px);min-height:calc(var(--canvas-height) - 72px)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .layout.sim-layout .right-column{grid-template-columns:minmax(0,1.65fr) minmax(330px,.9fr);gap:14px}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .layout.sim-layout{height:100%;min-height:0;align-items:stretch}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .layout.sim-layout .right-column{height:100%;min-height:0;align-items:stretch}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .layout.sim-layout .panel{min-height:0;overflow-y:auto;overscroll-behavior:contain}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .squad-panel{display:flex;height:100%;min-height:0;flex-direction:column;overflow:hidden}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-editor-scroll{flex:1 1 auto;min-height:0;overflow-y:auto;overscroll-behavior:contain;padding-right:6px;scrollbar-color:var(--app-line) transparent;scrollbar-width:thin}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-loadout-layout{display:grid;grid-template-columns:minmax(245px,1.15fr) minmax(520px,3fr) minmax(225px,.8fr);gap:12px;align-items:start}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-loadout-layout.jade-frame-layout{grid-template-columns:minmax(245px,1.15fr) minmax(0,3.8fr)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .jade-special-slots{grid-template-columns:repeat(4,minmax(0,1fr));gap:8px;margin-bottom:10px}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-stats-panel{align-self:stretch;display:flex;height:100%;min-height:100%;flex-direction:column;box-sizing:border-box;padding:11px;border:1px solid var(--app-line-soft);background:linear-gradient(180deg,#0d151e,#0a0f15);border-radius:var(--app-radius)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-stats-panel .subsection-heading{margin:2px 0 12px}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-stats{margin-top:7px;padding-top:7px;border-top:1px solid var(--app-line-soft)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-stats> b{display:block;margin:0 0 2px;color:#ed5cce;font-size:12px;letter-spacing:.04em}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-stats-panel .weapon-stat-row{padding:5px 0}
  :global(.scale-viewport.scale-active > main.scaled-canvas) button.frame-stat-filter{width:100%;border:0;border-bottom:1px solid color-mix(in srgb,var(--app-line-soft) 65%,transparent);background:transparent;text-align:left;cursor:pointer}
  :global(.scale-viewport.scale-active > main.scaled-canvas) button.frame-stat-filter:hover,:global(.scale-viewport.scale-active > main.scaled-canvas) button.frame-stat-filter.active{background:color-mix(in srgb,var(--app-accent) 9%,transparent)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) button.frame-stat-filter:hover span,:global(.scale-viewport.scale-active > main.scaled-canvas) button.frame-stat-filter.active span{color:var(--app-accent)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .clear-frame-filter{margin-left:8px;padding:2px 5px;border:1px solid var(--app-line-soft);background:transparent;color:var(--app-accent);font-size:8px;cursor:pointer}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-grid{display:grid;grid-template-columns:repeat(5,minmax(0,1fr));gap:5px;margin-top:auto;padding-top:14px}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tile{position:relative;z-index:1;display:grid;place-items:center;aspect-ratio:1/1;min-width:0;padding:3px;border:1px solid var(--app-line-soft);border-radius:2px;background:linear-gradient(145deg,#101923,#0a1016);color:var(--app-text);cursor:pointer}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tile:hover,:global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tile:focus-visible{z-index:20;border-color:var(--app-focus);outline:none;box-shadow:0 0 0 1px color-mix(in srgb,var(--app-focus) 28%,transparent)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-icon{position:relative;display:grid;place-items:center;width:100%;height:100%;overflow:hidden;background:radial-gradient(circle,color-mix(in srgb,var(--app-accent) 9%,#111923),#080d13 72%)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-icon img{width:100%;height:100%;object-fit:contain;image-rendering:auto}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-icon>small{position:absolute;top:1px;left:2px;color:#dce7f1;font-size:7px;text-shadow:0 1px 3px #000}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .passive-ability-icon{color:#d5c7ff;font-size:22px;text-shadow:0 0 10px #8f6dff}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-infused{position:absolute;right:2px;top:2px;padding:1px 3px;background:var(--app-accent);color:#07111a;font-size:7px;font-style:normal;font-weight:800}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tooltip{position:absolute;z-index:30;left:50%;bottom:calc(100% + 7px);display:grid;gap:5px;width:min(220px,70vw);padding:9px 10px;transform:translateX(-50%);visibility:hidden;opacity:0;pointer-events:none;text-align:left;background:#0a1119;border:1px solid var(--app-focus);border-radius:3px;box-shadow:0 10px 28px #000d;transition:opacity .12s ease}
  :global(.scale-viewport.scale-active > main.scaled-canvas .frame-ability-tooltip.ability-tooltip){position:fixed;inset:auto;right:auto;bottom:auto;margin:0;transform:none;width:min(410px,72vw);max-height:calc(100vh - 16px);gap:0;padding:0;overflow:auto;visibility:hidden;opacity:0;pointer-events:none;background:#050a16;border:1px solid #142448;border-radius:0;box-shadow:0 14px 36px #000e}
  :global(.scale-viewport.scale-active > main.scaled-canvas .frame-ability-tooltip.ability-tooltip:popover-open){visibility:visible;opacity:1}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-heading){display:flex;flex-direction:column;align-items:flex-start;gap:2px;padding:13px 15px 9px;border-bottom:1px solid #15264a;background:#080e1d}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-heading>b){color:#f35bdc;font-size:20px;line-height:1.15;letter-spacing:.02em}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-heading>small){flex:0 0 auto;padding:0;border:0;color:#f35bdc;font-size:14px;font-weight:750;letter-spacing:0}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-art){position:relative;height:210px;display:grid;place-items:center;overflow:hidden;background:linear-gradient(145deg,#111a24,#0b1118 68%,#0d1620);border-bottom:1px solid var(--app-line-soft)}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-art img.ability-tooltip-backdrop){position:absolute;width:100%;height:100%;object-fit:cover;opacity:.06;filter:blur(12px) grayscale(1) brightness(.65)}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-art img.ability-tooltip-emblem){position:relative;width:132px;height:132px;object-fit:contain;filter:drop-shadow(0 0 12px color-mix(in srgb,var(--app-accent) 24%,transparent))}
  :global(.scale-viewport.scale-active > main.scaled-canvas .frame-ability-tooltip.ability-tooltip > .frame-ability-copy){display:block;padding:13px 15px 11px;color:#aab8c5;font-size:14px;line-height:1.4;white-space:pre-line}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-scaling){display:block;padding:9px 13px 12px;background:var(--ed-panel);border-top:1px solid var(--app-line-soft)}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-scaling>b){display:block;margin:0 0 6px;color:var(--app-accent);font-size:9px;letter-spacing:.1em}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-scaling-grid){display:grid;grid-template-columns:1fr;gap:1px}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-scaling-grid>span){display:flex;justify-content:space-between;gap:10px;padding:3px 0;color:var(--app-muted);font-size:13px}
  :global(.scale-viewport.scale-active > main.scaled-canvas .ability-tooltip-scaling-grid>span b){color:var(--app-text);font-size:13px}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tile:first-child .frame-ability-tooltip:not(.ability-tooltip){left:0;transform:none}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tile:last-child .frame-ability-tooltip:not(.ability-tooltip){left:auto;right:0;transform:none}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tile:hover .frame-ability-tooltip,:global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tile:focus-visible .frame-ability-tooltip{visibility:visible;opacity:1}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tooltip>b{color:var(--app-accent);font-size:10px}
  :global(.scale-viewport.scale-active > main.scaled-canvas .frame-ability-tooltip > .frame-ability-copy){color:#c1c9d0;font-size:9px;line-height:1.4}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-ability-tooltip>small{color:#c1c9d0;font-size:9px;line-height:1.4}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .ability-editor-summary{display:flex;align-items:flex-start;gap:14px;margin-bottom:18px;padding:12px;background:var(--app-control);border:1px solid var(--app-line-soft)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .ability-editor-summary img{width:54px;height:54px;object-fit:contain;flex:0 0 auto}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .ability-editor-summary p{margin:0;color:#dce4ea;font-size:11px;line-height:1.5}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-special-slots{display:grid;gap:10px;min-width:0}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .jade-special-slots .frame-special-card{min-width:0;padding:5px}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-special-card{min-width:0;padding:9px;border:1px solid color-mix(in srgb,var(--app-line) 75%,transparent);background:linear-gradient(145deg,#0e1720,#0a1016)}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-special-mod{display:flex;flex-direction:column;gap:5px;margin:0}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-special-mod > :global(.mod-card-host.equipped){width:min(190px,100%);align-self:center}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-special-mod > .slot-dropzone{width:min(190px,100%);max-width:100%;min-width:0;aspect-ratio:190 / 145;align-self:center}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-slots-grid{max-width:none}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-mod-library{flex:0 0 auto;margin:10px 0 0}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .loadout-rail{height:100%}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .mod-library{max-height:none}
  :global(.scale-viewport.scale-active > main.scaled-canvas) .mod-library-grid{grid-auto-columns:190px;grid-template-rows:repeat(2,132px);height:290px;max-height:290px;gap:13px 12px;padding:13px 3px 0;margin-top:-10px}
  :global(.scale-viewport.scale-active > main.scaled-canvas) :global(.mod-library-grid > .mod-card-host.library){width:190px;height:145px;margin-top:-13px}
  :global(.scale-viewport.scale-active > main.scaled-canvas) :global(.mod-library-grid .mod-card-face){top:13px;width:190px;height:102px}
  @media(max-width:1280px){
    :global(.scale-viewport.scale-active > main.scaled-canvas) .weapon-slot-layout{grid-template-columns:minmax(245px,1.15fr) minmax(520px,3fr) minmax(225px,.8fr)}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .frame-loadout-layout.jade-frame-layout{grid-template-columns:minmax(225px,1fr) minmax(0,3fr)}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .weapon-stats-panel{grid-column:auto;display:flex;flex-direction:column;grid-template-columns:none}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .weapon-stats-scroll{width:auto}
  }
  @media(max-width:900px){
    :global(.scale-viewport.scale-active > main.scaled-canvas){padding:0 12px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .topbar-page-title{display:block}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .topbar{height:68px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench{grid-template-columns:220px minmax(0,1fr);gap:17px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench.rail-collapsed{grid-template-columns:60px minmax(0,1fr)}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .loadout-rail{position:sticky;top:14px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .status{font-size:11px}
  }
  @media(max-width:740px){
    :global(.scale-viewport.scale-active > main.scaled-canvas) .weapon-slot-layout{grid-template-columns:minmax(245px,1.15fr) minmax(520px,3fr) minmax(225px,.8fr)}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .weapon-special-slots{grid-template-columns:minmax(0,1fr)}
  }
  @media(max-width:700px){
    :global(.scale-viewport.scale-active > main.scaled-canvas) .weapon-slots-grid{grid-template-columns:repeat(4,minmax(0,1fr))}
  }
  @media(max-width:650px){
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench{grid-template-columns:220px minmax(0,1fr)}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench.rail-collapsed{grid-template-columns:60px minmax(0,1fr)}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .loadout-rail{position:sticky;display:grid;grid-template-columns:1fr;justify-content:initial}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench:not(.rail-collapsed) .rail-heading{width:auto;grid-column:auto;justify-content:space-between}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench:not(.rail-collapsed) .rail-divider{display:block;grid-column:auto}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench:not(.rail-collapsed) .rail-simulate{width:auto;height:auto;grid-column:auto;justify-content:flex-start;padding:12px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench:not(.rail-collapsed) .rail-item{width:auto;height:auto;min-height:42px;display:grid;grid-template-columns:38px minmax(0,1fr) 12px;place-items:initial;padding:7px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .workbench:not(.rail-collapsed) .rail-copy,:global(.scale-viewport.scale-active > main.scaled-canvas) .workbench:not(.rail-collapsed) .rail-item i,:global(.scale-viewport.scale-active > main.scaled-canvas) .workbench:not(.rail-collapsed) .rail-sim-label,:global(.scale-viewport.scale-active > main.scaled-canvas) .workbench:not(.rail-collapsed) .rail-simulate i{display:block}
  }
  @media(max-width:740px){
    :global(.scale-viewport.scale-active > main.scaled-canvas) .mod-library{max-height:264px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .mod-library-grid{grid-template-rows:repeat(2,132px);grid-auto-columns:190px;height:290px;max-height:290px;gap:13px 12px;padding:13px 3px 0;margin-top:-10px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) :global(.mod-library-grid > .mod-card-host.library){width:190px;height:145px;margin-top:-13px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) :global(.mod-library-grid .mod-card-face){top:13px;width:190px;height:102px}
  }
  @media(max-width:700px){
    :global(.scale-viewport.scale-active > main.scaled-canvas) .mod-library{margin:12px -10px -10px;padding:9px 10px 8px}
  }
  @media(max-width:480px){
    :global(.scale-viewport.scale-active > main.scaled-canvas) .topbar{height:68px}
    :global(.scale-viewport.scale-active > main.scaled-canvas) .panel{padding:21px}
  }
  .frame-select-row{display:flex;align-items:center;gap:8px;min-width:0}
  .frame-select-row>span{color:#a8afac;font-size:9px;font-weight:800;letter-spacing:.8px;white-space:nowrap}
  .frame-select-row select{height:40px;padding:8px 11px;background:var(--app-control);border:1px solid var(--app-line);border-radius:3px;color:var(--app-text);font-size:11px}
  .focus-page{display:grid;align-content:start;gap:10px}.focus-page>.panel{padding:14px}.focus-page .field{max-width:520px;margin:0}.focus-node-panel{display:grid;gap:10px}.focus-node-controls{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px}.focus-node-controls>.field{width:100%;max-width:none;align-self:stretch}.focus-node-controls>.field select{min-height:40px}.focus-node-controls>.steel-toggle{min-width:0}.focus-node-controls>.steel-toggle:last-child{grid-column:1/-1}.focus-effect-active{border-color:color-mix(in srgb,var(--app-accent) 70%,var(--app-line))}.focus-strength-readout{display:flex;justify-content:space-between;align-items:center;padding-top:9px;border-top:1px solid var(--app-line-soft);color:var(--app-muted);font-size:10px}.focus-strength-readout b{color:var(--app-accent);font-size:13px}.focus-catalog-panel{display:grid;gap:10px}.focus-data-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px}.focus-data-node{min-width:0;padding:8px;background:var(--app-control);border:1px solid var(--app-line-soft);border-radius:var(--app-radius)}.focus-data-node-heading{display:flex;align-items:start;justify-content:space-between;gap:6px}.focus-data-node-heading b{font-size:10px}.focus-data-node-heading span,.focus-data-node>small{font-size:9px;color:var(--app-muted)}.focus-data-node>p{margin:6px 0 0;font-size:9px;line-height:1.35;color:var(--app-accent);text-transform:capitalize}.focus-data-node>p span{color:var(--app-muted)}.focus-data-node>p.focus-data-unmodeled{color:var(--app-muted);text-transform:none}.focus-data-node details{margin-top:6px;border-top:1px solid var(--app-line-soft);padding-top:5px}.focus-data-node summary{font-size:9px;color:var(--app-focus);cursor:pointer}.focus-data-node ol{display:grid;gap:4px;padding-left:22px;margin:6px 0 0}.focus-data-node li{font-size:8px;color:var(--app-muted);padding-left:2px}.focus-data-node li span{display:block;color:var(--app-text);line-height:1.3}.focus-data-node li b{font-weight:700;color:var(--app-muted)}.focus-data-unavailable p{margin:5px 0 0;color:var(--app-muted);font-size:10px}.focus-catalog-panel>.fineprint{margin-top:0}@media(max-width:900px){.focus-data-grid{grid-template-columns:repeat(2,minmax(0,1fr))}}@media(max-width:560px){.focus-data-grid{grid-template-columns:1fr}}
  .companion-panel{display:grid;gap:12px}.companion-header{display:flex;align-items:end;justify-content:space-between;gap:18px}.companion-header .field{width:min(420px,46%);margin:0}.companion-screen-label{align-self:center;padding:8px 11px;border:1px solid var(--app-line);color:var(--app-focus);background:color-mix(in srgb,var(--app-focus) 8%,var(--app-control));font-size:9px;font-weight:800;letter-spacing:.7px}.companion-empty{min-height:190px;display:grid;align-content:center;justify-items:center;gap:7px;border:1px dashed var(--app-line-soft);color:var(--app-text)}.companion-empty small{color:var(--app-muted);font-size:10px}.companion-build-layout{display:grid;grid-template-columns:minmax(210px,.95fr) minmax(0,3fr);gap:10px;align-items:stretch}.companion-stats{align-content:start;padding:12px;background:color-mix(in srgb,var(--app-control) 70%,var(--ed-bg))}.companion-stats .subsection-heading{margin:0 0 10px}.companion-stats .frame-vitals-list{display:grid}.companion-genetics{display:grid;gap:7px;margin-top:12px;padding-top:10px;border-top:1px solid var(--app-line-soft)}.companion-genetics .subsection-heading{margin:0}.genetics-columns{display:grid;grid-template-columns:1fr 1fr;gap:7px}.genetics-columns fieldset{display:grid;gap:5px;min-width:0;margin:0;padding:6px;border:1px solid var(--app-line-soft)}.genetics-columns legend,.genetics-resistance>b,.genetics-polarities>b{padding:0 3px;color:var(--app-muted);font-size:8px;font-weight:800;letter-spacing:.55px}.genetics-columns label{display:flex;align-items:center;gap:5px;min-width:0;color:var(--app-text);font-size:9px;cursor:pointer}.genetics-columns label input{flex:0 0 auto;margin:0;accent-color:var(--app-accent)}.genetics-columns label span{display:grid;min-width:0}.genetics-columns label small{color:var(--app-muted);font-size:8px;white-space:nowrap}.genetics-resistance,.genetics-polarities{display:grid;gap:4px}.genetics-resistance>div{display:flex;flex-wrap:wrap;gap:4px}.genetics-resistance>div span{display:flex;gap:4px;padding:3px 5px;background:var(--app-control);color:var(--app-muted);font-size:8px}.genetics-resistance strong{color:var(--app-text)}.genetics-polarities>span{color:var(--app-text);font-size:9px}.companion-equipment{min-width:0}.companion-slot-grid{display:grid;grid-template-columns:repeat(5,minmax(0,1fr));gap:9px;align-content:start}.companion-slot-grid.claw-slots{grid-template-columns:repeat(4,minmax(0,1fr))}.companion-slot{display:flex;min-width:0;min-height:156px;flex-direction:column;gap:4px;padding:5px;border:1px solid var(--app-line-soft);background:linear-gradient(145deg,#0e1720,#0a1016)}.companion-slot .slot-options{min-height:24px;flex-wrap:nowrap}.companion-slot .slot-options select{max-width:118px;padding:4px 6px;font-size:9px}.companion-slot .rank-control{gap:4px;font-size:8px}.companion-slot .rank-control input{width:39px;padding:4px}.companion-slot .slot-dropzone{flex:1;min-height:110px}.companion-slot:has(:global(.mod-card-host.equipped)){justify-content:start}.companion-slot :global(.mod-card-host.equipped){width:100%;height:auto;min-width:0;flex:1}.companion-slot :global(.mod-card-host.equipped .mod-card-face){width:100%;height:100%}.companion-slot.drop-match{border-color:#5bd98c;box-shadow:0 0 0 1px #5bd98c55,inset 0 0 20px #2bcb6d24}.companion-slot.drop-mismatch{border-color:#ee5766;box-shadow:0 0 0 1px #ee576655}.companion-slot.drop-neutral{border-color:var(--app-accent)}.companion-stance{max-width:340px;margin:0 0 10px}.companion-stance :global(.polaria-select){width:100%}.companion-library{position:relative;margin:0;padding:12px;border:1px solid var(--app-line-soft);background:var(--ed-panel);box-shadow:none;backdrop-filter:none}.companion-library .subsection-heading{margin:0 0 8px}.companion-library .search{margin:0 0 10px}.companion-mod-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(142px,1fr));gap:10px;max-height:360px;overflow:auto;padding:2px 3px 8px;overscroll-behavior:contain}.companion-mod-grid :global(.mod-card-host.library){width:100%;height:112px;min-width:0}.companion-mod-grid :global(.mod-card-face){top:10px;width:100%;height:78px}
  @media(max-width:850px){.companion-build-layout{grid-template-columns:minmax(0,1fr)}.companion-slot-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.companion-slot-grid.claw-slots{grid-template-columns:repeat(2,minmax(0,1fr))}.companion-header{align-items:stretch;flex-direction:column}.companion-header .field{width:100%}.companion-screen-label{align-self:flex-start}}

  .parazon-page{display:grid;align-content:start;gap:12px}.parazon-build-panel{display:grid;gap:0}.parazon-heading{margin:0 0 10px}.parazon-slots-grid{grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}.parazon-slot{min-height:178px;padding:8px}.parazon-slot-controls,.parazon-slot-label{display:flex;align-items:center;justify-content:space-between;min-height:24px;color:var(--app-muted);font-size:8px;font-weight:800;letter-spacing:.65px}.parazon-slot-controls .rank-control{gap:5px;font-size:8px}.parazon-slot-controls .rank-control input{width:42px;height:22px;padding:2px 4px;font-size:10px}.parazon-slot .slot-dropzone{width:min(190px,100%);min-height:0;aspect-ratio:190 / 145;align-self:center}.parazon-slot>:global(.mod-card-host.equipped){width:min(190px,100%);height:145px;align-self:center}.parazon-slot.drop-neutral{border-color:var(--app-accent)}.parazon-power-drain{margin-top:12px}.parazon-library{position:relative;margin:0;padding:12px;border:1px solid var(--app-line-soft);background:var(--ed-panel);box-shadow:none;backdrop-filter:none}.parazon-library .subsection-heading{margin:0 0 8px}.parazon-library .search{margin:0 0 10px}.parazon-mod-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(190px,1fr));gap:12px;max-height:390px;overflow:auto;padding:2px 3px 8px;overscroll-behavior:contain}.parazon-mod-grid :global(.mod-card-host.library){width:100%;height:auto;min-width:0;aspect-ratio:190 / 102}.parazon-mod-grid :global(.mod-card-face){width:100%;height:auto;aspect-ratio:190 / 102}
  @media(max-width:700px){.parazon-slots-grid{grid-template-columns:1fr}.parazon-mod-grid{grid-template-columns:repeat(auto-fill,minmax(150px,1fr))}}
  .update-button{flex:none;padding:5px 8px;border:1px solid var(--app-line);border-radius:var(--app-radius);background:var(--app-control);color:var(--app-muted);font-size:8px;font-weight:800;letter-spacing:.45px;white-space:nowrap;cursor:pointer}.update-button:hover:not(:disabled){border-color:var(--app-focus);color:var(--app-focus)}.update-button.update-available{border-color:var(--app-accent);color:var(--app-accent)}.update-button.update-error{border-color:var(--ed-danger);color:var(--ed-danger)}.update-button:disabled{opacity:.7;cursor:progress}
  .developer-trace{margin-top:12px;padding:10px;border:1px solid var(--app-line-soft);background:var(--app-control);font-size:10px}.developer-trace>summary{color:var(--app-focus);font-weight:800;cursor:pointer}.developer-trace-controls{display:flex;flex-wrap:wrap;align-items:end;gap:8px;margin-top:10px}.developer-trace-controls label{display:grid;gap:4px;min-width:150px}.developer-trace-controls label>span{font-size:8px;letter-spacing:.7px;color:var(--app-muted);font-weight:800}.developer-trace-controls select{max-width:250px;padding:6px 8px;background:var(--app-control);border:1px solid var(--app-line);color:var(--app-text)}.developer-trace-controls button{padding:7px 10px;border:1px solid var(--app-line);background:var(--ed-panel);color:var(--app-text);cursor:pointer}.developer-trace-controls button:hover{border-color:var(--app-focus);color:var(--app-focus)}.developer-trace-message{margin:8px 0;color:var(--app-focus);font-size:9px}.developer-trace pre{max-height:420px;overflow:auto;margin:9px 0 0;padding:10px;background:#05090e;border:1px solid var(--app-line-soft);color:#bfced7;font:9px/1.45 ui-monospace,SFMono-Regular,Consolas,monospace;white-space:pre;tab-size:2}
  .developer-capture{display:flex;align-items:center;gap:8px;margin:12px 0;padding:9px 10px;border:1px solid var(--app-line-soft);background:var(--app-control);cursor:pointer}.developer-capture>input{accent-color:var(--app-accent)}.developer-capture>span{display:grid;gap:3px}.developer-capture b{font-size:10px}.developer-capture small{font-size:9px;color:var(--app-muted)}
</style>
