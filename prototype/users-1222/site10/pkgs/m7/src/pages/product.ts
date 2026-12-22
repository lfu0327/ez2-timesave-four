import { layout } from './layout.ts';
import { tag, esc } from '../html.ts';
import { find } from '../stock.ts';
import { format } from '../money.ts';
import { seo } from '../seo.ts';
export function product(lang: string, id: string): string | undefined {
  const i = find(id);
  if (!i) return undefined;
  return layout(lang, i.name, tag('h1', {}, esc(i.name)) + tag('p', { class: 'price' }, format(i.cents)) + seo(i));
}
