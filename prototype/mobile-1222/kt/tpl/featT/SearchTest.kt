package shop.PKG

import org.junit.Assert.assertEquals
import org.junit.Test

class SearchTest {
    private val l = listOf(Item(1, "Big Tea", 300, 1), Item(2, "Tea", 900, 1), Item(3, "Cup", 100, 1, listOf("tea")))
    @Test fun order() = assertEquals(listOf(2, 3, 1), search(l, " TEA ").map { it.id })
    @Test fun empty() = assertEquals(3, search(l, " ").size)
    @Test fun pages() = assertEquals(listOf(3), page(l, 2, 2).map { it.id })
}
