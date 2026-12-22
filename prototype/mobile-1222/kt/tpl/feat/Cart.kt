package shop.PKG

data class Line(val item: Item, val n: Int)

class Cart(val lines: List<Line> = emptyList()) {
    fun add(item: Item, n: Int = 1): Cart {
        val now = lines.firstOrNull { it.item.id == item.id }?.n ?: 0
        require(canBuy(item, now + n)) { "not enough stock" }
        val rest = lines.filter { it.item.id != item.id }
        return Cart(rest + Line(item, now + n))
    }

    fun remove(id: Int): Cart = Cart(lines.filter { it.item.id != id })
    fun count(): Int = lines.sumOf { it.n }
    fun sum(): Long = lines.sumOf { it.item.cents * it.n }
}
