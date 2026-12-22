package shop.PKG

import org.junit.Assert.*
import org.junit.Test

class StockTest {
    private fun i(n: Int) = Item(1, "a", 100, n)
    @Test fun none() = assertEquals(Level.NONE, level(i(0)))
    @Test fun low() = assertEquals(Level.LOW, level(i(4)))
    @Test fun ok() = assertEquals(Level.OK, level(i(5)))
    @Test fun buy() { assertTrue(canBuy(i(3), 3)); assertFalse(canBuy(i(3), 4)); assertFalse(canBuy(i(3), 0)) }
}
