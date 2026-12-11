package io.github.jackwener.dsh.core.capability

/**
 * Optional Rust acceleration for the pure hot paths in [ScreenModel]
 * (`rust/dsh-core`, shipped as `libdshcore.so` when built).
 *
 * Every entry point returns null when the native library is missing or
 * a call fails, and callers fall back to the original Kotlin
 * implementation, so behavior is identical with or without Rust.
 */
object RustCore {
    val available: Boolean by lazy {
        try {
            System.loadLibrary("dshcore")
            true
        } catch (_: Throwable) {
            false
        }
    }

    @JvmStatic
    private external fun nativeOutwardMatches(label: String?): Boolean

    @JvmStatic
    private external fun nativeLimitNotice(
        beforeLabels: Array<String?>?,
        afterLabels: Array<String?>,
        afterEditable: BooleanArray,
        afterSystem: BooleanArray,
    ): String?

    @JvmStatic
    private external fun nativeScreenDiff(
        oldPackage: String?,
        oldIds: Array<String>,
        oldContents: Array<String>,
        oldSystem: BooleanArray,
        newPackage: String?,
        newIds: Array<String>,
        newContents: Array<String>,
        newSystem: BooleanArray,
    ): IntArray

    /** Null = native unavailable/failed; caller uses the Kotlin implementation. */
    fun outwardMatches(label: String?): Boolean? =
        if (!available) null else try {
            nativeOutwardMatches(label)
        } catch (_: Throwable) {
            null
        }

    /**
     * The matched notice, or null. A null here is ambiguous (no match vs
     * native failure), so callers re-run the Kotlin implementation on
     * null; a non-null result is trusted as-is.
     */
    fun limitNotice(before: Frame?, after: Frame): String? {
        if (!available) return null
        return try {
            nativeLimitNotice(
                before?.elements?.map { it.label }?.toTypedArray(),
                after.elements.map { it.label }.toTypedArray(),
                BooleanArray(after.elements.size) { after.elements[it].editable },
                BooleanArray(after.elements.size) { after.elements[it].system },
            )
        } catch (_: Throwable) {
            null
        }
    }

    /** Null = native unavailable/failed; caller uses the Kotlin implementation. */
    fun screenDiff(old: Frame, new: Frame): ScreenDiff? {
        if (!available) return null
        return try {
            val encoded = nativeScreenDiff(
                old.packageName,
                old.ids.toTypedArray(),
                old.elements.map { it.content() }.toTypedArray(),
                BooleanArray(old.elements.size) { old.elements[it].system },
                new.packageName,
                new.ids.toTypedArray(),
                new.elements.map { it.content() }.toTypedArray(),
                BooleanArray(new.elements.size) { new.elements[it].system },
            )
            decode(encoded)
        } catch (_: Throwable) {
            null
        }
    }

    /**
     * `[pageChanged, addedCount, added…, removedCount, removed…,
     * changedCount, changed…]`; null on any malformed encoding.
     */
    internal fun decode(encoded: IntArray): ScreenDiff? {
        if (encoded.size < 4) return null
        var pos = 0
        val pageChanged = encoded[pos++] != 0
        fun part(): List<Int>? {
            if (pos >= encoded.size) return null
            val count = encoded[pos++]
            if (count < 0 || pos + count > encoded.size) return null
            val values = encoded.slice(pos until pos + count)
            pos += count
            return values
        }
        val added = part() ?: return null
        val removed = part() ?: return null
        val changed = part() ?: return null
        if (pos != encoded.size) return null
        return ScreenDiff(added, removed, changed, pageChanged)
    }
}
