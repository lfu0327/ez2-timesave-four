import { readdirSync, readFileSync } from 'node:fs';
const DIR = new URL('../locales/', import.meta.url);
export function languages(): string[] { return readdirSync(DIR).filter((f) => f.endsWith('.json')).map((f) => f.slice(0, -5)).sort(); }
export function load(lang: string): Record<string, string> { return JSON.parse(readFileSync(new URL(`${lang}.json`, DIR), 'utf8')) as Record<string, string>; }
export function t(lang: string, key: string, vars: Record<string, string> = {}): string {
  const s = load(lang)[key] ?? load('zh-Hant')[key] ?? key;
  return s.replace(/\{(\w+)\}/g, (_, k: string) => vars[k] ?? '');
}
