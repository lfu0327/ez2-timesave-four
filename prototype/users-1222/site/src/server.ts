import { createServer, type Server } from 'node:http';
import { home } from './pages/home.ts';
import { product } from './pages/product.ts';
import { cartPage } from './pages/cartpage.ts';
import { languages } from './i18n.ts';
import { search } from './search.ts';
export function route(url: string): { status: number; type: string; body: string } {
  const u = new URL(url, 'http://x');
  const asked = u.searchParams.get('lang') ?? 'zh-Hant';
  const lang = languages().includes(asked) ? asked : 'zh-Hant';
  const html = (body: string, status = 200) => ({ status, type: 'text/html; charset=utf-8', body });
  if (u.pathname === '/') return html(home(lang));
  if (u.pathname === '/cart') { const c = (u.searchParams.get('c') ?? '').split(',').filter(Boolean).map((x) => { const [id, q] = x.split(':'); return { id: id!, qty: Number(q) }; }); return html(cartPage(lang, c, '2026-01-01')); }
  if (u.pathname === '/api/search') return { status: 200, type: 'application/json', body: JSON.stringify(search(u.searchParams.get('q') ?? '')) };
  const m = /^\/p\/(\w+)/.exec(u.pathname);
  const page = m ? product(lang, m[1]!) : undefined;
  return page ? html(page) : html('not found', 404);
}
export function start(): Server {
  return createServer((q, r) => { const a = route(q.url ?? '/'); r.writeHead(a.status, { 'content-type': a.type, 'x-content-type-options': 'nosniff' }); r.end(a.body); });
}
