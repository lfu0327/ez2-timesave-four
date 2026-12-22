package shop.core

import org.junit.Assert.assertEquals
import org.junit.Test

class MoneyTest {
    @Test fun whole() = assertEquals("NT$1,234", money(123_400))
    @Test fun cents() = assertEquals("NT$1,234.05", money(123_405))
    @Test fun negative() = assertEquals("-¥10", money(-1000, "JPY"))
    @Test fun other() = assertEquals("USD 5", money(500, "USD"))
}
