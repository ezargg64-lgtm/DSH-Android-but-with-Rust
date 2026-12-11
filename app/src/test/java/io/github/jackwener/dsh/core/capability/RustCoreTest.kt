package io.github.jackwener.dsh.core.capability

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RustCoreTest {
    @Test fun decodeMatchesRustEncoding() {
        // [pageChanged, addedCount, added…, removedCount, removed…, changedCount, changed…]
        val diff = RustCore.decode(intArrayOf(0, 1, 8, 1, 0, 1, 7))!!
        assertFalse(diff.pageChanged)
        assertEquals(listOf(8), diff.added)
        assertEquals(listOf(0), diff.removed)
        assertEquals(listOf(7), diff.changed)
        assertTrue(RustCore.decode(intArrayOf(1, 0, 0, 0))!!.pageChanged)
    }

    @Test fun decodeRejectsMalformedEncodings() {
        assertNull(RustCore.decode(intArrayOf()))
        assertNull(RustCore.decode(intArrayOf(0, 2, 1)))
        assertNull(RustCore.decode(intArrayOf(0, -1, 0, 0)))
        assertNull(RustCore.decode(intArrayOf(0, 0, 0, 0, 9)))
    }

    @Test fun fallbackIsIdenticalWithoutNativeLibrary() {
        // On the JVM unit-test classpath libdshcore is absent, so the
        // public entry points must behave exactly like the Kotlin ones.
        if (RustCore.available) return
        assertNull(RustCore.outwardMatches("发送"))
        assertTrue(OutwardAction.matches("发送"))
        assertFalse(OutwardAction.matches("已关注"))
    }
}
