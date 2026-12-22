import { test } from 'node:test';
import assert from 'node:assert/strict';
import { format, split, toCents } from '../src/money.ts';
test('format puts commas and cents', () => { assert.equal(format(123456700), 'NT$1,234,567'); assert.equal(format(1005), 'NT$10.05'); assert.equal(format(-500), '-NT$5'); });
test('split loses nothing', () => { assert.deepEqual(split(100, 3), [34, 33, 33]); assert.throws(() => split(1, 0)); });
test('toCents rounds', () => { assert.equal(toCents(1.1), 110); });
