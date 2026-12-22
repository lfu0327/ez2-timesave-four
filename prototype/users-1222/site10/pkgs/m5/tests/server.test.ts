import { test } from 'node:test';
import assert from 'node:assert/strict';
import type { AddressInfo } from 'node:net';
import { start } from '../src/server.ts';
test('every page answers', async () => {
  const s = start(); await new Promise<void>((r) => { s.listen(0, '127.0.0.1', () => r()); });
  const b = `http://127.0.0.1:${(s.address() as AddressInfo).port}`;
  try {
    for (const [p, want] of [['/', 200], ['/?lang=en', 200], ['/cart?c=p001:2', 200], ['/p/p001', 200], ['/p/none', 404], ['/x', 404]] as const) { const r = await fetch(b + p); assert.equal(r.status, want, p); assert.equal(r.headers.get('x-content-type-options'), 'nosniff'); await r.text(); }
    const j = (await (await fetch(b + '/api/search?q=' + encodeURIComponent('鋼筆'))).json()) as unknown[]; assert.equal(j.length, 10);
  } finally { s.close(); s.closeAllConnections(); }
});
