package shop.PKG

data class Coupon(val code: String, val percent: Int, val min: Long, val cap: Long)

fun clean(code: String): String = code.trim().uppercase()

fun applyCoupon(cents: Long, c: Coupon?): Long {
    if (c == null || cents < c.min) return cents
    val cut = minOf(cents * c.percent / 100, c.cap)
    return maxOf(0, cents - cut)
}
