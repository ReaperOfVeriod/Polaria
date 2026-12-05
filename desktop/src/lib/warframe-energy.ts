export function arcaneBatteryBonus(armor: number, rankValue = 5): number {
  const rank = Math.max(0, Math.min(5, Math.trunc(Number(rankValue) || 0)));
  const energyPerArmor = [0.05, 0.1, 0.15, 0.2, 0.25, 0.3][rank];
  return Math.min(1000, Math.max(0, Number(armor) || 0) * energyPerArmor);
}

export function calculateMaxEnergy(options: {
  baseEnergy: number;
  energyModPct?: number;
  flatEnergy?: number;
  armor?: number;
  arcaneBatteryRank?: number | null;
}): number {
  const baseEnergy = Math.max(0, Number(options.baseEnergy) || 0);
  const energyModPct = Number(options.energyModPct) || 0;
  const flatEnergy = Math.max(0, Number(options.flatEnergy) || 0);
  const battery = options.arcaneBatteryRank == null
    ? 0
    : arcaneBatteryBonus(Number(options.armor) || 0, options.arcaneBatteryRank);
  return Math.max(0, baseEnergy * (1 + energyModPct / 100) + flatEnergy + battery);
}

export function violetMeleeCritBonus(tauforged: boolean, maxEnergy: number): number {
  const baseBonus = tauforged ? 37.5 : 25;
  return baseBonus * (maxEnergy > 500 ? 2 : 1);
}
