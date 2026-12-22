import 'package:flutter_test/flutter_test.dart';
import 'package:shop/core/tax.dart';

void main() {
  test('tw', () => expect(taxOf(10000, 'TW'), 500));
  test('rounds', () => expect(taxOf(10, 'TW'), 1));
  test('hk', () => expect(taxOf(10000, 'HK'), 0));
  test('unknown', () => expect(() => taxOf(1, 'XX'), throwsArgumentError));
}
