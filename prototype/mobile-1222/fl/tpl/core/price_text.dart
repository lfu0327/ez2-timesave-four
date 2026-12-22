import 'package:flutter/material.dart';

import 'money.dart';

class PriceText extends StatelessWidget {
  const PriceText(this.cents, {super.key, this.cur = 'TWD', this.was});
  final int cents;
  final int? was;
  final String cur;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    children: [
      Text(money(cents, cur)),
      if (was != null && was! > cents)
        Text(money(was!, cur), style: const TextStyle(decoration: TextDecoration.lineThrough)),
    ],
  );
}
