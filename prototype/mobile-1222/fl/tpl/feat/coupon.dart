class Coupon {
  const Coupon(this.code, this.percent, this.min, this.cap);
  final String code;
  final int percent;
  final int min;
  final int cap;
}

String clean(String code) => code.trim().toUpperCase();

int applyCoupon(int cents, Coupon? c) {
  if (c == null || cents < c.min) return cents;
  final cut = cents * c.percent ~/ 100;
  final real = cut < c.cap ? cut : c.cap;
  return cents - real < 0 ? 0 : cents - real;
}
