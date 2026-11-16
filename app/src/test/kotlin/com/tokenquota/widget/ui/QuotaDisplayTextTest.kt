package com.tokenquota.widget.ui

import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaWindow
import com.tokenquota.widget.domain.UsageStatistics
import com.tokenquota.widget.domain.QuotaSnapshot
import org.junit.Assert.assertEquals
import org.junit.Test
import java.math.BigDecimal
import java.time.Instant
import java.time.ZoneId

class QuotaDisplayTextTest {
    @Test
    fun `amount shows remaining and total when total exists`() {
        val snapshot = QuotaSnapshot(
            providerId = "openai",
            state = QuotaLoadState.Success,
            remainingAmount = BigDecimal("12.4"),
            totalAmount = BigDecimal("20"),
            currency = "USD",
        )

        assertEquals("$12.40 / $20.00", QuotaDisplayText.amount(snapshot))
    }

    @Test
    fun `amount shows remaining only when total missing`() {
        val snapshot = QuotaSnapshot(
            providerId = "deepseek",
            state = QuotaLoadState.Success,
            remainingAmount = BigDecimal("38.2"),
            currency = "CNY",
        )

        assertEquals("¥38.20", QuotaDisplayText.amount(snapshot))
    }

    @Test
    fun `amount shows error message for error state`() {
        val snapshot = QuotaSnapshot(
            providerId = "relay",
            state = QuotaLoadState.Error("认证失败，请检查 API Key"),
        )

        assertEquals("认证失败，请检查 API Key", QuotaDisplayText.amount(snapshot))
    }

    @Test
    fun `updated at formats shanghai time`() {
        val snapshot = QuotaSnapshot(
            providerId = "openai",
            updatedAt = Instant.parse("2026-11-15T02:32:00Z"),
        )

        assertEquals(
            "10:32",
            QuotaDisplayText.updatedAt(snapshot, ZoneId.of("Asia/Shanghai")),
        )
    }
    @Test
    fun `usage rows show today and total metrics with cny currency`() {
        val snapshot = QuotaSnapshot(
            providerId = "onetoken",
            state = QuotaLoadState.Success,
            currency = "CNY",
            todayUsage = UsageStatistics(
                actualCost = BigDecimal("2.27091959"),
                cacheCreationTokens = 0,
                cacheReadTokens = 77_715_200,
                cost = BigDecimal("11.354598"),
                inputTokens = 8_364_942,
                outputTokens = 358_838,
                requests = 358,
                totalTokens = 86_438_980,
            ),
            totalUsage = UsageStatistics(
                actualCost = BigDecimal("5.94258664"),
                cacheCreationTokens = 0,
                cacheReadTokens = 172_890_761,
                cost = BigDecimal("29.71293252"),
                inputTokens = 16_245_958,
                outputTokens = 1_136_669,
                requests = 1_097,
                totalTokens = 190_273_388,
            ),
        )

        assertEquals(
            listOf(
                UsageDisplayRow("实际消费", "¥2.27", "¥5.94"),
                UsageDisplayRow("输入 Tokens", "8.4M", "16.2M"),
                UsageDisplayRow("输出 Tokens", "358.8K", "1.1M"),
                UsageDisplayRow("请求数", "358", "1,097"),
                UsageDisplayRow("总 Tokens", "86.4M", "190.3M"),
            ),
            QuotaDisplayText.usageRows(snapshot),
        )
    }

    @Test
    fun `token counts use compact kmb units`() {
        val snapshot = QuotaSnapshot(
            providerId = "onetoken",
            state = QuotaLoadState.Success,
            todayUsage = UsageStatistics(
                inputTokens = 1_300,
                outputTokens = 23_500_000,
                requests = 999,
                totalTokens = 16_000_000_000,
            ),
            totalUsage = UsageStatistics(
                inputTokens = 1_350,
                outputTokens = 23_540_000,
                requests = 1_097,
                totalTokens = 16_500_000_000,
            ),
        )

        val rows = QuotaDisplayText.usageRows(snapshot).associateBy { it.label }

        assertEquals("1.3K", rows.getValue("输入 Tokens").today)
        assertEquals("23.5M", rows.getValue("输出 Tokens").today)
        assertEquals("16B", rows.getValue("总 Tokens").today)
        assertEquals("1,097", rows.getValue("请求数").total)
    }

    @Test
    fun `quota windows show label used percentage and reset time`() {
        val snapshot = QuotaSnapshot(
            providerId = "zai-coding-plan",
            state = QuotaLoadState.Success,
            quotaWindows = listOf(
                QuotaWindow(
                    label = "5小时额度",
                    usedPercentage = BigDecimal("16.4"),
                    resetsAt = Instant.parse("2026-11-15T10:32:00Z"),
                ),
                QuotaWindow(
                    label = "每周额度",
                    usedPercentage = BigDecimal("4"),
                    resetsAt = Instant.parse("2026-11-16T02:00:00Z"),
                ),
            ),
        )

        assertEquals(
            listOf(
                QuotaWindowDisplayRow("5小时额度", "16.4%", "11月15日 18:32"),
                QuotaWindowDisplayRow("每周额度", "4%", "11月16日 10:00"),
            ),
            QuotaDisplayText.quotaWindowRows(snapshot, ZoneId.of("Asia/Shanghai")),
        )
    }

    @Test
    fun `zai quota remaining percentage and reset countdown match card style`() {
        val now = Instant.parse("2026-11-15T10:00:00Z")
        val fiveHour = QuotaWindow(
            label = "5小时额度",
            usedPercentage = BigDecimal("4"),
            resetsAt = Instant.parse("2026-11-15T12:32:00Z"),
        )
        val weekly = QuotaWindow(
            label = "每周额度",
            usedPercentage = BigDecimal("8"),
            resetsAt = Instant.parse("2026-11-22T01:00:00Z"),
        )

        assertEquals("96%", QuotaDisplayText.remainingPercentage(fiveHour))
        assertEquals("2 小时 32 分钟后", QuotaDisplayText.resetCountdown(fiveHour.resetsAt, now))
        assertEquals("92%", QuotaDisplayText.remainingPercentage(weekly))
        assertEquals("6 天 15 小时后", QuotaDisplayText.resetCountdown(weekly.resetsAt, now))
    }

    @Test
    fun `amount shows used tokens when balance is unavailable`() {
        val snapshot = QuotaSnapshot(
            providerId = "cpa-deepseek",
            state = QuotaLoadState.Success,
            usedAmount = BigDecimal("1234567"),
            totalUsage = UsageStatistics(totalTokens = 1_234_567),
        )

        assertEquals("已用 1.2M Tokens", QuotaDisplayText.amount(snapshot))
    }
}
