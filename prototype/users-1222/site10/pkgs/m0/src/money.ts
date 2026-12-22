export function toCents(yuan: number): number { return Math.round(yuan * 100); }
export function format(cents: number, symbol = 'NT$'): string {
  const sign = cents < 0 ? '-' : '';
  const whole = Math.floor(Math.abs(cents) / 100);
  const rest = Math.abs(cents) % 100;
  const body = whole.toString().replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  return rest === 0 ? `${sign}${symbol}${body}` : `${sign}${symbol}${body}.${rest.toString().padStart(2, '0')}`;
}
export function split(cents: number, parts: number): number[] {
  if (parts <= 0) throw new Error('parts');
  const base = Math.floor(cents / parts);
  const extra = cents - base * parts;
  return Array.from({ length: parts }, (_, i) => base + (i < extra ? 1 : 0));
}
