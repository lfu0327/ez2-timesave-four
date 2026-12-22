import { test } from 'node:test';
import assert from 'node:assert/strict';
import { route } from '../src/server.ts';
test('no broken links from home', () => { const seen = [...route('/').body.matchAll(/href="(\/p\/[^"]+)"/g)].map((m) => m[1]!); assert.equal(seen.length, 40); for (const l of seen) assert.equal(route(l).status, 200, l); });
