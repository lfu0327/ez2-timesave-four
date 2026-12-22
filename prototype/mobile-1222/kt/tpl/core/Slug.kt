package shop.core

fun slug(s: String): String =
    s.trim().lowercase().replace(Regex("[^\\p{L}\\p{N}]+"), "-").trim('-')
