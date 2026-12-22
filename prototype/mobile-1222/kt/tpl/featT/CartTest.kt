package shop.PKG

import org.junit.Assert.assertEquals
import org.junit.Test

class CartTest {
    private val a = Item(1, "a", 1000, 3)
    private val b = Item(2, "b", 500, 9)
    @Test fun adds() = assertEquals(3500L, Cart().add(a, 2).add(b, 3).sum())
    @Test fun merges() = assertEquals(1, Cart().add(a).add(a).lines.size)
    @Test fun counts() = assertEquals(2, Cart().add(a).add(a).count())
    @Test(expected = IllegalArgumentException::class) fun tooMany() { Cart().add(a, 2).add(a, 2) }
    @Test fun removes() = assertEquals(500L, Cart().add(a).add(b).remove(1).sum())
}
