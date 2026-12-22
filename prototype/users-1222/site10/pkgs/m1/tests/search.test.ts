import { test } from 'node:test';
import assert from 'node:assert/strict';
import { search } from '../src/search.ts';
test('name before tag, sold out last', () => { const r = search('茶杯'); assert.equal(r.length, 10); assert.ok(r.every((i) => i.name.includes('茶杯'))); assert.ok(r[0]!.stock > 0); assert.equal(search('zzz').length, 0); });
