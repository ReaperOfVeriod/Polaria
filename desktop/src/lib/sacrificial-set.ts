const SACRIFICIAL_MODS = new Set(['sacrificial pressure', 'sacrificial steel']);

export function sacrificialSetMultiplier(modNames: string[]) {
  const equipped = new Set(modNames.map(name => name.trim().toLowerCase()));
  return equipped.has('sacrificial pressure') && equipped.has('sacrificial steel') ? 1.25 : 1;
}

export function sacrificialSetDisplayStats(modName: string, stats: string[], multiplier: number) {
  if (multiplier <= 1 || !SACRIFICIAL_MODS.has(modName.trim().toLowerCase())) return stats;

  return stats.map(stat => stat
    .replace(/([+-]?\d+(?:\.\d+)?)%\s+(Melee Damage)\b/i, (_match, raw: string, label: string) => {
      const value = Number(raw) * multiplier;
      return `${value >= 0 && stat.includes('+') ? '+' : ''}${Number(value.toFixed(2))}% ${label}`;
    })
    .replace(/\bx(\d+(?:\.\d+)?)\s+(Damage to Sentients)\b/i, (_match, raw: string, label: string) => {
      const value = (Number(raw) * multiplier).toFixed(1);
      return `x${value} ${label}`;
    })
    .replace(/([+-]?\d+(?:\.\d+)?)%\s+(Critical Chance)\b/i, (_match, raw: string, label: string) => {
      const value = Number(raw) * multiplier;
      return `${value >= 0 && stat.includes('+') ? '+' : ''}${Number(value.toFixed(2))}% ${label}`;
    }));
}
