import { test } from 'node:test';
import assert from 'node:assert/strict';
import { arrival, isToday, orderId } from '../src/order.ts';
test('arrival skips the weekend', () => { assert.equal(arrival(new Date('2026-01-02T00:00:00Z'), 1), '2026-01-05'); });
test('order id carries the day', () => { assert.match(orderId(new Date('2026-01-02T00:00:00Z')), /^20260102-[0-9a-f]{6}$/); });
test('isToday', () => { assert.equal(isToday(new Date().toISOString().slice(0, 10)), true); });
