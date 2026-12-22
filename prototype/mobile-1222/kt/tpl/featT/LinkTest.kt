package shop.PKG

import org.junit.Assert.*
import org.junit.Test

class LinkTest {
    @Test fun makes() = assertEquals("app://shop/item/7-red-cup", link(Item(7, "Red Cup", 1, 1)))
    @Test fun reads() { assertEquals(7, idOf("app://shop/item/7-red-cup")); assertNull(idOf("app://shop")) }
}
