import { test } from 'node:test';
import assert from 'node:assert/strict';
import { slug } from '../src/slug.ts';
test('slug', () => { assert.equal(slug('  Tea Cup! 12 '), 'tea-cup-12'); assert.equal(slug('茶杯 1'), '茶杯-1'); });
