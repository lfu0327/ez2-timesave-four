import 'package:flutter_test/flutter_test.dart';
import 'package:shop/core/i18n.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  test('zh', () async => expect((await I18n.load('zh')).t('buy'), '購買'));
  test('missing', () async => expect((await I18n.load('en')).t('nope'), 'nope'));
  test('same keys', () async {
    for (final l in ['en', 'zh']) {
      final t = await I18n.load(l);
      for (final k in ['buy', 'low', 'sold_out', 'cart']) {
        expect(t.t(k), isNot(k));
      }
    }
  });
}
