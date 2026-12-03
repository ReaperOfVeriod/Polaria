import test from 'node:test';
import assert from 'node:assert/strict';
import { emeraldCorrosiveBonuses } from '../src/lib/loadout-bonuses.ts';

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
