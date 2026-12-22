import { test } from 'node:test';
import assert from 'node:assert/strict';
import { seo } from '../src/seo.ts';
test('structured data cannot close the script', () => { const s = seo({ id: 'a', name: '</script>', cents: 1000, stock: 0, tags: [] }); assert.equal(s.match(/<\/script>/g)?.length, 1); assert.match(s, /OutOfStock/); assert.match(s, /"price":"10\.00"/); });
