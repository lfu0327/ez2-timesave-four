package shop.PKG

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import shop.core.Load

fun interface Repo {
    suspend fun items(): List<Item>
}

class ListModel(private val repo: Repo, private val scope: CoroutineScope) {
    private val s = MutableStateFlow<Load<List<Item>>>(Load.Loading)
    val state: StateFlow<Load<List<Item>>> get() = s
    private var all: List<Item> = emptyList()

    fun load() = scope.launch {
        s.value = Load.Loading
        s.value = try {
            all = repo.items()
            Load.Ok(all)
        } catch (e: IllegalStateException) {
            Load.Failed(e.message ?: "unknown")
        }
    }

    fun find(q: String) {
        s.value = Load.Ok(search(all, q))
    }
}
