import { items, type Item } from './stock.ts';
export function score(i: Item, q: string): number {
  let s = 0;
  if (i.name.includes(q)) s += 10;
  if (i.tags.includes(q)) s += 5;
  if (i.stock === 0) s -= 3;
  return s;
}
export function search(q: string, limit = 10): Item[] {
  return items().map((i) => ({ i, s: score(i, q) })).filter((x) => x.s > 0).sort((a, b) => b.s - a.s || a.i.id.localeCompare(b.i.id)).slice(0, limit).map((x) => x.i);
}
