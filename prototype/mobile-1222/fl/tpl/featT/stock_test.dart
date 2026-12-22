import 'package:flutter_test/flutter_test.dart';
import 'package:shop/PKG/item.dart';
import 'package:shop/PKG/stock.dart';

void main() {
  Item i(int n) => Item(1, 'a', 100, n);
  test('levels', () {
    expect(level(i(0)), Level.none);
    expect(level(i(4)), Level.low);
    expect(level(i(5)), Level.ok);
  });
  test('can buy', () {
    expect(canBuy(i(3), 3), isTrue);
    expect(canBuy(i(3), 4), isFalse);
    expect(canBuy(i(3), 0), isFalse);
  });
}
