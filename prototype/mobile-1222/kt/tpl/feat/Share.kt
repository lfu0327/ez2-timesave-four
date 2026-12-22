package shop.PKG

import shop.core.esc
import shop.core.money

fun shareText(i: Item, cur: String): String = "<b>${esc(i.name)}</b> ${money(i.cents, cur)} ${link(i)}"
