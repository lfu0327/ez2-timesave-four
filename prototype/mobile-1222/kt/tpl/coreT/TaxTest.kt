package shop.core

import org.junit.Assert.assertEquals
import org.junit.Test

class TaxTest {
    @Test fun tw() = assertEquals(500L, taxOf(10_000, "TW"))
    @Test fun rounds() = assertEquals(1L, taxOf(10, "TW"))
    @Test fun hk() = assertEquals(0L, taxOf(10_000, "HK"))
    @Test(expected = IllegalArgumentException::class) fun unknown() { taxOf(1, "XX") }
}
