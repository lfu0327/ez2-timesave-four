import 'package:flutter_test/flutter_test.dart';
import 'package:shop/PKG/coupon.dart';

void main() {
  const c = Coupon('A10', 10, 1000, 300);
  test('percent', () => expect(applyCoupon(2000, c), 1800));
  test('at min', () => expect(applyCoupon(1000, c), 900));
  test('below min', () => expect(applyCoupon(999, c), 999));
  test('cap', () => expect(applyCoupon(10000, c), 9700));
  test('cleans', () => expect(clean(' a10 '), 'A10'));
}
