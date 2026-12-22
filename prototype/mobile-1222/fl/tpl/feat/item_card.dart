import 'package:flutter/material.dart';

import '../core/i18n.dart';
import '../core/price_text.dart';
import 'cart.dart';
import 'item.dart';
import 'stock.dart';

class ItemCard extends StatelessWidget {
  const ItemCard(this.item, this.cart, this.t, {super.key});
  final Item item;
  final Cart cart;
  final I18n t;

  @override
  Widget build(BuildContext context) {
    final l = level(item);
    return Card(
      child: ListTile(
        title: Text(item.name),
        subtitle: PriceText(item.cents),
        trailing: l == Level.none
            ? Text(t.t('sold_out'))
            : FilledButton(onPressed: () => cart.add(item), child: Text(t.t('buy'))),
      ),
    );
  }
}
