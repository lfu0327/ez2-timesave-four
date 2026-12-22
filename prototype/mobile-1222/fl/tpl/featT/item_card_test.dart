import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shop/core/i18n.dart';
import 'package:shop/PKG/cart.dart';
import 'package:shop/PKG/item.dart';
import 'package:shop/PKG/item_card.dart';

void main() {
  const t = I18n({'buy': 'Buy', 'sold_out': 'Sold out'});
  testWidgets('buys', (w) async {
    final c = Cart();
    await w.pumpWidget(MaterialApp(home: ItemCard(const Item(1, 'Tea', 1000, 2), c, t)));
    await w.tap(find.text('Buy'));
    expect(c.count, 1);
  });
  testWidgets('sold out', (w) async {
    await w.pumpWidget(MaterialApp(home: ItemCard(const Item(1, 'Tea', 1000, 0), Cart(), t)));
    expect(find.text('Sold out'), findsOneWidget);
    expect(find.byType(FilledButton), findsNothing);
  });
}
