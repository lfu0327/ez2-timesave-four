package shop.PKG

import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test
import shop.core.Load

@OptIn(ExperimentalCoroutinesApi::class)
class ListModelTest {
    private val l = listOf(Item(1, "Tea", 1, 1), Item(2, "Cup", 1, 1))
    @Test fun loads() = runTest {
        val m = ListModel({ l }, this)
        assertEquals(Load.Loading, m.state.value)
        m.load(); advanceUntilIdle()
        assertEquals(Load.Ok(l), m.state.value)
        m.find("cup")
        assertEquals(Load.Ok(listOf(l[1])), m.state.value)
    }
    @Test fun fails() = runTest {
        val m = ListModel({ error("offline") }, this)
        m.load(); advanceUntilIdle()
        assertEquals(Load.Failed("offline"), m.state.value)
    }
}
