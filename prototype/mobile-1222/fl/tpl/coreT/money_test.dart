import 'package:flutter_test/flutter_test.dart';
import 'package:shop/core/money.dart';

void main() {
  test('whole', () => expect(money(123400), r'NT$1,234'));
  test('cents', () => expect(money(123405), r'NT$1,234.05'));
  test('negative', () => expect(money(-1000, 'JPY'), '-¥10'));
  test('other', () => expect(money(500, 'USD'), 'USD 5'));
}
