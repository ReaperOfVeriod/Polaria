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
