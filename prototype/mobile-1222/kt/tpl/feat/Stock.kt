package shop.PKG

enum class Level { NONE, LOW, OK }

fun level(i: Item): Level = when {
    i.stock <= 0 -> Level.NONE
    i.stock < 5 -> Level.LOW
    else -> Level.OK
}

fun canBuy(i: Item, n: Int): Boolean = n >= 1 && n <= i.stock
