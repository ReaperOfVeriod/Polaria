import test from 'node:test';
import assert from 'node:assert/strict';
import { weaponArcaneEffects, weaponArcaneFitsWeapon } from '../src/lib/weapon-arcanes.ts';

const arcane = (name, stat) => ({
  name,
  weaponSlot: name.startsWith('Melee ') ? 'melee' : name.startsWith('Secondary ') || name.startsWith('Cascadia ') ? 'secondary' : 'primary',
  weaponCompatibility: 'all',
  rankStats: Array.from({ length: 6 }, () => [stat]),
});

test('Frostbite and Blight expose both rank-scaled direct damage effects', () => {
  const frostbite = weaponArcaneEffects(arcane('Primary Frostbite', 'On Cold Status: +3% Critical Damage and +2.25% Multishot. Stacks up to 40x.'), 5);
  assert.deepEqual(frostbite.map(({ kind, perStack, maxStacks }) => ({ kind, perStack, maxStacks })), [
    { kind: 'critDamagePct', perStack: 3, maxStacks: 40 },
    { kind: 'multishotPct', perStack: 2.25, maxStacks: 40 },
  ]);
  const blight = weaponArcaneEffects(arcane('Primary Blight', 'On Toxin Status: +3.6% Critical Damage and +1.8% Multishot. Stacks up to 40x.'), 5);
  assert.deepEqual(blight.map(effect => effect.perStack), [3.6, 1.8]);
});

test('stack caps are read from the indexed rank description', () => {
  assert.deepEqual(weaponArcaneEffects(arcane('Primary Crux', '+30% Status Chance. Stacks up to 10x.'), 5)[0], {
    kind: 'statusChancePct', perStack: 30, maxStacks: 10,
  });
  assert.deepEqual(weaponArcaneEffects(arcane('Cascadia Flare', '+12% Damage. Stacks up to 480%.'), 5)[0], {
    kind: 'damagePct', perStack: 12, maxStacks: 40,
  });
  assert.equal(weaponArcaneEffects(arcane('Melee Retaliation', 'Gain 30% Melee Damage for every 200 current Shields, up to 420%.'), 5)[0].maxStacks, 14);
});

test('target and player conditions are explicit and use the correct effect category', () => {
  const shiver = weaponArcaneEffects(arcane('Secondary Shiver', 'Enemies take +45% damage per Cold Status.'), 5)[0];
  assert.deepEqual({ kind: shiver.kind, perStack: shiver.perStack, maxStacks: shiver.maxStacks }, {
    kind: 'targetDamageVulnerabilityPct', perStack: 45, maxStacks: 10,
  });
  const overcharge = weaponArcaneEffects(arcane('Cascadia Overcharge', 'While Overshields Active: +300% Critical Chance.'), 5)[0];
  assert.equal(overcharge.kind, 'critChanceFlat');
  assert.equal(overcharge.requiresActive, true);
  const accuracy = weaponArcaneEffects(arcane('Cascadia Accuracy', '+300% Critical Chance on Weak Point Hits for 4s.'), 5)[0];
  assert.equal(accuracy.perStack, 300);
  assert.equal(accuracy.headshotOnly, true);
});

test('melee conditional effects retain their hit restrictions', () => {
  const careen = weaponArcaneEffects(arcane('Melee Careen', 'x2.50 Melee Damage against Frozen enemies.'), 5)[0];
  assert.equal(careen.kind, 'multiplicativeDamagePct');
  assert.equal(careen.perStack, 150);
  assert.equal(careen.requiresActive, true);
  const assimilation = weaponArcaneEffects(arcane('Melee Assimilation', '+150% Melee Damage on Heavy Attack.'), 5)[0];
  assert.equal(assimilation.heavyAttackOnly, true);
});

test('unknown damage descriptions are not guessed as generic weapon damage', () => {
  assert.deepEqual(weaponArcaneEffects(arcane('Primary Bulwark', '+500% damage for armor above 1,000.'), 5), []);
});

test('subtype Arcanes fit only bows and shotguns', () => {
  const longbow = arcane('Longbow Sharpshot', 'On weak point hit: +300% Damage next shot.');
  longbow.weaponCompatibility = 'bow';
  assert.equal(weaponArcaneFitsWeapon(longbow, 'Bow', '/Lotus/Weapons/Tenno/Bows/Paris'), true);
  assert.equal(weaponArcaneFitsWeapon(longbow, 'Rifle', '/Lotus/Weapons/Tenno/Rifle/Rifle'), false);

  const vendetta = arcane('Shotgun Vendetta', '+180% Multishot.');
  vendetta.weaponCompatibility = 'shotgun';
  assert.equal(weaponArcaneFitsWeapon(vendetta, 'Shotgun', '/Lotus/Weapons/Corpus/BoardExec/Primary/CrpBEArcaPlasmor'), true);
  assert.equal(weaponArcaneFitsWeapon(vendetta, 'Shotgun Sidearm', '/Lotus/Weapons/Tenno/Pistols/SawnOffShotgun'), true);
  assert.equal(weaponArcaneFitsWeapon(vendetta, 'Rifle', '/Lotus/Weapons/Tenno/Rifle/Rifle'), false);
});
