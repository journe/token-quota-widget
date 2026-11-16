package com.tokenquota.widget.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import com.tokenquota.widget.domain.CustomJsonMapping
import com.tokenquota.widget.domain.ProviderConfig

enum class ProviderTemplate {
    DEEP_SEEK,
    ONE_TOKEN,
    ZAI_CODING_PLAN,
    CPA_TOKEN_USAGE,
    CUSTOM;

    val label: String
        get() = when (this) {
            DEEP_SEEK -> "DeepSeek"
            ONE_TOKEN -> "onetoken"
            ZAI_CODING_PLAN -> "z.ai Coding Plan"
            CPA_TOKEN_USAGE -> "CPA 用量"
            CUSTOM -> "自定义"
        }
}

data class AddProviderFormState(
    val template: ProviderTemplate = ProviderTemplate.CUSTOM,
    val id: String = "",
    val name: String = "",
    val baseUrl: String = "",
    val endpoint: String = "",
    val apiKey: String = "",
    val remainingPath: String = "",
) {
    val isComplete: Boolean
        get() = when (template) {
            ProviderTemplate.DEEP_SEEK, ProviderTemplate.ONE_TOKEN, ProviderTemplate.ZAI_CODING_PLAN, ProviderTemplate.CPA_TOKEN_USAGE ->
                listOf(name, apiKey).all(String::isNotBlank)
            ProviderTemplate.CUSTOM -> listOf(name, baseUrl, endpoint, apiKey, remainingPath)
                .all(String::isNotBlank)
        }

    fun withTemplate(template: ProviderTemplate): AddProviderFormState =
        when (template) {
            ProviderTemplate.DEEP_SEEK -> copy(
                template = template,
                baseUrl = DEEP_SEEK_BASE_URL,
                endpoint = DEEP_SEEK_ENDPOINT,
                remainingPath = DEEP_SEEK_REMAINING_PATH,
            )
            ProviderTemplate.ONE_TOKEN -> copy(
                template = template,
                baseUrl = ONE_TOKEN_BASE_URL,
                endpoint = ONE_TOKEN_ENDPOINT,
            )
            ProviderTemplate.ZAI_CODING_PLAN -> copy(
                template = template,
                baseUrl = ZAI_CODING_PLAN_BASE_URL,
                endpoint = ZAI_CODING_PLAN_ENDPOINT,
            )
            ProviderTemplate.CPA_TOKEN_USAGE -> copy(
                template = template,
                baseUrl = CPA_BASE_URL,
                endpoint = CPA_DEEP_SEEK_ENDPOINT,
            )
            ProviderTemplate.CUSTOM -> copy(template = template)
        }

    fun toProvider(): ProviderConfig =
        ProviderConfig(
            id = id,
            name = name.trim(),
            type = when (template) {
                ProviderTemplate.ONE_TOKEN -> "onetoken"
                ProviderTemplate.ZAI_CODING_PLAN -> "zai-coding-plan"
                ProviderTemplate.CPA_TOKEN_USAGE -> "cpa-token-usage"
                ProviderTemplate.DEEP_SEEK, ProviderTemplate.CUSTOM -> "custom-json"
            },
            baseUrl = when (template) {
                ProviderTemplate.DEEP_SEEK -> DEEP_SEEK_BASE_URL
                ProviderTemplate.ONE_TOKEN -> ONE_TOKEN_BASE_URL
                ProviderTemplate.ZAI_CODING_PLAN -> ZAI_CODING_PLAN_BASE_URL
                ProviderTemplate.CPA_TOKEN_USAGE -> CPA_BASE_URL
                ProviderTemplate.CUSTOM -> baseUrl.trim()
            },
            endpoint = when (template) {
                ProviderTemplate.DEEP_SEEK -> DEEP_SEEK_ENDPOINT
                ProviderTemplate.ONE_TOKEN -> ONE_TOKEN_ENDPOINT
                ProviderTemplate.ZAI_CODING_PLAN -> ZAI_CODING_PLAN_ENDPOINT
                ProviderTemplate.CPA_TOKEN_USAGE -> CPA_DEEP_SEEK_ENDPOINT
                ProviderTemplate.CUSTOM -> endpoint.trim()
            },
            apiKey = apiKey.trim(),
            mapping = when (template) {
                ProviderTemplate.DEEP_SEEK -> CustomJsonMapping(
                    remainingPath = DEEP_SEEK_REMAINING_PATH,
                    currencyPath = DEEP_SEEK_CURRENCY_PATH,
                )
                ProviderTemplate.ZAI_CODING_PLAN, ProviderTemplate.ONE_TOKEN, ProviderTemplate.CPA_TOKEN_USAGE -> CustomJsonMapping()
                ProviderTemplate.CUSTOM -> CustomJsonMapping(remainingPath = remainingPath.trim())
            },
        )

    companion object {
        private const val DEEP_SEEK_BASE_URL = "https://api.deepseek.com"
        private const val DEEP_SEEK_ENDPOINT = "/user/balance"
        private const val DEEP_SEEK_REMAINING_PATH = "balance_infos.0.total_balance"
        private const val DEEP_SEEK_CURRENCY_PATH = "balance_infos.0.currency"
        private const val ONE_TOKEN_BASE_URL = "https://proxy.onetoken.uk"
        private const val ONE_TOKEN_ENDPOINT = "/v1/usage"
        private const val ZAI_CODING_PLAN_BASE_URL = "https://open.bigmodel.cn/api/coding/paas/v4"
        private const val ZAI_CODING_PLAN_ENDPOINT = "/api/monitor/usage/quota/limit"
        private const val CPA_BASE_URL = "http://127.0.0.1:8317"
        private const val CPA_DEEP_SEEK_ENDPOINT =
            "/v0/management/plugins/cap-token-usage-tracker/stats?source=https%3A%2F%2Fapi.deepseek.com"

        fun fromProvider(provider: ProviderConfig): AddProviderFormState {
            val template = when {
                provider.type == "onetoken" && provider.baseUrl == ONE_TOKEN_BASE_URL -> ProviderTemplate.ONE_TOKEN
                provider.type == "zai-coding-plan" && provider.baseUrl == ZAI_CODING_PLAN_BASE_URL ->
                    ProviderTemplate.ZAI_CODING_PLAN
                provider.type == "cpa-token-usage" && provider.baseUrl == CPA_BASE_URL ->
                    ProviderTemplate.CPA_TOKEN_USAGE
                provider.baseUrl == DEEP_SEEK_BASE_URL &&
                    provider.endpoint == DEEP_SEEK_ENDPOINT &&
                    provider.mapping.remainingPath == DEEP_SEEK_REMAINING_PATH -> ProviderTemplate.DEEP_SEEK
                else -> ProviderTemplate.CUSTOM
            }
            return AddProviderFormState(
                template = template,
                id = provider.id,
                name = provider.name,
                baseUrl = provider.baseUrl,
                endpoint = provider.endpoint,
                apiKey = provider.apiKey,
                remainingPath = provider.mapping.remainingPath.orEmpty(),
            )
        }
    }
}

@Composable
fun AddProviderDialog(
    visible: Boolean,
    onSave: (ProviderConfig) -> Boolean,
    onDismiss: () -> Unit,
    initialProvider: ProviderConfig? = null,
) {
    if (!visible) return

    var form by remember(initialProvider) {
        mutableStateOf(initialProvider?.let(AddProviderFormState::fromProvider) ?: AddProviderFormState())
    }
    var errorMessage by remember(initialProvider) { mutableStateOf<String?>(null) }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = {
            Text(text = if (initialProvider == null) "添加供应商配置" else "修改供应商配置")
        },
        text = {
            Column(
                modifier = Modifier
                    .heightIn(max = 340.dp)
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                TemplateSelector(
                    selectedTemplate = form.template,
                    onSelect = { form = form.withTemplate(it) },
                )
                FormField(label = "名称", value = form.name) { form = form.copy(name = it) }
                FormField(label = "API Key", value = form.apiKey, hideValue = true) { form = form.copy(apiKey = it) }
                if (form.template == ProviderTemplate.CUSTOM) {
                    FormField(label = "Base URL", value = form.baseUrl) { form = form.copy(baseUrl = it) }
                    FormField(label = "接口路径", value = form.endpoint) { form = form.copy(endpoint = it) }
                    FormField(label = "剩余额度字段路径", value = form.remainingPath) { form = form.copy(remainingPath = it) }
                }
                errorMessage?.let { message ->
                    Text(
                        text = message,
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        },
        confirmButton = {
            Button(
                onClick = {
                    if (!form.isComplete) {
                        errorMessage = "请填写全部必填字段"
                        return@Button
                    }
                    if (onSave(form.toProvider())) {
                        onDismiss()
                    } else {
                        errorMessage = "保存失败：配置文件不可写"
                    }
                },
                enabled = form.isComplete,
            ) {
                Text(text = "保存")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(text = "取消")
            }
        },
    )
}

@Composable
private fun TemplateSelector(
    selectedTemplate: ProviderTemplate,
    onSelect: (ProviderTemplate) -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = "配置模板")
        ProviderTemplateChip(
            text = ProviderTemplate.DEEP_SEEK.label,
            selected = selectedTemplate == ProviderTemplate.DEEP_SEEK,
            onClick = { onSelect(ProviderTemplate.DEEP_SEEK) },
        )
        ProviderTemplateChip(
            text = ProviderTemplate.ONE_TOKEN.label,
            selected = selectedTemplate == ProviderTemplate.ONE_TOKEN,
            onClick = { onSelect(ProviderTemplate.ONE_TOKEN) },
        )
        ProviderTemplateChip(
            text = ProviderTemplate.ZAI_CODING_PLAN.label,
            selected = selectedTemplate == ProviderTemplate.ZAI_CODING_PLAN,
            onClick = { onSelect(ProviderTemplate.ZAI_CODING_PLAN) },
        )
        ProviderTemplateChip(
            text = ProviderTemplate.CUSTOM.label,
            selected = selectedTemplate == ProviderTemplate.CUSTOM,
            onClick = { onSelect(ProviderTemplate.CUSTOM) },
        )
    }
}

@Composable
private fun FormField(
    label: String,
    value: String,
    hideValue: Boolean = false,
    onValueChange: (String) -> Unit,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(text = label) },
        singleLine = true,
        visualTransformation = if (hideValue) PasswordVisualTransformation() else VisualTransformation.None,
        modifier = Modifier.fillMaxWidth(),
    )
}
