package shop.PKG

import org.junit.Assert.assertEquals
import org.junit.Test

class OrderTest {
    private val cart = Cart().add(Item(1, "a", 50_000, 5), 1)
    @Test fun sums() = assertEquals(60_500L, total(cart, null, "TW").all)
    @Test fun withCoupon() = assertEquals(5_000L, total(cart, Coupon("X", 10, 0, 99_999), "TW").off)
    @Test fun emptyShipsFree() = assertEquals(0L, total(Cart(), null, "TW").all)
    @Test fun prints() = assertEquals(
        "goods NT$500\noff NT$0\nship NT$80\ntax NT$25\nall NT$605", receipt(total(cart, null, "TW"), "TWD"))
}
