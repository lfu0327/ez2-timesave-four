import { test } from 'node:test';
import assert from 'node:assert/strict';
import { home } from '../src/pages/home.ts';
import { product } from '../src/pages/product.ts';
import { cartPage } from '../src/pages/cartpage.ts';
test('home lists forty and greys the sold out', () => { const h = home('en'); assert.equal(h.match(/<li /g)?.length, 40); assert.match(h, /class="off".*?Sold out/); });
test('product', () => { assert.match(product('en', 'p001')!, /<p class="price">NT\$179\.19<\/p>/); assert.equal(product('en', 'nope'), undefined); });
test('cart page', () => { assert.match(cartPage('en', [], 'x'), /Your cart is empty/); assert.match(cartPage('en', [{ id: 'p001', qty: 2 }], '2026-01-01'), /NT\$456\.30/); });
