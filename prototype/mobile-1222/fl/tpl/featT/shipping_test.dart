import 'package:flutter_test/flutter_test.dart';
import 'package:shop/PKG/shipping.dart';

void main() {
  test('free', () => expect(shipping(100000, 'TW'), 0));
  test('tw', () => expect(shipping(99999, 'TW'), 8000));
  test('far', () => expect(shipping(1, 'JP'), 25000));
}
