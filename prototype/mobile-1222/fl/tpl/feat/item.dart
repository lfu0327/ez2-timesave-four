class Item {
  const Item(this.id, this.name, this.cents, this.stock, [this.tags = const []]);
  final int id;
  final String name;
  final int cents;
  final int stock;
  final List<String> tags;
}
