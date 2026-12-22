import { readFileSync } from 'node:fs';
export type Item = { id: string; name: string; cents: number; stock: number; tags: string[] };
let cache: Item[] | undefined;
export function items(): Item[] { cache ??= JSON.parse(readFileSync(new URL('../data/items.json', import.meta.url), 'utf8')) as Item[]; return cache; }
export function find(id: string): Item | undefined { return items().find((i) => i.id === id); }
export function canSell(id: string, qty: number): boolean { const i = find(id); return i !== undefined && qty > 0 && i.stock >= qty; }
