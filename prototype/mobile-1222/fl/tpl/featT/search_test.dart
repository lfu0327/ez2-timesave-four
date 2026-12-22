import 'package:flutter_test/flutter_test.dart';
import 'package:shop/PKG/item.dart';
import 'package:shop/PKG/search.dart';

void main() {
  const l = [Item(1, 'Big Tea', 300, 1), Item(2, 'Tea', 900, 1), Item(3, 'Cup', 100, 1, ['tea'])];
  test('order', () => expect(search(l, ' TEA ').map((i) => i.id), [2, 3, 1]));
  test('empty', () => expect(search(l, ' ').length, 3));
}
