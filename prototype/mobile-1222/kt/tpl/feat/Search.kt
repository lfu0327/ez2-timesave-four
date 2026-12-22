package shop.PKG

fun search(items: List<Item>, q: String): List<Item> {
    val w = q.trim().lowercase()
    if (w.isEmpty()) return items
    return items.filter { w in it.name.lowercase() || it.tags.any { t -> t == w } }
        .sortedWith(compareBy({ !it.name.lowercase().startsWith(w) }, { it.cents }))
}

fun page(items: List<Item>, n: Int, size: Int = 20): List<Item> =
    items.drop((n - 1) * size).take(size)
