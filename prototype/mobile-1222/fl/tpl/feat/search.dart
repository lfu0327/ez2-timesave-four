import 'item.dart';

List<Item> search(List<Item> items, String q) {
  final w = q.trim().toLowerCase();
  if (w.isEmpty) return items;
  final hit = items.where((i) => i.name.toLowerCase().contains(w) || i.tags.contains(w)).toList();
  int rank(Item i) => i.name.toLowerCase().startsWith(w) ? 0 : 1;
  hit.sort((a, b) => rank(a) != rank(b) ? rank(a) - rank(b) : a.cents - b.cents);
  return hit;
}
