package com.tokenquota.widget.ui

import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import java.math.BigDecimal
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

object QuotaDisplayText {
    private val timeFormatter = DateTimeFormatter.ofPattern("HH:mm")

    fun amount(snapshot: QuotaSnapshot): String = when (val state = snapshot.state) {
        QuotaLoadState.Loading -> "加载中…"
        is QuotaLoadState.Error -> state.message
        QuotaLoadState.Success -> successAmount(snapshot)
    }

    fun updatedAt(snapshot: QuotaSnapshot, zone: ZoneId): String {
        if (snapshot.updatedAt == Instant.EPOCH) {
            return "未更新"
        }
        return time(snapshot.updatedAt, zone)
    }

    fun time(instant: Instant, zone: ZoneId): String =
        timeFormatter.withZone(zone).format(instant)

    private fun successAmount(snapshot: QuotaSnapshot): String {
        val remaining = snapshot.remainingAmount ?: return "暂无额度数据"
        val symbol = currencySymbol(snapshot.currency)
        val remainingText = formatAmount(symbol, remaining)
        val total = snapshot.totalAmount ?: return remainingText
        return "$remainingText / ${formatAmount(symbol, total)}"
    }

    private fun formatAmount(prefix: String, amount: BigDecimal): String =
        prefix + String.format(Locale.ROOT, "%,.2f", amount)

    private fun currencySymbol(currency: String?): String = when (currency?.uppercase(Locale.ROOT)) {
        "USD" -> "$"
        "CNY", "RMB" -> "¥"
        "EUR" -> "€"
        else -> ""
    }
}