import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shop/core/price_text.dart';

void main() {
  testWidgets('shows was', (t) async {
    await t.pumpWidget(const MaterialApp(home: PriceText(1000, was: 2000)));
    expect(find.text(r'NT$10'), findsOneWidget);
    expect(find.text(r'NT$20'), findsOneWidget);
  });
  testWidgets('same price hides was', (t) async {
    await t.pumpWidget(const MaterialApp(home: PriceText(1000, was: 1000)));
    expect(find.byType(Text), findsOneWidget);
  });
}
