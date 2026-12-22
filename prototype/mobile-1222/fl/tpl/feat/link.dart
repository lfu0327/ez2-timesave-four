import '../core/slug.dart';
import 'item.dart';

String link(Item i) => 'app://shop/item/${i.id}-${slug(i.name)}';

int? idOf(String link) => int.tryParse(RegExp(r'item/(\d+)').firstMatch(link)?.group(1) ?? '');
