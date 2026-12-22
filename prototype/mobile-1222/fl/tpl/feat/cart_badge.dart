import 'package:flutter/material.dart';

import 'cart.dart';

class CartBadge extends StatelessWidget {
  const CartBadge(this.cart, {super.key});
  final Cart cart;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: cart,
    builder: (_, _) => Badge(
      isLabelVisible: cart.count > 0,
      label: Text(cart.count > 99 ? '99+' : '${cart.count}'),
      child: const Icon(Icons.shopping_cart),
    ),
  );
}
