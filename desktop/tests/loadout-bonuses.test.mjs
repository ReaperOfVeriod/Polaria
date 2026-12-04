import test from 'node:test';
import assert from 'node:assert/strict';
import { emeraldCorrosiveBonuses, styanaxPassiveBonuses } from '../src/lib/loadout-bonuses.ts';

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
