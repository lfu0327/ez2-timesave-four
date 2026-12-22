package shop.PKG

import shop.core.money
import shop.core.taxOf

data class Total(val goods: Long, val off: Long, val ship: Long, val tax: Long) {
    val all: Long get() = goods - off + ship + tax
}

fun total(cart: Cart, c: Coupon?, country: String): Total {
    val goods = cart.sum()
    val after = applyCoupon(goods, c)
    val ship = if (cart.count() == 0) 0 else shipping(after, country)
    return Total(goods, goods - after, ship, taxOf(after, country))
}

fun receipt(t: Total, cur: String): String =
    listOf("goods" to t.goods, "off" to -t.off, "ship" to t.ship, "tax" to t.tax, "all" to t.all)
        .joinToString("\n") { (k, v) -> "$k ${money(v, cur)}" }
