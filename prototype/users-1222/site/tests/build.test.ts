import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, rmSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
test('the bundle is small and has no node code', () => {
  const d = mkdtempSync(join(tmpdir(), 'shop-'));
  try { for (const f of ['src', 'public', 'package.json', 'build.mjs']) cpSync(f, join(d, f), { recursive: true }); symlinkSync(join(process.cwd(), 'node_modules'), join(d, 'node_modules')); execFileSync(process.execPath, ['build.mjs'], { cwd: d }); const js = readFileSync(join(d, 'dist/main.js'), 'utf8'); assert.ok(js.length < 2000, String(js.length)); assert.ok(!js.includes('node:')); }
  finally { rmSync(d, { recursive: true, force: true }); }
});
