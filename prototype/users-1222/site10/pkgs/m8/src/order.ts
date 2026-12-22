import { randomBytes } from 'node:crypto';
export function orderId(now = new Date()): string { return `${now.toISOString().slice(0, 10).replaceAll('-', '')}-${randomBytes(3).toString('hex')}`; }
export function arrival(now = new Date(), days = 3): string {
  const d = new Date(now.getTime());
  let left = days;
  while (left > 0) { d.setUTCDate(d.getUTCDate() + 1); if (d.getUTCDay() !== 0 && d.getUTCDay() !== 6) left--; }
  return d.toISOString().slice(0, 10);
}
export function isToday(iso: string): boolean { return iso === new Date().toISOString().slice(0, 10); }
