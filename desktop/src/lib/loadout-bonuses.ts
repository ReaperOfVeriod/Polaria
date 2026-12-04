export type EmeraldShard = {
  effect: string;
  tauforged: boolean;
};

export type LoadoutBonus = {
  source: string;
  kind: string;
  value: number;
};

/** Convert the Emerald shard UI state into the engine's corrosive stack input. */
export function emeraldCorrosiveBonuses(shards: EmeraldShard[], enabled: boolean): LoadoutBonus[] {
  if (!enabled) return [];
  return shards.flatMap((shard, index) => {
    if (shard.effect !== 'emeraldCorrosiveStacks') return [];
    return [{
      source: `Archon Shard ${index + 1} · ${shard.tauforged ? 'Tauforged Emerald' : 'Emerald'}`,
      kind: 'corrosiveStatusStackBonus',
      value: shard.tauforged ? 3 : 2,
    }];
  });
}

/** Styanax gains 1 percentage point of weapon crit chance per 40 current shields. */
export function styanaxPassiveBonuses(frameName: string, currentShields: number): LoadoutBonus[] {
  const baseName = frameName.toLowerCase().replace(/\s+prime$/i, '');
  if (baseName !== 'styanax' || !Number.isFinite(currentShields) || currentShields <= 0) return [];
  return [{
    source: 'Styanax Passive · Hoplite (assuming full shields)',
    kind: 'critChanceFlat',
    value: currentShields / 40,
  }];
}
