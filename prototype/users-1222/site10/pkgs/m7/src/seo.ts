import type { Item } from './stock.ts';
import { slug } from './slug.ts';
export function seo(i: Item): string {
  const data = { '@type': 'Product', name: i.name, sku: i.id, url: `/p/${i.id}/${slug(i.name)}`, offers: { price: (i.cents / 100).toFixed(2), availability: i.stock > 0 ? 'InStock' : 'OutOfStock' } };
  return `<script type="application/ld+json">${JSON.stringify(data).replaceAll('<', '\\u003c')}</script>`;
}
