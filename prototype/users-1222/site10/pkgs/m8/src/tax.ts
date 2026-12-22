import { readFileSync } from 'node:fs';
type Rates = Record<string, number>;
export function rates(): Rates { return JSON.parse(readFileSync(new URL('../data/tax.json', import.meta.url), 'utf8')) as Rates; }
export function taxOf(cents: number, region: string): number {
  const r = rates()[region];
  if (r === undefined) throw new Error(`no rate for ${region}`);
  return Math.round((cents * r) / 100);
}
