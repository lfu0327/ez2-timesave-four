package shop.PKG

import org.junit.Assert.assertEquals
import org.junit.Test
import shop.core.I18n

class LabelsTest {
    private val t = I18n("en")
    @Test fun sold() = assertEquals("Sold out", stockLabel(Item(1, "a", 1, 0), t))
    @Test fun low() = assertEquals("Only 2 left", stockLabel(Item(1, "a", 1, 2), t))
    @Test fun ok() = assertEquals("Buy", stockLabel(Item(1, "a", 1, 9), t))
}
