package shop.PKG

import shop.core.slug

fun link(i: Item): String = "app://shop/item/${i.id}-${slug(i.name)}"

fun idOf(link: String): Int? = Regex("item/(\\d+)").find(link)?.groupValues?.get(1)?.toInt()
