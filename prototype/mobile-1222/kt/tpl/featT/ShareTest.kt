package shop.PKG

import org.junit.Assert.assertEquals
import org.junit.Test

class ShareTest {
    @Test fun escapes() = assertEquals("<b>A&amp;B</b> NT$10 app://shop/item/1-a-b", shareText(Item(1, "A&B", 1000, 1), "TWD"))
}
