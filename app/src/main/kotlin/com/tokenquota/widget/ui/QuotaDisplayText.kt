package com.tokenquota.widget.ui

import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.domain.QuotaWindow
import java.time.Duration
import java.math.BigDecimal
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

object QuotaDisplayText {
    private val timeFormatter = DateTimeFormatter.ofPattern("HH:mm")
    private val resetTimeFormatter = DateTimeFormatter.ofPattern("M月d日 HH:mm")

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
        val remaining = snapshot.remainingAmount ?: return usedTokens(snapshot)
        val symbol = currencySymbol(snapshot.currency)
        val remainingText = formatAmount(symbol, remaining)
        val total = snapshot.totalAmount ?: return remainingText
        return "$remainingText / ${formatAmount(symbol, total)}"
    }

    private fun usedTokens(snapshot: QuotaSnapshot): String =
        snapshot.usedAmount?.let { "已用 ${tokenCount(it.toLong())} Tokens" } ?: "暂无额度数据"

    private fun formatAmount(prefix: String, amount: BigDecimal): String =
        prefix + String.format(Locale.ROOT, "%,.2f", amount)

    private fun currencySymbol(currency: String?): String = when (currency?.uppercase(Locale.ROOT)) {
        "USD" -> "$"
        "CNY", "RMB" -> "¥"
        "EUR" -> "€"
        else -> ""
    }
    fun usageRows(snapshot: QuotaSnapshot): List<UsageDisplayRow> {
        val today = snapshot.todayUsage ?: return emptyList()
        val total = snapshot.totalUsage ?: return emptyList()
        val symbol = currencySymbol(snapshot.currency)
        return listOf(
            UsageDisplayRow(
                label = "实际消费",
                today = money(today.actualCost, symbol),
                total = money(total.actualCost, symbol),
            ),
            UsageDisplayRow("输入 Tokens", tokenCount(today.inputTokens), tokenCount(total.inputTokens)),
            UsageDisplayRow("输出 Tokens", tokenCount(today.outputTokens), tokenCount(total.outputTokens)),
            UsageDisplayRow("请求数", count(today.requests), count(total.requests)),
            UsageDisplayRow("总 Tokens", tokenCount(today.totalTokens), tokenCount(total.totalTokens)),
        )
    }

    fun remainingPercentage(window: QuotaWindow): String {
        val used = window.usedPercentage?.coerceIn(BigDecimal.ZERO, BigDecimal(100)) ?: return "-"
        val remaining = BigDecimal(100) - used
        return remaining.stripTrailingZeros().toPlainString() + "%"
    }

    fun resetCountdown(resetsAt: Instant?, now: Instant): String {
        if (resetsAt == null) return "-"
        val minutes = Duration.between(now, resetsAt).toMinutes()
        if (minutes <= 0) return "即将重置"
        val days = minutes / MINUTES_PER_DAY
        val hours = minutes % MINUTES_PER_DAY / MINUTES_PER_HOUR
        val remainingMinutes = minutes % MINUTES_PER_HOUR
        return when {
            days > 0 -> "$days 天 $hours 小时后"
            hours > 0 -> "$hours 小时 $remainingMinutes 分钟后"
            else -> "$remainingMinutes 分钟后"
        }
    }

    fun quotaWindowRows(snapshot: QuotaSnapshot, zone: ZoneId): List<QuotaWindowDisplayRow> =
        snapshot.quotaWindows.map { window ->
            QuotaWindowDisplayRow(
                label = window.label,
                used = window.usedPercentage
                    ?.stripTrailingZeros()
                    ?.toPlainString()
                    ?.plus("%")
                    ?: "-",
                resetsAt = window.resetsAt?.let { resetTimeFormatter.withZone(zone).format(it) } ?: "-",
            )
        }

    private fun money(value: BigDecimal?, symbol: String): String =
        value?.let { formatAmount(symbol, it) } ?: "-"

    private fun tokenCount(value: Long?): String {
        val amount = value ?: return "-"
        val absolute = Math.abs(amount)
        return when {
            absolute < 1_000 -> amount.toString()
            absolute < 1_000_000 -> compactTokenCount(amount, 1_000, "K")
            absolute < 1_000_000_000 -> compactTokenCount(amount, 1_000_000, "M")
            else -> compactTokenCount(amount, 1_000_000_000, "B")
        }
    }

    private fun compactTokenCount(value: Long, divisor: Long, unit: String): String =
        String.format(Locale.ROOT, "%.1f", value.toDouble() / divisor)
            .removeSuffix(".0") + unit

    private fun count(value: Long?): String =
        value?.let { String.format(Locale.ROOT, "%,d", it) } ?: "-"
}

private const val MINUTES_PER_HOUR = 60L
private const val MINUTES_PER_DAY = 24 * MINUTES_PER_HOUR

data class QuotaWindowDisplayRow(
    val label: String,
    val used: String,
    val resetsAt: String,
)

data class UsageDisplayRow(
    val label: String,
    val today: String,
    val total: String,
)
