import { test } from 'node:test';
import assert from 'node:assert/strict';
import { apply, normalize } from '../src/coupon.ts';
test('percent and fixed', () => { assert.equal(apply(999, { code: 'a', kind: 'percent', value: 10 }, '2026-01-01'), 900); assert.equal(apply(500, { code: 'a', kind: 'fixed', value: 800 }, '2026-01-01'), 0); });
test('minimum counts the exact amount', () => { const c = { code: 'a', kind: 'fixed', value: 100, min: 1000 } as const; assert.equal(apply(999, c, '2026-01-01'), 999); assert.equal(apply(1000, c, '2026-01-01'), 900); });
test('last day still works', () => { const c = { code: 'a', kind: 'fixed', value: 100, until: '2026-01-31' } as const; assert.equal(apply(1000, c, '2026-01-31'), 900); assert.equal(apply(1000, c, '2026-02-01'), 1000); });
test('normalize', () => { assert.equal(normalize(' new year '), 'NEWYEAR'); });
