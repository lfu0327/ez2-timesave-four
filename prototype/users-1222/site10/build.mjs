import { build } from 'esbuild'; import { mkdirSync, readdirSync, rmSync } from 'node:fs';
rmSync('dist', { recursive: true, force: true }); mkdirSync('dist');
for (const m of readdirSync('pkgs')) for (const [a, b] of [['src/client/main.ts', 'main.js'], ['src/server.ts', 'server.js']]) await build({ entryPoints: [`pkgs/${m}/${a}`], bundle: true, platform: b === 'server.js' ? 'node' : 'browser', format: 'esm', outfile: `dist/${m}/${b}`, logLevel: 'error' });
