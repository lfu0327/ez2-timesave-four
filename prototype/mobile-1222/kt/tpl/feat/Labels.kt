package shop.PKG

import shop.core.I18n

fun stockLabel(i: Item, t: I18n): String = when (level(i)) {
    Level.NONE -> t.t("sold_out")
    Level.LOW -> t.t("low").replace("{n}", i.stock.toString())
    Level.OK -> t.t("buy")
}
