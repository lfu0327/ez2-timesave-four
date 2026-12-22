package shop.PKG

import org.junit.Assert.assertEquals
import org.junit.Test

class CouponTest {
    private val c = Coupon("A10", 10, 1000, 300)
    @Test fun percent() = assertEquals(1800L, applyCoupon(2000, c))
    @Test fun atMin() = assertEquals(900L, applyCoupon(1000, c))
    @Test fun belowMin() = assertEquals(999L, applyCoupon(999, c))
    @Test fun cap() = assertEquals(9700L, applyCoupon(10_000, c))
    @Test fun cleans() = assertEquals("A10", clean(" a10 "))
}
