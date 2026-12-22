package shop.PKG

fun shipping(cents: Long, country: String): Long = when {
    cents >= 100_000 -> 0
    country == "TW" -> 8_000
    else -> 25_000
}
