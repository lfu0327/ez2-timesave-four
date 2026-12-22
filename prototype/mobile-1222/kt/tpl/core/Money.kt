package shop.core

fun money(cents: Long, cur: String = "TWD"): String {
    val neg = cents < 0
    val abs = if (neg) -cents else cents
    val whole = abs / 100
    val rest = abs % 100
    val g = whole.toString().reversed().chunked(3).joinToString(",").reversed()
    val s = if (rest == 0L) g else g + "." + rest.toString().padStart(2, '0')
    return (if (neg) "-" else "") + symbol(cur) + s
}

fun symbol(cur: String): String = when (cur) {
    "TWD" -> "NT$"
    "JPY" -> "¥"
    "HKD" -> "HK$"
    else -> "$cur "
}
