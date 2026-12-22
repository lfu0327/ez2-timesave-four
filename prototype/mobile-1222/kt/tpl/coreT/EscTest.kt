package shop.core

import org.junit.Assert.assertEquals
import org.junit.Test

class EscTest {
    @Test fun tags() = assertEquals("&lt;a&gt;&amp;&quot;", esc("<a>&\""))
}
