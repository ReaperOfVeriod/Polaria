import test from 'node:test';
import assert from 'node:assert/strict';
import { arcaneBatteryBonus, calculateMaxEnergy, violetMeleeCritBonus } from '../src/lib/warframe-energy.ts';

test('Arcane Battery scales with Armor by rank and caps its bonus at 1000 Energy', () => {
  assert.equal(arcaneBatteryBonus(225, 5), 67.5);
  assert.equal(arcaneBatteryBonus(225, 0), 11.25);
  assert.equal(arcaneBatteryBonus(5000, 5), 1000);
});

test('max Energy applies percentage mods to ranked Energy before flat shard and Arcane bonuses', () => {
  assert.ok(Math.abs(calculateMaxEnergy({
    baseEnergy: 225,
    energyModPct: 185,
    flatEnergy: 75,
    armor: 882,
    arcaneBatteryRank: 5,
  }) - 980.85) < 1e-9);
  assert.equal(calculateMaxEnergy({ baseEnergy: 225, armor: 225, arcaneBatteryRank: 5 }), 292.5);
});

test('Violet melee critical damage doubles only above 500 total max Energy', () => {
  assert.equal(violetMeleeCritBonus(true, 500), 37.5);
  assert.equal(violetMeleeCritBonus(true, 500.01), 75);
  assert.equal(violetMeleeCritBonus(false, 600), 50);
});
