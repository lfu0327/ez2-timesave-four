import { test } from 'node:test';
import assert from 'node:assert/strict';
import { taxOf } from '../src/tax.ts';
test('tax by region', () => { assert.equal(taxOf(10000, 'TW'), 500); assert.equal(taxOf(10000, 'JP'), 1000); assert.equal(taxOf(10000, 'HK'), 0); });
test('unknown region is refused', () => { assert.throws(() => taxOf(1, 'XX'), /no rate/); });
