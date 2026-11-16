# CPA Token Usage 接口契约
> 适配器：`com.tokenquota.widget.data.providers.CpaTokenUsageProvider`
>
> 配置模板：`CPA 用量`
>
> 插件：CLIProxyAPI / EasyCLIProxyAPI 的 `cap-token-usage-tracker`
> 插件：CLIProxyAPI / EasyCLIProxyAPI 的 `cap-token-usage-tracker`

## 用途

展示经过本机 CLIProxyAPI 代理的 DeepSeek 请求用量。该接口统计的是本地插件记录，不代表 DeepSeek 账户余额；账户余额仍需使用 DeepSeek 官方 `/user/balance` 接口。

## 基础配置

```text
Base URL: http://127.0.0.1:8317
Endpoint: /v0/management/plugins/cap-token-usage-tracker/stats?source=https%3A%2F%2Fapi.deepseek.com
认证字段: Management Key
```

适配器使用 `X-Management-Key` 请求头传递配置中的 `apiKey`。不要把 Management Key 写入仓库或文档。

`source` 参数来自插件统计维度。EasyCLIProxyAPI 接入 DeepSeek 时，当前稳定维度为上游服务地址：

```text
https://api.deepseek.com
```

如果后续 CPA 插件调整来源维度，可以修改 endpoint 中的 `source` 查询参数；适配器会保留已有查询参数并追加时间范围。

## 请求

适配器每次刷新执行两次 GET 请求。

### 今日用量

```http
GET /v0/management/plugins/cap-token-usage-tracker/stats?source=https%3A%2F%2Fapi.deepseek.com
    &range=custom&start=<ISO-8601>&end=<ISO-8601>
X-Management-Key: <MANAGEMENT_KEY>
```

`start` 为 Asia/Shanghai 当日零点，`end` 为当前时间，两者均转换为 UTC 后以 ISO-8601 格式传输。

### 保留期累计用量

```http
GET /v0/management/plugins/cap-token-usage-tracker/stats?source=https%3A%2F%2Fapi.deepseek.com&range=retention
X-Management-Key: <MANAGEMENT_KEY>
```

`retention` 表示插件当前保留的全部历史数据。插件安装前的历史不会被导入。

## 响应

插件返回 `summary` 聚合对象，关键字段如下：

```json
{
  "generated_at": "2026-11-16T02:00:00Z",
  "summary": {
    "requests": 4,
    "input_tokens": 2000,
    "output_tokens": 500,
    "cache_read_tokens": 600,
    "cache_creation_tokens": 80,
    "total_tokens": 2500
  }
}
```

### 字段映射

| 插件字段 | 领域字段 | 说明 |
| --- | --- | --- |
| `generated_at` | `updatedAt` | 统计生成时间 |
| `summary.total_tokens` | `usedAmount`、`totalUsage.totalTokens` | 卡片标题展示为已用 Token |
| `summary.input_tokens` | `todayUsage` / `totalUsage` | 今日与累计输入 Token |
| `summary.output_tokens` | `todayUsage` / `totalUsage` | 今日与累计输出 Token |
| `summary.cache_read_tokens` | `todayUsage` / `totalUsage` | 缓存读取 Token |
| `summary.cache_creation_tokens` | `todayUsage` / `totalUsage` | 缓存写入 Token |
| `summary.requests` | `todayUsage` / `totalUsage` | 请求次数 |

## 错误契约

| HTTP 状态 | 展示结果 |
| --- | --- |
| 401 / 403 | `认证失败，请检查管理密钥` |
| 其他非 2xx | `网络请求失败` |
| 响应缺少 `summary` | `CPA 用量响应无法解析` |

## 安全注意

- 使用 Management API 路径，而不是无需管理密钥的 `/v0/resource/...` 路径。
- EasyCLIProxyAPI 必须保持仅监听 `127.0.0.1`，除非有额外网络访问控制。
- 插件历史从安装后开始积累，`retention` 的范围由插件配置决定。
