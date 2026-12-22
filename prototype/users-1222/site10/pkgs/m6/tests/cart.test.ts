import { test } from 'node:test';
import assert from 'node:assert/strict';
import { add, shipping, subtotal, total, FREE_SHIPPING } from '../src/cart.ts';
test('add joins the same item', () => { assert.deepEqual(add(add([], 'p001', 1), 'p001', 2), [{ id: 'p001', qty: 3 }]); assert.throws(() => add([], 'p001', 99), /out of stock/); });
test('free shipping starts at the limit', () => { assert.equal(shipping(FREE_SHIPPING), 0); assert.equal(shipping(FREE_SHIPPING - 1), 8000); assert.equal(shipping(0), 0); });
test('total = goods - coupon + tax + shipping', () => { const c = add([], 'p001', 2); assert.equal(subtotal(c), 35838); assert.equal(total(c, 'TW', '2026-01-01'), 35838 + 1792 + 8000); assert.equal(total(c, 'HK', '2026-01-01', { code: 'x', kind: 'fixed', value: 5838 }), 38000); });
