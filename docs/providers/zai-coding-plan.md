# z.ai Coding Plan 供应商接口说明

> 整理日期：2026-11-15  
> 适配器：`com.tokenquota.widget.data.providers.ZaiCodingPlanProvider`  
> 供应商类型：`zai-coding-plan`

## 背景

用户配置的模型调用 Base URL 为：

```text
https://open.bigmodel.cn/api/coding/paas/v4
```

该地址用于 Coding Plan 的模型调用。额度与套餐查询不在该 Base URL 下，而是位于同一域名的业务监控接口。适配器会从上述 Base URL 提取 `https://open.bigmodel.cn` 作为接口 Host。

官方文档明确 Coding Plan 具有 5 小时额度与每周额度，并可在控制台“用量统计”查看；额度/套餐查询接口本身未在公开文档中列出，以下契约来自官方前端与开源实现的交叉核对，属于非正式稳定 API。

## 额度查询

```http
GET https://open.bigmodel.cn/api/monitor/usage/quota/limit
Authorization: <API_KEY>
```

国内 `open.bigmodel.cn` 的监控接口使用原始 API Key 作为 `Authorization` 值，不添加 `Bearer ` 前缀。国际站 `api.z.ai` 如后续接入，则应使用 `Authorization: Bearer <API_KEY>`。

### 响应示例

```json
{
  "code": 200,
  "data": {
    "level": "pro",
    "limits": [
      {
        "type": "TOKENS_LIMIT",
        "unit": 3,
        "percentage": 16.4,
        "nextResetTime": 1777819631597
      },
      {
        "type": "TOKENS_LIMIT",
        "unit": 6,
        "percentage": 4,
        "nextResetTime": 1778262784969
      },
      {
        "type": "TIME_LIMIT",
        "unit": 5,
        "number": 1,
        "usage": 4000,
        "currentValue": 0,
        "remaining": 4000,
        "percentage": 0,
        "nextResetTime": 1780336384978,
        "usageDetails": [
          { "modelCode": "search-prime", "usage": 0 },
          { "modelCode": "web-reader", "usage": 0 },
          { "modelCode": "zread", "usage": 0 }
        ]
      }
    ]
  }
}
```

### 字段说明

| 字段 | 说明 |
| --- | --- |
| `code` | 业务状态码，`200` 表示成功 |
| `data.level` | 套餐等级，如 `lite`、`pro`、`max` |
| `limits[].type` | `TOKENS_LIMIT`/`CREDIT_LIMIT` 表示模型额度，`TIME_LIMIT` 表示 MCP 工具额度 |
| `limits[].unit` | `3` 表示 5 小时额度，`6` 表示每周额度，`5` 表示月度工具额度 |
| `limits[].percentage` | 当前周期已用百分比 |
| `limits[].usage` | 当前周期总额度，MCP 工具额度单位为调用次数 |
| `limits[].currentValue` | 当前已用额度 |
| `limits[].remaining` | 当前剩余额度 |
| `limits[].usageDetails` | MCP 工具分项，包含 `modelCode` 与调用次数 |
| `limits[].nextResetTime` | 重置时间，Unix 毫秒时间戳 |

适配器展示 5 小时额度、每周额度和 MCP 工具额度。卡片按“剩余百分比”展示，并显示距离重置的倒计时；MCP 行额外显示 `currentValue / usage` 以及 `usageDetails` 中各工具的调用次数。主额度使用每周额度计算：`remainingAmount = 100 - weekly.percentage`。

## 套餐查询

```http
GET https://open.bigmodel.cn/api/biz/subscription/list
Authorization: <API_KEY>
```

### 响应示例

```json
{
  "code": 200,
  "data": [
    {
      "productName": "GLM Coding Plan Pro",
      "nextRenewTime": "2026-12-01 00:00:00"
    }
  ]
}
```

适配器取第一条记录的 `productName` 作为卡片套餐名；如果套餐接口暂时不可用，则回退到额度接口的 `data.level`。`nextRenewTime` 当前未展示。

## 官方套餐额度

个人套餐官方额度如下：

| 套餐 | 5 小时积分 | 每周积分 |
| --- | ---: | ---: |
| Lite | 2,000 | 10,000 |
| Pro | 12,000 | 60,000 |
| Max | 28,000 | 140,000 |

团队版每个席位的额度如下：

| 套餐 | 5 小时积分 | 每周积分 |
| --- | ---: | ---: |
| 团队标准版 | 15,000 | 66,000 |
| 团队高级版 | 35,000 | 155,000 |

额度积分不是 Token 数。官方计算方式为：

```text
模型消耗积分 =
(输入 Token × Input 系数 +
 缓存命中 Token × Cached Input 系数 +
 输出 Token × Output 系数) / 10000
```

MCP 工具消耗为调用次数乘以 Output 系数。非高峰时段模型调用按 50% 积分抵扣；高峰时段为周一至周五 14:00～18:00（UTC+8）。

## 配置格式

```json
{
  "id": "open-bigmodel-cn-abcd",
  "name": "z.ai Coding Plan",
  "type": "zai-coding-plan",
  "baseUrl": "https://open.bigmodel.cn/api/coding/paas/v4",
  "endpoint": "/api/monitor/usage/quota/limit",
  "apiKey": "<API_KEY>",
  "enabled": true,
  "mapping": {}
}
```

应用内使用 `z.ai Coding Plan` 模板时自动填充：

- `type`: `zai-coding-plan`
- `baseUrl`: `https://open.bigmodel.cn/api/coding/paas/v4`
- `endpoint`: `/api/monitor/usage/quota/limit`

用户仅需输入名称和 API Key。

## 错误处理

| 场景 | 应用展示 |
| --- | --- |
| HTTP `401/403`，或业务码 `401/1001` | `认证失败，请检查 API Key` |
| 其他 HTTP 或业务失败 | `网络请求失败` |
| 缺少 `data.limits`、5 小时或每周额度 | `接口响应无法解析` |

## 安全与测试

- API Key 只保存在本地 `config.json`，不写入日志、测试输出或仓库文档。
- 单元测试使用 `MockEngine` 和本地虚构 Key，不访问真实账户。
- 官方控制台入口：`https://www.bigmodel.cn/coding-plan/personal/usage`。
