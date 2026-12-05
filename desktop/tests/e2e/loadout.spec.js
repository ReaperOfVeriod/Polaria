// @ts-nocheck
import { expect, test } from '@playwright/test';

const mod = {
  name: 'Serration', imageUrl: '', rarity: 'UNCOMMON', polarity: 'AP_ATTACK',
  baseDrain: 4, maxRank: 10, kind: 'RIFLE', isUtility: false,
  rankStats: Array.from({ length: 11 }, (_, rank) => [`+${rank * 16.5}% Damage`]),
  compatibility: 'RIFLE',
};
const galvanizedChamber = {
  ...mod, name: 'Galvanized Chamber', rarity: 'RARE', maxRank: 10,
  rankStats: Array.from({ length: 11 }, (_, rank) => [
    `+${rank * 8}% Multishot`,
    `On Kill:\r\n+${rank * 3}% Multishot for 20s. Stacks up to 5x.`,
  ]),
};
const sacrificialPressure = {
  ...mod, name: 'Sacrificial Pressure', rarity: 'LEGENDARY', polarity: 'AP_UMBRA',
  kind: 'MELEE', compatibility: 'MELEE',
  rankStats: Array.from({ length: 11 }, (_, rank) => [
    `+${rank * 11}% Melee Damage`,
    `x${(1 + rank * 0.033).toFixed(2)} Damage to Sentients`,
  ]),
};
const sacrificialSteel = {
  ...mod, name: 'Sacrificial Steel', rarity: 'LEGENDARY', polarity: 'AP_UMBRA',
  kind: 'MELEE', compatibility: 'MELEE',
  rankStats: Array.from({ length: 11 }, (_, rank) => [
    `+${rank * 22}% Critical Chance`,
    `x${(1 + rank * 0.033).toFixed(2)} Damage to Sentients`,
  ]),
};
const conditionOverload = {
  ...mod, name: 'Condition Overload', rarity: 'RARE', polarity: 'AP_ATTACK',
  kind: 'MELEE', compatibility: 'Melee', maxRank: 5,
  rankStats: [13.3, 26.7, 40, 53.3, 66.7, 80].map(value => [`+${value}% Damage per Status Type affecting the target`]),
};
const meleeElementalist = {
  ...mod, name: 'Melee Elementalist', rarity: 'UNCOMMON', polarity: 'AP_DEFENSE',
  kind: 'MELEE', compatibility: 'Melee', maxRank: 5,
  rankStats: Array.from({ length: 6 }, (_, rank) => [
    `+${rank * 15}% Status Damage`, `+${rank * 10}% Heavy Attack Wind Up Speed`,
  ]),
};
const galvanizedReflex = {
  ...mod, name: 'Galvanized Reflex', rarity: 'RARE', polarity: 'AP_ATTACK',
  kind: 'MELEE', compatibility: 'Melee', maxRank: 10,
  rankStats: [4.5, 9.1, 13.6, 18.2, 22.7, 27.3, 31.8, 36.4, 40.9, 45.5, 50].map(value => [`+${value}% Heavy Attack Efficiency`]),
};
const lifeStrike = {
  ...mod, name: 'Life Strike', rarity: 'RARE', polarity: 'AP_DEFENSE',
  kind: 'MELEE', compatibility: 'Melee', maxRank: 3,
  rankStats: [5, 10, 15, 20].map(value => [`+${value}% Life Steal on Heavy Attack`]),
};
const umbralIntensify = {
  ...mod, name: 'Umbral Intensify', rarity: 'LEGENDARY', polarity: 'AP_UMBRA',
  kind: 'WARFRAME', compatibility: 'WARFRAME',
  rankStats: Array.from({ length: 11 }, (_, rank) => [`+${rank * 4.4}% Ability Strength`, `+${rank * 1.1}% Tau Resistance`]),
};
const umbralVitality = {
  ...mod, name: 'Umbral Vitality', rarity: 'LEGENDARY', polarity: 'AP_UMBRA',
  kind: 'WARFRAME', compatibility: 'WARFRAME',
  rankStats: Array.from({ length: 11 }, (_, rank) => [`+${rank * 44}% Health`, `+${rank * 1.1}% Tau Resistance`]),
};
const umbralFiber = {
  ...mod, name: 'Umbral Fiber', rarity: 'LEGENDARY', polarity: 'AP_UMBRA',
  kind: 'WARFRAME', compatibility: 'WARFRAME',
  rankStats: Array.from({ length: 11 }, (_, rank) => [`+${rank * 10}% Armor`, `+${rank * 1.1}% Tau Resistance`]),
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript(({ modFixture, galvanizedFixture, sacrificialPressureFixture, sacrificialSteelFixture, conditionOverloadFixture, meleeElementalistFixture, galvanizedReflexFixture, lifeStrikeFixture, umbralFixtures }) => {
    window.__polariaE2E = { calls: [] };
    window.__TAURI_INTERNALS__ = {
      invoke: async (command, args = {}) => {
        window.__polariaE2E.calls.push({ command, args });
        if (command === 'initial_data') return {
          weapons: ['Braton', 'Exalted Umbra Blade'], primaryWeapons: ['Braton'], secondaryWeapons: ['Pyrana'],
          meleeWeapons: ['Arca Titron'], enemies: ['Lancer'], warframes: ['Nova Prime', 'Excalibur Umbra', 'Styanax Prime'],
          warframeAbilities: {
            'Excalibur Umbra': [
              { abilityName: 'Slash Dash', description: 'Dash through enemies.' },
              {
                abilityName: 'Radial Howl',
                abilityUniqueName: '/Lotus/Powersuits/Excalibur/Abilities/UmbraRadialRoarAbility',
                description: 'Let out a ferocious howl that stuns nearby enemies and removes Sentient resistances.',
                wikiScaling: { outputs: [
                  ['Blind duration:', { expr: 'DUR 15 %of', fmt: '2dec', suff: 's' }],
                  ['Radius:', { expr: 'RNG 25 %of', fmt: '1dec', suff: 'm' }],
                ] },
              },
              { abilityName: 'Radial Javelin', description: 'Impale nearby enemies.' },
              { abilityName: 'Exalted Blade', description: 'Summon the Exalted Blade.' },
            ],
            Valkyr: [{ abilityName: 'Rip Line' }, { abilityName: 'Warcry', description: 'Bolsters armor and attack speed.' }],
          },
          warframeStats: {
            'Nova Prime': { health: 270, shield: 270, armor: 135, energy: 215, sprintSpeed: 1.2 },
            'Excalibur Umbra': { health: 270, shield: 270, armor: 225, energy: 225, sprintSpeed: 1.0 },
            'Styanax Prime': { health: 370, shield: 1025, armor: 265, energy: 225, sprintSpeed: 1.0 },
          },
          focusCatalog: { available: false, schemaVersion: 4, schools: [] },
          companions: ['Panzer Vulpaphyla', 'Wyrm'], companionWeapons: ['Artax', 'Vulklok'], indexedRecords: 1,
        };
        if (command === 'mods_for_warframe') return umbralFixtures;
        if (command === 'riven_stat_options' || command === 'saved_loadouts' || command === 'mods_for_parazon') return [];
        if (command === 'companion_profile') return args.companion === 'Wyrm'
          ? { name: 'Wyrm', health: 560, shield: 250, armor: 80, power: 100, recoveryTime: 60, productCategory: 'Sentinels', description: 'Sentinel test profile.' }
          : { name: args.companion, health: 680, shield: 370, armor: 300, power: 100, recoveryTime: 60, productCategory: 'KubrowPets', description: 'Vulpaphyla test profile.' };
        if (command === 'mods_for_companion') return args.claws
          ? [
              { ...modFixture, name: 'Bite', kind: 'MELEE', maxRank: 10, compatibility: 'Claws' },
              { ...modFixture, name: 'Assassin Posture', kind: 'STANCE', maxRank: 3, compatibility: 'Claws' },
            ]
          : [
              { ...modFixture, name: 'Viral Quills', kind: 'KAVAT', maxRank: 3, compatibility: 'Panzer Vulpaphyla' },
              { ...modFixture, name: 'Enhanced Vitality', kind: 'SENTINEL', maxRank: 10, compatibility: 'COMPANION', rankStats: Array.from({ length: 11 }, (_, rank) => [`+${rank * 25}% Health`]) },
              { ...modFixture, name: 'Link Redirection', kind: 'SENTINEL', maxRank: 10, compatibility: 'COMPANION', rankStats: Array.from({ length: 11 }, (_, rank) => [`Increase Shield by +${rank * 12.5}% of Warframe's Max Shield`]) },
              { ...modFixture, name: 'Medi-Pet Kit', kind: 'SENTINEL', maxRank: 5, compatibility: 'COMPANION', rankStats: Array.from({ length: 6 }, (_, rank) => [`-${rank * 3}s Companion Recovery Time`]) },
              { ...modFixture, name: 'Fetch', kind: 'SENTINEL', maxRank: 5, compatibility: 'BEAST' },
            ];
        if (command === 'weapon_arcane_options') return [];
        if (command === 'mods_for_weapon') return [modFixture, galvanizedFixture, sacrificialPressureFixture, sacrificialSteelFixture, conditionOverloadFixture, meleeElementalistFixture, galvanizedReflexFixture, lifeStrikeFixture];
        if (command === 'weapon_profile') return {
          name: args.weapon, isMelee: args.weapon === 'Arca Titron' || args.weapon === 'Exalted Umbra Blade', weaponClass: args.weapon === 'Arca Titron' || args.weapon === 'Exalted Umbra Blade' ? 'Melee' : 'Rifle', attackModes: [{ id: 'default', label: 'Default', baseDamage: 24, isSlam: false, isHeavyAttack: false }, ...(args.weapon === 'Arca Titron' || args.weapon === 'Exalted Umbra Blade' ? [{ id: 'heavy', label: 'Heavy attack', baseDamage: 48, windUp: 0.6, isSlam: false, isHeavyAttack: true }] : [])],
          baseDamageTotal: 24, baseDamageByType: { Impact: 7.9, Puncture: 7.9, Slash: 8.2 },
          criticalChance: 0.12, criticalMultiplier: 1.6, statusChance: 0.06, fireRate: 8.75, magazineSize: 45, reloadTime: 2, multishot: 1,
        };
        if (command === 'preview_weapon_stats') return {};
        if (command === 'build_result') return {
          case: { simulationParams: { maxTime: 5 }, weaponStats: [{ finalCritChance: args.request?.critMode === 'noncrit' ? 0 : args.request?.critMode === 'crit' ? 100 : args.request?.loadoutBonuses?.find(bonus => bonus.source.startsWith('Styanax Passive'))?.value + 12 || 12 }] },
          simulation: { meanDps: 100, runs: [{ avgDps: 100, firstHitDamage: 123, ttk: '> 5.000s', shots: 10, debugLog: [] }] },
        };
        if (command === 'search_game_data') return [];
        return null;
      },
    };
  }, { modFixture: mod, galvanizedFixture: galvanizedChamber, sacrificialPressureFixture: sacrificialPressure, sacrificialSteelFixture: sacrificialSteel, conditionOverloadFixture: conditionOverload, meleeElementalistFixture: meleeElementalist, galvanizedReflexFixture: galvanizedReflex, lifeStrikeFixture: lifeStrike, umbralFixtures: [umbralIntensify, umbralVitality, umbralFiber] });
});

test('weapon loadout equips a mod and submits it through the simulation request', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Primary' }).click();
  const modCard = page.getByRole('button', { name: /Serration, uncommon/ });
  await expect(modCard).toBeVisible();
  await modCard.click();
  await expect(page.getByRole('group', { name: 'Mod slot 1; drop a mod here' })).toContainText('Serration');

  await page.getByRole('button', { name: 'Damage simulation' }).click();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();
  await expect(page.getByText(/123\s*damage/)).toBeVisible();

  const request = await page.evaluate(() => window.__polariaE2E.calls.find(call => call.command === 'build_result')?.args.request);
  expect(request.weapon).toBe('Braton');
  expect(request.mods).toContainEqual({ name: 'Serration', rank: 10 });
});

test('active Sacrificial set updates the installed mod preview to its in-game values', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Melee' }).click();
  await page.getByRole('button', { name: /Sacrificial Pressure, legendary/ }).click();
  await page.getByRole('button', { name: /Sacrificial Steel, legendary/ }).click();

  const pressureSlot = page.getByRole('group', { name: 'Mod slot 1; drop a mod here' });
  const steelSlot = page.getByRole('group', { name: 'Mod slot 2; drop a mod here' });
  const pressureCard = pressureSlot.getByRole('button', { name: /\+137\.5% Melee Damage, x1\.7 Damage to Sentients/ });
  const steelCard = steelSlot.getByRole('button', { name: /\+275% Critical Chance, x1\.7 Damage to Sentients/ });
  await expect(pressureCard).toBeVisible();
  await expect(steelCard).toBeVisible();
  await pressureCard.hover();
  const preview = page.locator('.expanded-mod-preview:popover-open .card-body-text');
  await expect(preview).toContainText('+137.5% Melee Damage');
  await expect(preview).toContainText('x1.7 Damage to Sentients');
});

test('active Umbral set updates equipped cards and the ability tooltip preview', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Warframe' }).click();
  for (const name of ['Umbral Intensify', 'Umbral Vitality']) {
    await page.getByRole('button', { name: new RegExp(name) }).click();
  }
  const projectedFiber = page.getByRole('button', { name: /Umbral Fiber, legendary/ });
  await expect(projectedFiber).toHaveAccessibleName(/\+180% Armor, \+19\.8% Tau Resistance/);
  await projectedFiber.click();

  const intensifySlot = page.getByRole('group', { name: 'Warframe mod slot 1; drop a mod here' });
  const intensifyCard = intensifySlot.getByRole('button', { name: /Umbral Intensify/ });
  await expect(intensifyCard).toHaveAccessibleName(/\+77% Ability Strength, \+19\.25% Tau Resistance/);
  await intensifyCard.hover();
  const preview = page.locator('.expanded-mod-preview:popover-open .card-body-text');
  await expect(preview).toContainText('+77% Ability Strength');
  await expect(preview).toContainText('+19.25% Tau Resistance');
});

test('Condition Overload reads selected unique target statuses as additive melee damage', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Melee' }).click();
  await page.getByRole('button', { name: /Condition Overload, rare/ }).click();
  await page.getByRole('button', { name: 'Damage simulation' }).click();

  await page.getByLabel('Target status type Viral').check();
  await page.getByLabel('Target status type Heat').check();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();

  const request = await page.evaluate(() => window.__polariaE2E.calls.find(call => call.command === 'build_result')?.args.request);
  expect(request.weapon).toBe('Arca Titron');
  expect(request.targetStatusTypes).toEqual(['Viral', 'Heat']);
  expect(request.loadoutBonuses).not.toContainEqual(expect.objectContaining({ source: expect.stringContaining('Condition Overload') }));
});

test('Melee Elementalist wind-up bonus updates the heavy attack readout without a preview error', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Melee' }).click();
  await page.getByRole('button', { name: /Melee Elementalist, uncommon/ }).click();
  await page.locator('label.melee-mode select').selectOption('heavy');

  await expect(page.locator('.attack-meta')).toContainText('WIND-UP 0.40 s');
  await expect(page.locator('.weapon-stats-error')).toHaveCount(0);
});

test('Galvanized Reflex heavy attack efficiency no longer blocks the weapon preview', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Melee' }).click();
  await page.getByRole('button', { name: /Galvanized Reflex, rare/ }).click();
  await page.locator('label.melee-mode select').selectOption('heavy');

  await expect(page.locator('.weapon-stats-error')).toHaveCount(0);
  await expect(page.locator('.mechanic-field')).toContainText('retains');
});

test('Life Strike life-steal stat no longer blocks a melee heavy-attack preview', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Melee' }).click();
  await page.getByRole('button', { name: /Life Strike, rare/ }).click();
  await page.locator('label.melee-mode select').selectOption('heavy');

  await expect(page.locator('.weapon-stats-error')).toHaveCount(0);
});

test('unmodded Braton reference setup reaches the calculation request unchanged', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Primary' }).click();
  await page.getByRole('button', { name: 'Damage simulation' }).click();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();

  const request = await page.evaluate(() => window.__polariaE2E.calls.find(call => call.command === 'build_result')?.args.request);
  expect(request).toMatchObject({
    weapon: 'Braton', enemy: 'Lancer', level: 50, steelPath: false,
    hitZone: 'body', critMode: 'normal', targetPrimed: false,
    attackMode: 'default', simulationSeconds: 10, targetCount: 1,
    samples: 30, enemyArmorReductionPct: 0,
  });
  expect(request.mods).toEqual([]);
  expect(request.loadoutBonuses).toEqual([]);
});

test('developer trace captures the exact damage request and selected engine run', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Primary' }).click();
  await page.getByRole('button', { name: 'Damage simulation' }).click();
  await page.getByLabel('Capture detailed developer trace').check();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();
  const trace = page.locator('details.developer-trace');
  await expect(trace).toBeVisible();
  await trace.locator('summary').click();
  const traceJson = page.getByLabel('Developer trace JSON');
  await expect(traceJson).toContainText('"weapon": "Braton"');
  await expect(traceJson).toContainText('"enemy": "Lancer"');
  await expect(traceJson).toContainText('"level": 50');
  await expect(traceJson).toContainText('"developerTrace": true');
  await expect(traceJson).toContainText('"engineCase"');
});

test('Styanax passive contributes crit chance and both-hit mode keeps natural crits for the simulation', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Warframe' }).click();
  await page.locator('select.warframe-select-control').selectOption('Styanax Prime');
  await page.getByRole('button', { name: 'Damage simulation' }).click();
  await page.getByRole('button', { name: 'CRITICAL HIT' }).click();
  await page.getByRole('option', { name: 'Show non-critical and critical' }).click();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();

  const calls = await page.evaluate(() => window.__polariaE2E.calls.filter(call => call.command === 'build_result'));
  expect(calls.map(call => call.args.request.critMode)).toEqual(['noncrit', 'crit', 'normal']);
  expect(calls[0].args.request.loadoutBonuses).toContainEqual({
    source: 'Styanax Passive · Hoplite (assuming full shields)', kind: 'critChanceFlat', value: 25.625,
  });
  await expect(page.locator('.stat').filter({ hasText: 'CRIT CHANCE' })).toContainText('37.6');
});

test('Galvanized Chamber exposes the repeated-target control in damage simulation', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Primary' }).click();
  await page.getByRole('button', { name: /Galvanized Chamber, rare/ }).click();
  await page.getByRole('button', { name: 'Damage simulation' }).click();
  const targetCount = page.getByLabel('CONSECUTIVE TARGETS');
  await expect(targetCount).toBeVisible();
  await targetCount.fill('6');
  await page.getByRole('button', { name: 'Calculate first hit' }).click();

  const request = await page.evaluate(() => window.__polariaE2E.calls.find(call => call.command === 'build_result')?.args.request);
  expect(request.mods).toContainEqual({ name: 'Galvanized Chamber', rank: 10 });
  expect(request.targetCount).toBe(6);
});

test('equipped mods can be moved and removed with right-click', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Primary' }).click();
  const modCard = page.getByRole('button', { name: /Serration, uncommon/ });
  const firstSlot = page.getByRole('group', { name: 'Mod slot 1; drop a mod here' });
  const secondSlot = page.getByRole('group', { name: 'Mod slot 2; drop a mod here' });

  await modCard.dragTo(firstSlot);
  await expect(firstSlot).toContainText('Serration');
  await firstSlot.getByRole('button', { name: /Serration, uncommon/ }).dragTo(secondSlot);
  await expect(secondSlot).toContainText('Serration');
  await secondSlot.click({ button: 'right' });
  await expect(secondSlot).toContainText('Empty mod slot');
});

test('Warframe navigation renders the selected frame and its stats', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Warframe' }).click();
  await expect(page.getByRole('heading', { name: 'Warframe configuration' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Health 270' })).toBeVisible();
});

test('Arcane Battery and Azure shards count toward Violet shard max Energy doubling', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Warframe' }).click();
  await page.locator('.frame-select-row .polaria-select-trigger').click();
  await page.getByRole('option', { name: 'Excalibur Umbra' }).click();

  await page.getByRole('button', { name: 'ARCHON SHARDS' }).click();
  for (let index = 1; index <= 3; index += 1) {
    const row = page.locator('.shard-row').nth(index - 1);
    await row.locator('.shard-color-control').selectOption('azure');
    await row.locator('.shard-upgrade-control').selectOption('azureEnergy');
    await row.locator('.shard-tau').click();
  }
  const violetRow = page.locator('.shard-row').nth(3);
  await violetRow.locator('.shard-color-control').selectOption('violet');
  await violetRow.locator('.shard-upgrade-control').selectOption('violetMeleeCrit');
  await violetRow.locator('.shard-tau').click();
  await expect(violetRow).toContainText('base bonus');
  await page.getByRole('button', { name: 'Done' }).click();

  await page.getByRole('button', { name: 'WARFRAME ARCANES' }).click();
  await page.locator('select[aria-label="Warframe arcane 1"]').selectOption('arcaneBattery');
  await expect(page.getByLabel('Arcane Battery rank 1')).toHaveValue('5');
  await expect(page.getByRole('button', { name: 'Energy 518' })).toBeVisible();
  await page.getByRole('button', { name: 'Done' }).click();

  await page.getByRole('button', { name: 'Melee', exact: true }).click();
  await page.getByRole('button', { name: 'Damage simulation' }).click();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();
  const request = await page.evaluate(() => window.__polariaE2E.calls.find(call => call.command === 'build_result')?.args.request);
  expect(request.loadoutBonuses).toContainEqual({ source: 'Archon Shard 4', kind: 'critDamagePct', value: 75 });
});

test('Excalibur Umbra Radial Howl shows its unique icon and Wiki scaling', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Warframe' }).click();
  await page.locator('.frame-select-row .polaria-select-trigger').click();
  await page.getByRole('option', { name: 'Excalibur Umbra' }).click();

  const howl = page.getByRole('button', { name: 'Configure Radial Howl' });
  await expect(howl.locator('.frame-ability-icon img')).toHaveAttribute(
    'src',
    '/ability-icons/RadialHowlIcon-xWhite-c1dcab1429.png',
  );
  await howl.hover();
  const tooltip = howl.locator('.ability-tooltip');
  await expect(tooltip).toContainText('Blind duration:');
  await expect(tooltip).toContainText('15.00s');
  await expect(tooltip).toContainText('Radius:');
  await expect(tooltip).toContainText('25.0m');
});

test('Excalibur Umbra can record Warcry subsumed in ability slot 3 with Naramon', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Warframe' }).click();
  await page.locator('.frame-select-row .polaria-select-trigger').click();
  await page.getByRole('option', { name: 'Excalibur Umbra' }).click();
  await page.getByRole('button', { name: 'Configure Radial Javelin' }).click();
  await page.getByRole('button', { name: 'Choose a Helminth ability' }).click();
  await page.getByRole('option', { name: 'Warcry · Valkyr' }).click();
  await expect(page.getByRole('button', { name: 'Configure Warcry' })).toBeVisible();
  await page.getByRole('button', { name: 'Close ability settings' }).click();

  await page.getByRole('button', { name: 'Focus' }).click();
  await page.locator('.focus-page .polaria-select-trigger').click();
  await page.getByRole('option', { name: 'Naramon' }).click();
  await page.getByRole('button', { name: 'Exalted weapon · Exalted Umbra Blade' }).click();
  await page.getByRole('button', { name: 'Damage simulation' }).click();
  await page.locator('.ability-buff-controls label').click();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();
  const request = await page.evaluate(() => window.__polariaE2E.calls.find(call => call.command === 'build_result')?.args.request);
  expect(request.weapon).toBe('Exalted Umbra Blade');
  expect(request.loadoutContext.warframe).toBe('Excalibur Umbra');
  expect(request.loadoutContext.focusSchool).toBe('Naramon');
  expect(request.loadoutContext.activeAbilities[2]).toMatchObject({ kind: 'warcry', active: true, subsumed: true });
  expect(request.loadoutBonuses).toContainEqual({ source: 'Warcry (Helminth active)', kind: 'fireRatePct', value: 30 });
});

test('damage simulation can select the current Warframe exalted weapon', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Warframe' }).click();
  await page.locator('.frame-select-row .polaria-select-trigger').click();
  await page.getByRole('option', { name: 'Excalibur Umbra' }).click();
  await page.getByRole('button', { name: 'Damage simulation' }).click();

  const weaponSlot = page.locator('label.field').filter({ hasText: 'WEAPON SLOT' });
  await weaponSlot.locator('.polaria-select-trigger').click();
  await page.getByRole('option', { name: 'Exalted · Exalted Umbra Blade' }).click();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();

  const request = await page.evaluate(() => window.__polariaE2E.calls.find(call => call.command === 'build_result')?.args.request);
  expect(request.weapon).toBe('Exalted Umbra Blade');
  expect(request.loadoutContext.selectedWeaponSlot).toBe('melee');
});

test('Madurai Phoenix Talons rank and unlock state reach the damage request', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Focus' }).click();
  await page.locator('.focus-page .polaria-select-trigger').first().click();
  await page.getByRole('option', { name: 'Madurai' }).click();

  const phoenixPanel = page.locator('.focus-node-panel').first();
  await phoenixPanel.getByText('Phoenix Talons unlocked').click();
  await phoenixPanel.locator('.polaria-select-trigger').click();
  await page.getByRole('option', { name: 'Rank 4 · +30% physical damage' }).click();

  await page.getByRole('button', { name: 'Damage simulation' }).click();
  await page.getByRole('button', { name: 'Calculate first hit' }).click();
  const request = await page.evaluate(() => window.__polariaE2E.calls.find(call => call.command === 'build_result')?.args.request);
  expect(request.loadoutContext.focusSchool).toBe('Madurai');
  expect(request.loadoutBonuses).toContainEqual({
    source: 'Madurai · Phoenix Talons Rank 4', kind: 'phoenixTalonsPct', value: 30,
  });
});

test('every top-level loadout and configuration screen opens', async ({ page }) => {
  await page.goto('/');
  const screens = [
    ['Secondary', 'Weapon & mods'],
    ['Melee', 'Weapon & mods'],
    ['Companion', 'Companion configuration'],
    ['Focus', 'Focus school'],
    ['Parazon', 'Parazon configuration'],
    ['Saved loadouts', 'Saved loadouts'],
    ['Damage simulation', 'Enemy setup'],
  ];
  for (const [label, heading] of screens) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(page.getByRole('heading', { name: heading })).toBeVisible();
  }
});

test('companion and claw builds use separate slots and compatible mod collections', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Companion' }).click();
  await page.getByRole('button', { name: 'Select companion' }).click();
  await page.getByRole('option', { name: 'Panzer Vulpaphyla' }).click();
  await expect(page.getByText('Health', { exact: true })).toBeVisible();
  await expect(page.getByRole('group', { name: 'Companion mod slot 10; drop a mod here' })).toBeVisible();
  await page.getByRole('button', { name: /Viral Quills/ }).click();
  await expect(page.getByRole('group', { name: 'Companion mod slot 1; drop a mod here' })).toContainText('Viral Quills');
  await expect(page.locator('.companion-stats')).toContainText('Recovery Time');
  await expect(page.locator('.companion-stats')).toContainText('60s');
  await expect(page.locator('.companion-stats')).not.toContainText('Energy');
  await page.getByRole('button', { name: /Enhanced Vitality/ }).click();
  await expect(page.locator('.companion-stats')).toContainText('2,380');
  await page.getByRole('button', { name: /Link Redirection/ }).click();
  await expect(page.locator('.companion-stats')).toContainText('708');
  await page.getByRole('button', { name: /Medi-Pet Kit/ }).click();
  await expect(page.locator('.companion-stats')).toContainText('45s');

  await expect(page.getByRole('button', { name: 'Companion weapon' })).toBeVisible();
  await page.getByRole('button', { name: 'Companion weapon' }).click();
  await expect(page.getByRole('heading', { name: 'Panzer Vulpaphyla Claws' })).toBeVisible();
  await expect(page.getByRole('group', { name: 'Claw mod slot 8; drop a mod here' })).toBeVisible();
  await page.getByRole('button', { name: /Bite/ }).click();
  await expect(page.getByRole('group', { name: 'Claw mod slot 1; drop a mod here' })).toContainText('Bite');
  await expect(page.getByRole('group', { name: 'Companion mod slot 1; drop a mod here' })).toHaveCount(0);
});

test('robotic companions expose a weapon picker and load the selected weapon build', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Companion' }).click();
  await page.getByRole('button', { name: 'Select companion' }).click();
  await page.getByRole('option', { name: 'Wyrm' }).click();
  await page.getByRole('button', { name: 'Companion weapon' }).click();
  await page.getByRole('button', { name: 'Select companion weapon' }).click();
  await page.getByRole('option', { name: 'Vulklok' }).click();
  await expect(page.getByRole('heading', { name: 'Vulklok' })).toBeVisible();
  const firstSlot = page.getByRole('group', { name: 'Companion weapon mod slot 1; drop a mod here' });
  await expect(page.getByRole('group', { name: 'Companion weapon mod slot 8; drop a mod here' })).toBeVisible();
  await page.getByRole('button', { name: /Serration/ }).click();
  await expect(firstSlot).toContainText('Serration');
  await page.getByRole('button', { name: 'Select companion weapon' }).click();
  await page.getByRole('option', { name: 'Artax' }).click();
  await expect(firstSlot).toContainText('Empty weapon slot');
  await page.getByRole('button', { name: 'Select companion weapon' }).click();
  await page.getByRole('option', { name: 'Vulklok' }).click();
  await expect(firstSlot).toContainText('Serration');
  const calls = await page.evaluate(() => window.__polariaE2E.calls);
  expect(calls.some(call => call.command === 'mods_for_weapon' && call.args.weapon === 'Vulklok')).toBeTruthy();
  expect(calls.some(call => call.command === 'weapon_profile' && call.args.weapon === 'Vulklok')).toBeTruthy();
});
