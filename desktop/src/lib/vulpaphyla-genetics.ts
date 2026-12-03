/** Reviewed Vulpaphyla component data. Sources: WARFRAME Wiki Vulpaphyla and Mutagen pages. */
export const VULPAPHYLA_MUTAGENS = [
  { name: 'Adra', resistances: ['Heat', 'Puncture'] },
  { name: 'Elsa', resistances: ['Electricity', 'Slash'] },
  { name: 'Zarim', resistances: ['Cold', 'Impact'] },
  { name: 'Phijar', resistances: ['Toxin', 'Slash'] },
] as const;

export const VULPAPHYLA_ANTIGENS = [
  { name: 'Desus', polarity: 'Vazarin' },
  { name: 'Virox', polarity: 'Madurai' },
  { name: 'Plagen', polarity: 'Naramon' },
  { name: 'Poxi', polarity: 'Penjaga' },
] as const;

export const VULPAPHYLA_RESISTANCE_PERCENT = 50;
export const VULPAPHYLA_DUPLICATE_RESISTANCE_PERCENT = 75;
