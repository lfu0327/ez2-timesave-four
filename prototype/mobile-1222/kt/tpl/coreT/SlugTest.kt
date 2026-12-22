package shop.core

import org.junit.Assert.assertEquals
import org.junit.Test

class SlugTest {
    @Test fun spaces() = assertEquals("red-tea-cup", slug("  Red Tea  Cup! "))
    @Test fun chinese() = assertEquals("茶杯-大", slug("茶杯 (大)"))
}
