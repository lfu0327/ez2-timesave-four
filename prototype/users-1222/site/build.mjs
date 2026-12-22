import { build } from 'esbuild'; import { mkdirSync, copyFileSync, rmSync } from 'node:fs';
rmSync('dist', { recursive: true, force: true }); mkdirSync('dist'); copyFileSync('public/site.css', 'dist/site.css');
await build({ entryPoints: ['src/client/main.ts'], bundle: true, minify: true, format: 'esm', outfile: 'dist/main.js', logLevel: 'error' });
await build({ entryPoints: ['src/server.ts'], bundle: true, platform: 'node', format: 'esm', outfile: 'dist/server.js', logLevel: 'error' });
