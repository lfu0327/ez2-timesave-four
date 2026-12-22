import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shop/PKG/cart.dart';
import 'package:shop/PKG/checkout.dart';
import 'package:shop/PKG/coupon.dart';
import 'package:shop/PKG/item.dart';

void main() {
  testWidgets('rows', (w) async {
    final c = Cart()..add(const Item(1, 'a', 50000, 5));
    await w.pumpWidget(MaterialApp(home: Scaffold(body: Checkout(c, coupon: const Coupon('X', 10, 0, 99999)))));
    expect(find.text(r'-NT$50'), findsOneWidget);
    expect(find.text(r'NT$552.50'), findsOneWidget);
  });
  testWidgets('empty cannot pay', (w) async {
    await w.pumpWidget(MaterialApp(home: Scaffold(body: Checkout(Cart()))));
    expect(w.widget<FilledButton>(find.byType(FilledButton)).onPressed, isNull);
  });
}
