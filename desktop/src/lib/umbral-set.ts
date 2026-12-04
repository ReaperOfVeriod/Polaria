const UMBRAL_MODS = new Set(['umbral intensify', 'umbral vitality', 'umbral fiber']);

export function umbralSetMultiplier(modName: string, equippedCount: number) {
  if (!UMBRAL_MODS.has(modName.trim().toLowerCase())) return 1;
  if (equippedCount >= 3) return modName.trim().toLowerCase() === 'umbral intensify' ? 1.75 : 1.8;
  if (equippedCount === 2) return modName.trim().toLowerCase() === 'umbral intensify' ? 1.25 : 1.3;
  return 1;
}

export function umbralSetDisplayStats(modName: string, stats: string[], equippedCount: number) {
  const multiplier = umbralSetMultiplier(modName, equippedCount);
  if (multiplier <= 1) return stats;

  return stats.map(stat => stat.replace(/([+-]?\d+(?:\.\d+)?)%/g, (_match, raw: string) => {
    const value = Number(raw) * multiplier;
    const formatted = Number(value.toFixed(2)).toString();
    return `${value > 0 && stat.includes('+') ? '+' : ''}${formatted}%`;
  }));
}
