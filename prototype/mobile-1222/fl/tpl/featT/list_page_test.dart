import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shop/core/i18n.dart';
import 'package:shop/PKG/cart.dart';
import 'package:shop/PKG/item.dart';
import 'package:shop/PKG/list_page.dart';

void main() {
  const items = [Item(1, 'Tea', 1000, 2), Item(2, 'Cup', 500, 2)];
  testWidgets('loads, filters, counts', (w) async {
    final t = (await w.runAsync(() => I18n.load('en')))!;
    final c = Cart();
    await w.pumpWidget(MaterialApp(home: ListPage(load: () async => items, cart: c, t: t)));
    await w.pumpAndSettle();
    expect(find.text('Tea'), findsOneWidget);
    await w.enterText(find.byType(TextField), 'cup');
    await w.pump();
    expect(find.text('Tea'), findsNothing);
    await w.tap(find.text('Buy'));
    await w.pump();
    expect(find.text('1'), findsOneWidget);
  });
  testWidgets('offline', (w) async {
    await w.pumpWidget(MaterialApp(
      home: ListPage(load: () async => throw StateError('offline'), cart: Cart(), t: const I18n({})),
    ));
    await w.pumpAndSettle();
    expect(find.text('offline'), findsOneWidget);
  });
}
