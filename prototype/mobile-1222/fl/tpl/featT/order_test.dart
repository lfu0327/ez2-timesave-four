import 'package:flutter_test/flutter_test.dart';
import 'package:shop/PKG/cart.dart';
import 'package:shop/PKG/coupon.dart';
import 'package:shop/PKG/item.dart';
import 'package:shop/PKG/order.dart';

void main() {
  final cart = Cart()..add(const Item(1, 'a', 50000, 5));
  test('sums', () => expect(total(cart, null, 'TW').all, 60500));
  test('coupon', () => expect(total(cart, const Coupon('X', 10, 0, 99999), 'TW').off, 5000));
  test('empty ships free', () => expect(total(Cart(), null, 'TW').all, 0));
}
