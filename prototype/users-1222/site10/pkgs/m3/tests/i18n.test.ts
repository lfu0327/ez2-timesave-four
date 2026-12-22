import { test } from 'node:test';
import assert from 'node:assert/strict';
import { languages, load, t } from '../src/i18n.ts';
test('every language has the same keys', () => { const want = Object.keys(load('zh-Hant')).sort(); for (const l of languages()) assert.deepEqual(Object.keys(load(l)).sort(), want, l); });
test('falls back and fills in', () => { assert.equal(t('en', 'hello', { name: 'A' }), 'Hi A'); assert.equal(t('en', 'nokey'), 'nokey'); });
