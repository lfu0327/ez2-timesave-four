import { layout } from './layout.ts';
import { tag, esc } from '../html.ts';
import { items } from '../stock.ts';
import { format } from '../money.ts';
import { t } from '../i18n.ts';
export function home(lang: string): string {
  const cards = items().slice(0, 40).map((i) => tag('li', { class: i.stock > 0 ? 'on' : 'off' }, tag('a', { href: `/p/${i.id}` }, esc(i.name)) + tag('b', {}, format(i.cents)) + tag('span', {}, esc(t(lang, i.stock > 0 ? 'buy' : 'sold')))));
  return layout(lang, t(lang, 'home'), tag('ul', {}, cards.join('')));
}
