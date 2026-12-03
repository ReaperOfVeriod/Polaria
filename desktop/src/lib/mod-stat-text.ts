export type ModStatSegment =
  | { kind: 'text'; value: string }
  | { kind: 'icon'; src: string; label: string };

const damageIcons: Record<string, { src: string; label: string }> = {
  DT_IMPACT: { src: 'impact.png', label: 'Impact' },
  DT_PUNCTURE: { src: 'puncture.png', label: 'Puncture' },
  DT_SLASH: { src: 'slash.png', label: 'Slash' },
  DT_FIRE: { src: 'heat.png', label: 'Heat' },
  DT_FREEZE: { src: 'cold.png', label: 'Cold' },
  DT_ELECTRICITY: { src: 'electricity.png', label: 'Electricity' },
  DT_POISON: { src: 'toxin.png', label: 'Toxin' },
  DT_EXPLOSION: { src: 'blast.png', label: 'Blast' },
  DT_RADIATION: { src: 'radiation.png', label: 'Radiation' },
  DT_GAS: { src: 'gas.png', label: 'Gas' },
  DT_MAGNETIC: { src: 'magnetic.png', label: 'Magnetic' },
  DT_VIRAL: { src: 'viral.png', label: 'Viral' },
  DT_CORROSIVE: { src: 'corrosive.png', label: 'Corrosive' },
  DT_RADIANT: { src: 'void.png', label: 'Void' },
  DT_SENTIENT: { src: 'sentient.png', label: 'Tau' },
  DT_SENTIENT_COLOR: { src: 'sentient-symbol.png', label: 'Tau' },
};

function iconForToken(token: string) {
  const key = token.replace(/_COLOR(?:_NO_ADV)?$/, '').replace(/_NO_ADV$/, '');
  return damageIcons[token] ?? damageIcons[key];
}

export function formatModStat(value: string): ModStatSegment[] {
  const formatted = value
    .replace(/\\n/g, '\n')
    .replace(/\r\n?/g, '\n')
    .replace(/\. Stacks up to 5x\./g, '.\nStacks up to 5x.')
    .trim();
  const segments: ModStatSegment[] = [];
  const token = /<DT_([A-Z0-9_]+)>/g;
  let cursor = 0;
  for (const match of formatted.matchAll(token)) {
    const index = match.index ?? 0;
    if (index > cursor) segments.push({ kind: 'text', value: formatted.slice(cursor, index) });
    const icon = iconForToken(`DT_${match[1]}`);
    if (icon) segments.push({ kind: 'icon', src: `/damage-icons/${icon.src}`, label: icon.label });
    cursor = index + match[0].length;
  }
  if (cursor < formatted.length) segments.push({ kind: 'text', value: formatted.slice(cursor) });
  return segments;
}

export function plainModStat(value: string) {
  return formatModStat(value).map(segment => segment.kind === 'text' ? segment.value : '').join('');
}
