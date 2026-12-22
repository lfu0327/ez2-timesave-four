import { test } from 'node:test';
import assert from 'node:assert/strict';
import { canSell, find, items } from '../src/stock.ts';
test('stock', () => { assert.equal(items().length, 200); assert.equal(find('nope'), undefined); assert.equal(canSell('p001', 6), true); assert.equal(canSell('p001', 7), false); assert.equal(canSell('p001', 0), false); });
