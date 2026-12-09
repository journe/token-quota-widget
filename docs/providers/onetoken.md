# onetoken 供应商接口说明

> 整理日期：2026-11-15  
> 适配器：`com.tokenquota.widget.data.providers.OneTokenProvider`  
> 供应商类型：`onetoken`

## 背景

`https://proxy.onetoken.uk/key-usage` 是 OneToken 提供的浏览器查询页。该页面本身不是数据接口，只负责接收 API Key 并调用后端用量接口。桌面小组件不加载该页面，直接调用后端接口。

## 接口

```http
GET https://proxy.onetoken.uk/v1/usage?days=30&timezone=Asia%2FShanghai
Authorization: Bearer <API_KEY>
```

### 查询参数

| 参数 | 示例 | 说明 |
| --- | --- | --- |
| `days` | `30` | 日用量和模型统计的聚合天数。当前适配器固定为 30 天。 |
| `timezone` | `Asia/Shanghai` | 日用量分组使用的时区。当前适配器固定为 `Asia/Shanghai`。 |
| `start_date` | ISO-8601 时间 | 浏览器页会按所选时间范围附带该参数。当前适配器未发送。 |
| `end_date` | ISO-8601 时间 | 浏览器页会按所选时间范围附带该参数。当前适配器未发送。 |

> 说明：浏览器页还会根据用户选择附加 `start_date` 与 `end_date`。当前适配器主要展示账户剩余额度，因此先依赖 `days` 与 `timezone` 查询；如果后续要在界面展示日用量或模型统计，应补充这两个参数。

## 响应模式

接口会根据 Key 的计费方式返回不同结构。适配器按以下优先级解析。

### 1. 配额模式

当 `mode` 为 `quota_limited` 时，额度位于 `quota` 对象：

```json
{
  "mode": "quota_limited",
  "status": "active",
  "isValid": true,
  "quota": {
    "limit": 100,
    "used": 25.5,
    "remaining": 74.5
  },
  "usage": {
    "total": {
      "actual_cost": 25.5
    }
  }
}
```

映射关系：

| 接口字段 | `QuotaSnapshot` 字段 | 说明 |
| --- | --- | --- |
| `quota.remaining` | `remainingAmount` | 剩余额度 |
| `quota.used` | `usedAmount` | 已用额度 |
| `quota.limit` | `totalAmount` | 总额度 |
| 固定值 `CNY` | `currency` | 站点实际余额计算单位为人民币；接口返回的 `unit: "USD"` 不可信 |
| 当前时间 | `updatedAt` | 本地收到响应的时间 |

### 2. 钱包余额模式

当 Key 没有配额限制而使用钱包余额时，剩余额度位于顶层 `remaining`：

```json
{
  "mode": "wallet",
  "remaining": 18.25,
  "usage": {
    "total": {
      "actual_cost": 81.75
    }
  }
}
```

映射关系：

| 接口字段 | `QuotaSnapshot` 字段 | 说明 |
| --- | --- | --- |
| `remaining` | `remainingAmount` | 钱包剩余余额 |
| `usage.total.actual_cost` | `usedAmount` | 查询范围内的实际消费 |
| 固定值 `CNY` | `currency` | 站点实际余额计算单位为人民币；接口返回的 `unit: "USD"` 不可信 |

此模式没有总额度，因此 `totalAmount` 保持为空，界面只显示剩余余额。

## Token 用量字段

适配器会完整解析 `usage.today` 与 `usage.total`，在卡片中展示今日与累计消费；同时解析顶层 `daily_usage` 数组，用与 CPA 卡片一致的玻璃质感柱状图展示每日 Token 用量。

| 字段 | 展示名 | 说明 |
| --- | --- | --- |
| `actual_cost` | 实际消费 | 接口返回的人民币金额，不做汇率换算；界面格式化为两位小数 |
| `input_tokens` | 输入 Tokens | 输入 token 数 |
| `output_tokens` | 输出 Tokens | 输出 token 数 |
| `requests` | 请求数 | 请求次数 |
| `total_tokens` | 总 Tokens | 输入、输出与缓存统计的总量 |

Tokens 数值使用 `K/M/B` 紧凑格式展示，例如 `1.3K`、`23.5M`、`16B`；请求数保留千分位。
`cache_creation_tokens`、`cache_read_tokens` 与 `cost` 会随响应一起解析；柱状图把 `total_tokens - input_tokens - output_tokens` 的部分合并为“缓存”段展示。

示例：

```json
{
  "today": {
    "actual_cost": 2.27091959,
    "cache_creation_tokens": 0,
    "cache_read_tokens": 77715200,
    "cost": 11.354598,
    "input_tokens": 8364942,
    "output_tokens": 358838,
    "requests": 358,
    "total_tokens": 86438980
  },
  "total": {
    "actual_cost": 5.94258664,
    "cache_creation_tokens": 0,
    "cache_read_tokens": 172890761,
    "cost": 29.71293252,
    "input_tokens": 16245958,
    "output_tokens": 1136669,
    "requests": 1097,
    "total_tokens": 190273388
  }
}
```

### 每日用量图表

`daily_usage` 为按日数组，每项至少包含 `date`、`input_tokens`、`output_tokens`、`total_tokens` 与 `actual_cost`：

```json
{
  "date": "2026-11-29",
  "requests": 3,
  "input_tokens": 75,
  "output_tokens": 321,
  "cache_read_tokens": 0,
  "cache_write_tokens": 0,
  "total_tokens": 396,
  "cost": 0.0010396,
  "actual_cost": 0.0002823
}
```

卡片图表按 `date` 展示每日输入、输出与缓存 Tokens，并可在 `7d / 30d / 全部` 之间切换；所选周期会按供应商分别记忆。`actual_cost` 作为每日消费写入历史，离线启动时仍可恢复图表。首次启动若历史中只有余额快照、没有每日明细，卡片会保留余额与今日/累计摘要，并提示刷新后显示每日用量。

其他返回字段：

- `usage.average_duration_ms`：平均耗时，当前未展示。
- `model_stats`：模型分组统计，当前未展示。

## 配置格式

`ProviderConfig.type` 必须为 `onetoken`：

```json
{
  "id": "proxy-onetoken-uk-abcd",
  "name": "onetoken",
  "type": "onetoken",
  "baseUrl": "https://proxy.onetoken.uk",
  "endpoint": "/v1/usage",
  "apiKey": "<API_KEY>",
  "enabled": true,
  "mapping": {}
}
```

应用内使用 `onetoken` 模板时会自动填充：

- `baseUrl`: `https://proxy.onetoken.uk`
- `endpoint`: `/v1/usage`
- 用户仅需输入名称和 API Key。

## 错误处理

| 场景 | HTTP 状态 | 应用展示 |
| --- | --- | --- |
| 缺少或无效 API Key | `401` / `403` | `认证失败，请检查 API Key` |
| 其他非成功状态 | 非 2xx | `网络请求失败` |
| 未找到可用剩余额度 | 2xx | `接口响应无法解析` |
| 网络或序列化异常 | 任意 | `网络请求失败` |

认证失败示例：

```json
{
  "code": "API_KEY_REQUIRED",
  "message": "API key is required in Authorization header (Bearer scheme), x-api-key header, or x-goog-api-key header"
}
```

## 安全与测试

- API Key 只写入本地 `config.json`，不写入日志、测试输出或仓库文档。
- 单元测试使用 `MockEngine` 和本地虚构 Key，不访问真实账户。
- 文档中的 `<API_KEY>` 仅表示占位符。
