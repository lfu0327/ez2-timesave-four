import { layout } from './layout.ts';
import { tag, esc } from '../html.ts';
import { subtotal, total, type Line } from '../cart.ts';
import { find } from '../stock.ts';
import { format } from '../money.ts';
import { t } from '../i18n.ts';
export function cartPage(lang: string, cart: Line[], today: string): string {
  if (cart.length === 0) return layout(lang, t(lang, 'cart'), tag('p', { class: 'empty' }, esc(t(lang, 'empty'))));
  const rows = cart.map((l) => tag('tr', {}, tag('td', {}, esc(find(l.id)?.name ?? '?')) + tag('td', {}, String(l.qty))));
  return layout(lang, t(lang, 'cart'), tag('table', {}, rows.join('')) + tag('p', { class: 'sum' }, format(subtotal(cart))) + tag('p', { class: 'total' }, format(total(cart, 'TW', today))));
}
