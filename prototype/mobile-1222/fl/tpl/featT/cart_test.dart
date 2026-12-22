import 'package:flutter_test/flutter_test.dart';
import 'package:shop/PKG/cart.dart';
import 'package:shop/PKG/item.dart';

void main() {
  const a = Item(1, 'a', 1000, 3), b = Item(2, 'b', 500, 9);
  test('adds', () => expect((Cart()..add(a, 2)..add(b, 3)).sum, 3500));
  test('merges', () => expect((Cart()..add(a)..add(a)).lines.length, 1));
  test('too many', () => expect((Cart()..add(a, 2)).add(a, 2), isFalse));
  test('tells listeners', () {
    var n = 0;
    final c = Cart()..addListener(() => n++);
    c..add(a)..remove(1)..remove(9);
    expect(n, 2);
  });
}
