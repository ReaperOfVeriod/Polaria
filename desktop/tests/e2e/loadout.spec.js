// @ts-nocheck
import { expect, test } from '@playwright/test';

const mod = {
  name: 'Serration', imageUrl: '', rarity: 'UNCOMMON', polarity: 'AP_ATTACK',
  baseDrain: 4, maxRank: 10, kind: 'RIFLE', isUtility: false,
  rankStats: Array.from({ length: 11 }, (_, rank) => [`+${rank * 16.5}% Damage`]),
  compatibility: 'RIFLE',
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((modFixture) => {
    window.__polariaE2E = { calls: [] };
    window.__TAURI_INTERNALS__ = {
      invoke: async (command, args = {}) => {
        window.__polariaE2E.calls.push({ command, args });
        if (command === 'initial_data') return {
          weapons: ['Braton'], primaryWeapons: ['Braton'], secondaryWeapons: ['Pyrana'],
          meleeWeapons: ['Arca Titron'], enemies: ['Lancer'], warframes: ['Nova Prime'],
          warframeAbilities: {}, warframeStats: { 'Nova Prime': { health: 270, shield: 270, armor: 135, energy: 215, sprintSpeed: 1.2 } },
          companions: [], indexedRecords: 1,
        };
        if (command === 'riven_stat_options' || command === 'saved_loadouts' || command === 'mods_for_warframe') return [];
        if (command === 'weapon_arcane_options') return [];
        if (command === 'mods_for_weapon') return [modFixture];
        if (command === 'weapon_profile') return {
          name: 'Braton', isMelee: false, weaponClass: 'Rifle', attackModes: [{ id: 'default', label: 'Default', baseDamage: 24, isSlam: false, isHeavyAttack: false }],
          baseDamageTotal: 24, baseDamageByType: { Impact: 7.9, Puncture: 7.9, Slash: 8.2 },
          criticalChance: 0.12, criticalMultiplier: 1.6, statusChance: 0.06, fireRate: 8.75, magazineSize: 45, reloadTime: 2, multishot: 1,
        };
        if (command === 'preview_weapon_stats') return {};
        if (command === 'build_result') return {
          case: { simulationParams: { maxTime: 5 } },
          simulation: { meanDps: 100, runs: [{ avgDps: 100, firstHitDamage: 123, ttk: '> 5.000s', shots: 10, debugLog: [] }] },
        };
        if (command === 'search_game_data') return [];
        return null;
      },
    };
  }, mod);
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
    await page.getByRole('button', { name: label }).click();
    await expect(page.getByRole('heading', { name: heading })).toBeVisible();
  }
});
