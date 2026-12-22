const MAP: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
export function esc(s: string): string { return s.replace(/[&<>"']/g, (c) => MAP[c]!); }
export function tag(name: string, attrs: Record<string, string>, inner: string): string {
  const a = Object.entries(attrs).map(([k, v]) => ` ${k}="${esc(v)}"`).join('');
  return `<${name}${a}>${inner}</${name}>`;
}
