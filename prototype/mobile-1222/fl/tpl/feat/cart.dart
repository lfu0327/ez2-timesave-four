import 'package:flutter/foundation.dart';

import 'item.dart';
import 'stock.dart';

class Cart extends ChangeNotifier {
  final Map<int, (Item, int)> _l = {};

  bool add(Item i, [int n = 1]) {
    final now = _l[i.id]?.$2 ?? 0;
    if (!canBuy(i, now + n)) return false;
    _l[i.id] = (i, now + n);
    notifyListeners();
    return true;
  }

  void remove(int id) {
    if (_l.remove(id) != null) notifyListeners();
  }

  int get count => _l.values.fold(0, (a, x) => a + x.$2);
  int get sum => _l.values.fold(0, (a, x) => a + x.$1.cents * x.$2);
  List<(Item, int)> get lines => _l.values.toList();
}
