package shop.core

class I18n(private val lang: String) {
    private val table: Map<String, String> = load(lang)
    fun t(key: String): String = table[key] ?: key

    companion object {
        private fun load(lang: String): Map<String, String> {
            val s = I18n::class.java.getResourceAsStream("/lang/$lang.properties")
                ?: throw IllegalArgumentException("no language $lang")
            return s.bufferedReader().useLines { ls ->
                ls.filter { "=" in it }.associate { it.substringBefore("=").trim() to it.substringAfter("=").trim() }
            }
        }
    }
}
