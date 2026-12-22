import { test } from 'node:test';
import assert from 'node:assert/strict';
import { esc, tag } from '../src/html.ts';
test('escapes', () => { assert.equal(esc(`<a b="c">'&`), '&lt;a b=&quot;c&quot;&gt;&#39;&amp;'); assert.equal(tag('i', { t: '"' }, 'x'), '<i t="&quot;">x</i>'); });
