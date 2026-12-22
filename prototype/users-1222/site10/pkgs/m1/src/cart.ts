import { find, canSell } from './stock.ts';
import { apply, type Coupon } from './coupon.ts';
import { taxOf } from './tax.ts';
export type Line = { id: string; qty: number };
export function add(cart: Line[], id: string, qty: number): Line[] {
  const had = cart.find((l) => l.id === id);
  const want = (had?.qty ?? 0) + qty;
  if (!canSell(id, want)) throw new Error('out of stock');
  return had ? cart.map((l) => (l.id === id ? { ...l, qty: want } : l)) : [...cart, { id, qty }];
}
export function subtotal(cart: Line[]): number { return cart.reduce((s, l) => s + (find(l.id)?.cents ?? 0) * l.qty, 0); }
export const FREE_SHIPPING = 150000;
export function shipping(cents: number): number { return cents === 0 || cents >= FREE_SHIPPING ? 0 : 8000; }
export function total(cart: Line[], region: string, today: string, coupon?: Coupon): number {
  const s = subtotal(cart);
  const after = coupon ? apply(s, coupon, today) : s;
  return after + taxOf(after, region) + shipping(after);
}
