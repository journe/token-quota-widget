package com.tokenquota.widget.ui

import com.tokenquota.widget.domain.QuotaLoadState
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
}