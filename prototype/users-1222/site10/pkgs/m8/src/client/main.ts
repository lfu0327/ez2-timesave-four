import { format } from '../money.ts';
export function wire(doc: Document): void { for (const b of doc.querySelectorAll('b[data-cents]')) b.textContent = format(Number((b as HTMLElement).dataset['cents'])); }
if (typeof document !== 'undefined') wire(document);
