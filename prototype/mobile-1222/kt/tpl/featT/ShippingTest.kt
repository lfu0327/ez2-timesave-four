package shop.PKG

import org.junit.Assert.assertEquals
import org.junit.Test

class ShippingTest {
    @Test fun free() = assertEquals(0L, shipping(100_000, "TW"))
    @Test fun tw() = assertEquals(8_000L, shipping(99_999, "TW"))
    @Test fun far() = assertEquals(25_000L, shipping(1, "JP"))
}
