package shop.core

private val rates = mapOf("TW" to 5, "JP" to 10, "HK" to 0)

fun taxOf(cents: Long, country: String): Long {
    val r = rates[country] ?: throw IllegalArgumentException("no tax for $country")
    return (cents * r + 50) / 100
}
