package io.github.orphytype.glint.data

import android.net.Uri
import androidx.annotation.OptIn
import androidx.media3.common.C
import androidx.media3.common.util.UnstableApi
import androidx.media3.datasource.DataSource
import androidx.media3.datasource.DataSpec
import androidx.media3.datasource.TransferListener
import java.nio.ByteBuffer
import javax.crypto.Cipher
import javax.crypto.spec.IvParameterSpec
import javax.crypto.spec.SecretKeySpec

object AesCtrCrypto {

    fun parseHexKey(hex: String): ByteArray? {
        val clean = hex.trim()
        if (clean.length != 32) return null
        val out = ByteArray(16)
        for (i in 0 until 16) {
            val hi = Character.digit(clean[i * 2], 16)
            val lo = Character.digit(clean[i * 2 + 1], 16)
            if (hi < 0 || lo < 0) return null
            out[i] = ((hi shl 4) or lo).toByte()
        }
        return out
    }

    fun applyAt(key: ByteArray, byteOffset: Long, buf: ByteArray, off: Int, len: Int) {
        if (len <= 0) return
        val blockIdx = byteOffset ushr 4
        val intraSkip = (byteOffset and 15L).toInt()

        val iv = ByteArray(16)
        ByteBuffer.wrap(iv).putLong(8, blockIdx)

        val cipher = Cipher.getInstance("AES/CTR/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, SecretKeySpec(key, "AES"), IvParameterSpec(iv))

        if (intraSkip > 0) {
            cipher.update(ByteArray(intraSkip))
        }
        val plain = cipher.update(buf, off, len)
        if (plain != null && plain.isNotEmpty()) {
            System.arraycopy(plain, 0, buf, off, plain.size.coerceAtMost(len))
        }
    }
}

@OptIn(UnstableApi::class)
class YandexAesDataSource(
    private val upstream: DataSource,
    private val keyResolver: (Uri) -> ByteArray?,
) : DataSource {

    private var activeKey: ByteArray? = null
    private var currentOffset: Long = 0L

    override fun addTransferListener(transferListener: TransferListener) {
        upstream.addTransferListener(transferListener)
    }

    override fun open(dataSpec: DataSpec): Long {
        activeKey = keyResolver(dataSpec.uri)
        currentOffset = dataSpec.position
        return upstream.open(dataSpec)
    }

    override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
        val read = upstream.read(buffer, offset, length)
        if (read > 0) {
            val key = activeKey
            if (key != null) {
                AesCtrCrypto.applyAt(key, currentOffset, buffer, offset, read)
            }
            currentOffset += read.toLong()
        }
        return read
    }

    override fun getUri(): Uri? = upstream.uri

    override fun getResponseHeaders(): Map<String, List<String>> = upstream.responseHeaders

    override fun close() {
        activeKey = null
        currentOffset = 0L
        upstream.close()
    }

    class Factory(
        private val upstreamFactory: DataSource.Factory,
        private val keyResolver: (Uri) -> ByteArray?,
    ) : DataSource.Factory {
        override fun createDataSource(): DataSource = YandexAesDataSource(
            upstream = upstreamFactory.createDataSource(),
            keyResolver = keyResolver,
        )
    }
}
