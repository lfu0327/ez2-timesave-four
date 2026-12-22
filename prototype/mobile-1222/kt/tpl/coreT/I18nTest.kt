package shop.core

import org.junit.Assert.assertEquals
import org.junit.Test

class I18nTest {
    @Test fun zh() = assertEquals("購買", I18n("zh").t("buy"))
    @Test fun missing() = assertEquals("nope", I18n("en").t("nope"))
    @Test fun sameKeys() {
        val ks = listOf("buy", "low", "sold_out", "cart")
        for (l in listOf("en", "zh")) for (k in ks) assert(I18n(l).t(k) != k) { "$l $k" }
    }
}
