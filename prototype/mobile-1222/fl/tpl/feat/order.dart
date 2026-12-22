import '../core/tax.dart';
import 'cart.dart';
import 'coupon.dart';
import 'shipping.dart';

class Total {
  const Total(this.goods, this.off, this.ship, this.tax);
  final int goods, off, ship, tax;
  int get all => goods - off + ship + tax;
}

Total total(Cart cart, Coupon? c, String country) {
  final goods = cart.sum;
  final after = applyCoupon(goods, c);
  final ship = cart.count == 0 ? 0 : shipping(after, country);
  return Total(goods, goods - after, ship, taxOf(after, country));
}
