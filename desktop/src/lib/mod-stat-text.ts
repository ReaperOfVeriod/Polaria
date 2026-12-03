export type ModStatSegment =
  | { kind: 'text'; value: string }
  | { kind: 'icon'; src: string; label: string }
  | { kind: 'break' };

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

const readableTokens: Record<string, string> = {
  LOWER_IS_BETTER: '↓', ENERGY: 'Energy', HEALTH: 'Health', SHIELD: 'Shield',
  LINE_SEPARATOR: '\n', AFFINITY_SHARE: 'Affinity', OVERGUARD_GAIN: 'Overguard',
  MADURAI_CLEAN: 'Madurai', VAZARIN_CLEAN: 'Vazarin', NARAMON_CLEAN: 'Naramon',
  ZENURIK_CLEAN: 'Zenurik', UNAIRU_CLEAN: 'Unairu', ARCHWING: 'Archwing',
  SECONDARY_FIRE: 'Secondary fire', PRE_ATTACK: 'Before attack', USE: 'Use',
  ACTIVATE_ABILITY_1: 'Activate ability',
};

/** Parse Public Export's inline tokens into local icons and readable text. */
export function formatGameText(value: string): ModStatSegment[] {
  const formatted = value
    .replace(/\\n/g, '\n')
    .replace(/\r\n?/g, '\n')
    .replace(/\. Stacks up to 5x\./g, '.\nStacks up to 5x.')
    .trim();
  const segments: ModStatSegment[] = [];
  const token = /<([A-Za-z][A-Za-z0-9_]*)>/g;
  let cursor = 0;
  for (const match of formatted.matchAll(token)) {
    const index = match.index ?? 0;
    if (index > cursor) segments.push({ kind: 'text', value: formatted.slice(cursor, index) });
    const name = match[1];
    if (name === 'br') segments.push({ kind: 'break' });
    const icon = name.startsWith('DT_') ? iconForToken(name) : undefined;
    if (icon) segments.push({ kind: 'icon', src: `/damage-icons/${icon.src}`, label: icon.label });
    else if (name !== 'br') {
      const readable = readableTokens[name] ?? name.replace(/_/g, ' ').toLowerCase();
      if (readable === '\n') segments.push({ kind: 'break' });
      else segments.push({ kind: 'text', value: readable });
    }
    cursor = index + match[0].length;
  }
  if (cursor < formatted.length) segments.push({ kind: 'text', value: formatted.slice(cursor) });
  return segments;
}

export const formatModStat = formatGameText;

export function plainGameText(value: string) {
  return formatGameText(value).map(segment => segment.kind === 'text' ? segment.value : segment.kind === 'break' ? '\n' : segment.label).join('');
}

export const plainModStat = plainGameText;
