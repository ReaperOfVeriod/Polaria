import test from 'node:test';
import assert from 'node:assert/strict';
import { emeraldCorrosiveBonuses, styanaxPassiveBonuses } from '../src/lib/loadout-bonuses.ts';
import { sacrificialSetDisplayStats, sacrificialSetMultiplier } from '../src/lib/sacrificial-set.ts';

test('Emerald shard options map to stack-cap bonuses understood by the calculator', () => {
  const bonuses = emeraldCorrosiveBonuses([
    { effect: 'emeraldCorrosiveStacks', tauforged: false },
    { effect: 'emeraldCorrosiveStacks', tauforged: true },
    { effect: 'crimsonStrength', tauforged: true },
  ], true);

  assert.deepEqual(bonuses.map(({ kind, value }) => ({ kind, value })), [
    { kind: 'corrosiveStatusStackBonus', value: 2 },
    { kind: 'corrosiveStatusStackBonus', value: 3 },
  ]);
  assert.match(bonuses[1].source, /Tauforged Emerald/);
});

test('disabling Archon Shards removes their effects from the simulation request', () => {
  assert.deepEqual(emeraldCorrosiveBonuses([
    { effect: 'emeraldCorrosiveStacks', tauforged: true },
  ], false), []);
});

test('Styanax Hoplite adds 1 percentage point of crit chance per 40 shields', () => {
  assert.deepEqual(styanaxPassiveBonuses('Styanax Prime', 1025), [{
    source: 'Styanax Passive · Hoplite (assuming full shields)',
    kind: 'critChanceFlat',
    value: 25.625,
  }]);
  assert.deepEqual(styanaxPassiveBonuses('Nova Prime', 1025), []);
  assert.deepEqual(styanaxPassiveBonuses('Styanax', 0), []);
});

test('Sacrificial set previews use the active two-piece values shown in game', () => {
  assert.equal(sacrificialSetMultiplier(['Sacrificial Pressure']), 1);
  const multiplier = sacrificialSetMultiplier(['Sacrificial Pressure', 'Sacrificial Steel']);
  assert.equal(multiplier, 1.25);
  assert.deepEqual(sacrificialSetDisplayStats('Sacrificial Pressure', [
    '+110% Melee Damage',
    'x1.33 Damage to Sentients',
  ], multiplier), [
    '+137.5% Melee Damage',
    'x1.7 Damage to Sentients',
  ]);
  assert.deepEqual(sacrificialSetDisplayStats('Sacrificial Steel', [
    '+220% Critical Chance',
    'x1.33 Damage to Sentients',
  ], multiplier), [
    '+275% Critical Chance',
    'x1.7 Damage to Sentients',
  ]);
});
