# CPA Token Usage 接口契约

> 适配器：`com.tokenquota.widget.data.providers.CpaTokenUsageProvider`
>
> 配置模板：`CPA 本地用量`
>
> 插件：CLIProxyAPI / EasyCLIProxyAPI 的 `cap-token-usage-tracker`

## 用途

展示经过本机 CLIProxyAPI 代理的全部 Token 用量。适配器不按供应商或上游地址过滤，汇总插件当前记录的 DeepSeek、智谱、火山引擎以及其他本机渠道。

该接口统计的是本地 CPA 插件记录，不代表任何上游账户余额；账户余额仍需使用各供应商自己的余额接口。

## 基础配置

```text
Base URL: http://127.0.0.1:8317
Endpoint: /v0/management/plugins/cap-token-usage-tracker/stats
认证字段: Management Key
```

适配器使用 `X-Management-Key` 请求头传递配置中的 `apiKey`。不要把 Management Key 写入仓库或文档。

## 请求

适配器每次刷新执行三次 GET 请求，分别对应卡片的 7d、30d、全部三个区间。

### 近 7 天用量

```http
GET /v0/management/plugins/cap-token-usage-tracker/stats?range=7d
X-Management-Key: <MANAGEMENT_KEY>
```

### 近 30 天用量

```http
GET /v0/management/plugins/cap-token-usage-tracker/stats?range=30d
X-Management-Key: <MANAGEMENT_KEY>
```


### 保留期累计用量

```http
GET /v0/management/plugins/cap-token-usage-tracker/stats?range=retention
X-Management-Key: <MANAGEMENT_KEY>
```

`retention` 表示插件当前保留的全部历史数据。插件安装前的历史不会被导入。

## 响应

插件返回的 `summary` 是全部本机来源的聚合结果，关键字段如下：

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
| `summary.input_tokens` | `totalUsage.inputTokens` | 区间输入 Token |
| `summary.output_tokens` | `totalUsage.outputTokens` | 区间输出 Token |
| `summary.cache_read_tokens` | `totalUsage.cacheReadTokens` | 缓存读取 Token |
| `summary.cache_creation_tokens` | `totalUsage.cacheCreationTokens` | 缓存写入 Token |
| `summary.requests` | `totalUsage.requests` | 请求次数 |

### 渠道明细

插件在 `groups` 中返回按 `source`、`provider`、`model` 等维度拆分的明细。适配器按 `groups[].source` 聚合为渠道：

| 插件字段 | 领域字段 | 说明 |
| --- | --- | --- |
| `groups[].source` | `channels[].name` | 渠道标识，通常为上游地址 |
| `groups[].input_tokens` | `channels[].input` | 该渠道输入 Token 合计 |
| `groups[].output_tokens` | `channels[].output` | 该渠道输出 Token 合计 |
| `groups[].total_tokens` | `channels[].total` | 该渠道总 Token 合计 |

每个区间的 `groups` 分别独立聚合；若某个区间没有 `groups`，适配器会回退为单个“全部渠道”，使用该区间 `summary` 的总量。

### 模型时间序列

插件在 `model_series` 中返回按小时和 `model` 拆分的用量。适配器将每个区间的序列聚合为卡片柱状图的堆叠分段：

| 插件字段 | 领域字段 | 说明 |
| --- | --- | --- |
| `model_series[].hour` | `points[].label` / `points[].tooltip` | 时段（按东八区展示）；7d 每 12 小时一个柱子，30d 每 2 天一个柱子，全部按时间跨度等分 15 个柱子 |
| `model_series[].model` | `points[].models[].model` | 模型名称，同时用于图例和堆叠颜色 |
| `model_series[].input_tokens` | `points[].models[].input` | 该模型输入 Token |
| `model_series[].output_tokens` | `points[].models[].output` | 该模型输出 Token |
| `model_series[].total_tokens` | `points[].models[].total` | 该模型总 Token |

悬停柱状图时显示时段、总 Token、各模型用量以及输入/输出拆分；模型图例通过卡片右上角的 info 按钮以带锚点动画的 popover 查看。

CPA 卡片以 7d / 30d / 全部切换，并记住上次选择；主图按模型时间序列堆叠展示，不展示消费金额。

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
