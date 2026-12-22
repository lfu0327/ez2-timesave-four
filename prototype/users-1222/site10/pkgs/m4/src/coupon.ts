export type Coupon = { code: string; kind: 'percent' | 'fixed'; value: number; min?: number; until?: string };
export function apply(cents: number, c: Coupon, today: string): number {
  if (c.min !== undefined && cents < c.min) return cents;
  if (c.until !== undefined && today > c.until) return cents;
  const cut = c.kind === 'percent' ? Math.floor((cents * c.value) / 100) : c.value;
  return Math.max(0, cents - cut);
}
export function normalize(code: string): string { return code.trim().toUpperCase().replace(/\s+/g, ''); }
