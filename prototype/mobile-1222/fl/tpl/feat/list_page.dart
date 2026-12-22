import 'package:flutter/material.dart';

import '../core/i18n.dart';
import '../core/load.dart';
import 'cart.dart';
import 'cart_badge.dart';
import 'item.dart';
import 'item_card.dart';
import 'search.dart';

class ListPage extends StatefulWidget {
  const ListPage({super.key, required this.load, required this.cart, required this.t});
  final Future<List<Item>> Function() load;
  final Cart cart;
  final I18n t;

  @override
  State<ListPage> createState() => _ListPageState();
}

class _ListPageState extends State<ListPage> {
  Load<List<Item>> s = const Loading();
  String q = '';

  @override
  void initState() {
    super.initState();
    _go();
  }

  Future<void> _go() async {
    try {
      final l = await widget.load();
      if (mounted) setState(() => s = Ok(l));
    } on StateError catch (e) {
      if (mounted) setState(() => s = Failed(e.message));
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Shop'), actions: [CartBadge(widget.cart)]),
    body: Column(
      children: [
        TextField(onChanged: (v) => setState(() => q = v)),
        Expanded(
          child: switch (s) {
            Loading() => const Center(child: CircularProgressIndicator()),
            Failed(:final why) => Center(child: Text(why)),
            Ok(:final value) => ListView(
              children: [for (final i in search(value, q)) ItemCard(i, widget.cart, widget.t)],
            ),
          },
        ),
      ],
    ),
  );
}
