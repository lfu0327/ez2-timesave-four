import 'package:flutter_test/flutter_test.dart';
import 'package:shop/PKG/item.dart';
import 'package:shop/PKG/link.dart';

void main() {
  test('makes', () => expect(link(const Item(7, 'Red Cup', 1, 1)), 'app://shop/item/7-red-cup'));
  test('reads', () {
    expect(idOf('app://shop/item/7-red-cup'), 7);
    expect(idOf('app://shop'), isNull);
  });
}
