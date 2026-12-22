import { tag, esc } from '../html.ts';
import { t } from '../i18n.ts';
export function layout(lang: string, title: string, body: string): string {
  const nav = tag('nav', {}, tag('a', { href: `/?lang=${lang}` }, esc(t(lang, 'home'))) + tag('a', { href: `/cart?lang=${lang}` }, esc(t(lang, 'cart'))));
  return `<!doctype html><html lang="${lang}"><head><meta charset="utf-8"><title>${esc(title)}</title><link rel="stylesheet" href="/site.css"></head><body>${nav}${body}<script type="module" src="/main.js"></script></body></html>`;
}
