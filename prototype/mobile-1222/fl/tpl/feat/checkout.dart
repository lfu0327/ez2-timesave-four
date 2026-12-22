import 'package:flutter/material.dart';

import '../core/money.dart';
import 'cart.dart';
import 'coupon.dart';
import 'order.dart';

class Checkout extends StatelessWidget {
  const Checkout(this.cart, {super.key, this.coupon, this.country = 'TW'});
  final Cart cart;
  final Coupon? coupon;
  final String country;

  @override
  Widget build(BuildContext context) {
    final t = total(cart, coupon, country);
    Widget row(String k, int v) =>
        Row(mainAxisAlignment: MainAxisAlignment.spaceBetween, children: [Text(k), Text(money(v))]);
    return Column(
      children: [
        row('goods', t.goods),
        if (t.off > 0) row('off', -t.off),
        row('ship', t.ship),
        row('tax', t.tax),
        row('all', t.all),
        FilledButton(onPressed: cart.count == 0 ? null : () {}, child: const Text('pay')),
      ],
    );
  }
}
