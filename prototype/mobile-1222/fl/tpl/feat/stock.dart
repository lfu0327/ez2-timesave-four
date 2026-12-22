import 'item.dart';

enum Level { none, low, ok }

Level level(Item i) => i.stock <= 0 ? Level.none : (i.stock < 5 ? Level.low : Level.ok);

bool canBuy(Item i, int n) => n >= 1 && n <= i.stock;
