package shop.PKG

data class Item(val id: Int, val name: String, val cents: Long, val stock: Int, val tags: List<String> = emptyList())
