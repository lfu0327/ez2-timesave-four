import 'package:flutter_test/flutter_test.dart';
import 'package:shop/core/slug.dart';

void main() {
  test('spaces', () => expect(slug('  Red Tea  Cup! '), 'red-tea-cup'));
  test('chinese', () => expect(slug('茶杯 (大)'), '茶杯-大'));
}
