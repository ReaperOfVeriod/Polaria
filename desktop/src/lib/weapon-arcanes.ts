export type WeaponArcaneEffect = {
  kind: string;
  perStack: number;
  maxStacks: number;
  element?: string;
  heavyAttackOnly?: boolean;
  headshotOnly?: boolean;
  requiresActive?: boolean;
  reloadSpeedPct?: number;
  headshotDamagePct?: number;
};

export type WeaponArcaneDefinition = {
  weaponSlot: 'primary' | 'secondary' | 'melee';
  weaponCompatibility: 'all' | 'bow' | 'shotgun';
  name: string;
  rankStats: string[][];
};

export function weaponArcaneFitsWeapon(arcane: WeaponArcaneDefinition, weaponClass = '', weaponUniqueName = ''): boolean {
  if (arcane.weaponCompatibility === 'all') return true;
  const identity = `${weaponClass} ${weaponUniqueName}`.toLowerCase();
  if (arcane.weaponCompatibility === 'bow') return identity.includes('bow');
  return /shotgun/.test(identity) || weaponClass === 'Shotgun Sidearm';
}

export function weaponArcaneEffects(arcane: WeaponArcaneDefinition, rankValue: number): WeaponArcaneEffect[] {
  const rank = Math.max(0, Math.min(arcane.rankStats.length - 1, Math.trunc(Number(rankValue) || 0)));
  const text = (arcane.rankStats[rank] ?? []).join(' ').replace(/<[^>]*>/g, ' ');
  const stackCount = text.match(/Stacks up to\s+(\d+)x/i);
  const percentageCap = text.match(/up to\s+([\d.]+)%/i);
  const stackLimit = (perStack: number, fallback = 0) => stackCount
    ? Number(stackCount[1])
    : percentageCap && perStack > 0
      ? Math.floor(Number(percentageCap[1]) / perStack)
      : fallback;
  const one = (kind: string, perStack: number, maxStacks: number, options: Partial<WeaponArcaneEffect> = {}): WeaponArcaneEffect[] =>
    perStack > 0 ? [{ kind, perStack, maxStacks, ...options }] : [];

  if (arcane.name === 'Primary Frostbite' || arcane.name === 'Primary Blight') {
    const critDamage = Number(text.match(/\+?([\d.]+)%\s*Critical Damage/i)?.[1] ?? 0);
    const multishot = Number(text.match(/\+?([\d.]+)%\s*Multishot/i)?.[1] ?? 0);
    const cap = stackCount ? Number(stackCount[1]) : 40;
    return [...one('critDamagePct', critDamage, cap), ...one('multishotPct', multishot, cap)];
  }
  if (arcane.name === 'Primary Crux') {
    const perStack = Number(text.match(/\+?([\d.]+)%\s*Status Chance/i)?.[1] ?? 0);
    return one('statusChancePct', perStack, stackLimit(perStack));
  }
  if (arcane.name === 'Cascadia Flare') {
    const perStack = Number(text.match(/\+?([\d.]+)%\s*Damage/i)?.[1] ?? 0);
    return one('damagePct', perStack, stackLimit(perStack));
  }
  if (arcane.name === 'Secondary Shiver') {
    const perStack = Number(text.match(/\+?([\d.]+)%\s*damage per Cold Status/i)?.[1] ?? 0);
    return one('targetDamageVulnerabilityPct', perStack, 10);
  }
  if (arcane.name === 'Melee Retaliation') {
    const perStack = Number(text.match(/\+?([\d.]+)%\s*Melee Damage/i)?.[1] ?? 0);
    return one('damagePct', perStack, stackLimit(perStack));
  }
  if (arcane.name === 'Cascadia Overcharge') {
    const perStack = Number(text.match(/\+?([\d.]+)%\s*Critical Chance/i)?.[1] ?? 0);
    return one('critChanceFlat', perStack, 1, { requiresActive: true });
  }
  if (arcane.name === 'Cascadia Accuracy') {
    const perStack = Number(text.match(/\+?([\d.]+)%\s*Critical Chance on Weak Point Hits?/i)?.[1] ?? 0);
    return one('critChanceFlat', perStack, 1, { requiresActive: true, headshotOnly: true });
  }
  if (arcane.name === 'Melee Careen') {
    const multiplier = Number(text.match(/x([\d.]+)\s*Melee Damage against Frozen enemies/i)?.[1] ?? 1);
    return one('multiplicativeDamagePct', Math.max(0, multiplier - 1) * 100, 1, { requiresActive: true });
  }
  if (arcane.name === 'Melee Assimilation') {
    const perStack = Number(text.match(/\+?([\d.]+)%\s*Melee Damage on Heavy Attack/i)?.[1] ?? 0);
    return one('damagePct', perStack, 1, { requiresActive: true, heavyAttackOnly: true });
  }

  // Keep the generic stack parser limited to effects with known weapon-hit
  // semantics. Other rank text may contain the word "damage" while describing
  // a different trigger, target pool, or weapon stat and must not be guessed.
  if (!/(Merciless|Deadhead|Dexterity|Exposure|Animosity)$/.test(arcane.name)) return [];
  const kind = arcane.name.endsWith('Exposure') ? 'elementalPct' : arcane.name.endsWith('Animosity') ? 'critChanceFlat' : 'damagePct';
  const statPattern = kind === 'elementalPct'
    ? /([\d.]+)%\s*Corrosive Damage/i
    : kind === 'critChanceFlat'
      ? /([\d.]+)%\s*Critical Chance/i
      : /([\d.]+)%\s*Damage/i;
  const perStack = Number(text.match(statPattern)?.[1] ?? 0);
  if (!perStack) return [];
  return [{
    kind,
    perStack,
    maxStacks: stackLimit(perStack),
    ...(kind === 'elementalPct' ? { element: 'Corrosive' } : {}),
    ...(arcane.name.endsWith('Animosity') ? { heavyAttackOnly: true } : {}),
    ...(arcane.name.endsWith('Merciless') ? { reloadSpeedPct: Number(text.match(/([\d.]+)%\s*Reload Speed/i)?.[1] ?? 0) } : {}),
    ...(arcane.name.endsWith('Deadhead') ? { headshotDamagePct: Number(text.match(/([\d.]+)%\s*(?:to\s+)?Headshot Multiplier/i)?.[1] ?? 0) } : {}),
  }];
}
