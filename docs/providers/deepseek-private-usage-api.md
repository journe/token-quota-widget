# DeepSeek 平台私有用量接口

本文档整理 DeepSeek 网页控制台使用的私有用量接口，供本项目的其他分支或后续实现复用。

> 这些接口不是 DeepSeek 对外承诺的公开 API，而是网页控制台内部接口。接口地址、字段和错误码都可能随平台改版变化；本文档基于 2026-12-01 的实测响应整理。

## 适用范围

- 读取账户在指定时间范围内的 Token 用量。
- 读取账户在指定时间范围内的消费金额。
- 不能替代 `https://api.deepseek.com/user/balance`：余额仍应通过 API Key 查询。
- 建议在桌面端或服务端调用，不要在普通网页前端直接调用。

## 认证

### userToken 来源

登录 `https://platform.deepseek.com` 后，网页会把平台会话令牌保存在浏览器本地存储的 `userToken` 键中。

实测该值有两种形态：

```text
纯字符串：
eyJ...

包装对象：
{"value":"eyJ...","__version":"0"}
```

读取规则：

1. 优先读取 `localStorage.userToken`，没有时再读取 `sessionStorage.userToken`。
2. 如果值是 JSON 字符串，先解析一层。
3. 如果解析结果是对象，只取其中类型为字符串的 `value`、`token` 或 `userToken` 字段。
4. 如果 `value` 是 `null`、空字符串、`null`/`undefined` 文本，或对象里没有字符串令牌，视为未登录。
5. 不要保存 `{"value":null,"__version":"0"}` 这类包装对象，它不是令牌。
6. 允许用户粘贴带 `Bearer ` 前缀的值，使用时去掉前缀。

`userToken` 是网页登录会话凭证，不是 API Key；API Key 无权调用这些私有接口。

### 请求头

最小可用请求头：

```http
Authorization: Bearer <userToken>
Accept: application/json
x-client-platform: web
```

实测未强制要求 `User-Agent`、`Referer` 或 `Origin`。如果从浏览器页面发起跨域请求，可能受 CORS 限制，因此建议由后端或桌面客户端发起。

## 通用请求

### 接口地址

```text
GET https://platform.deepseek.com/api/v0/usage/by_api_key/amount
GET https://platform.deepseek.com/api/v0/usage/by_api_key/cost
```

### 查询参数

| 参数 | 类型 | 必填 | 说明 |
|---|---|---|---|
| `start` | Unix 秒 | 是 | 统计起始时间，包含该时间对应的桶 |
| `end` | Unix 秒 | 是 | 统计结束时间，不包含该时间；最后一个桶为 `end - bucket` |
| `tz` | 秒 | 建议 | 时区偏移秒数。东八区使用 `28800` |

推荐时间窗口：

- 今日：东八区当天 00:00 到明天 00:00。
- 近 30 天：东八区 29 天前 00:00 到明天 00:00。
- `bucket` 返回 `86400`，表示按天分桶。
- 30 天窗口会返回 30 个日桶；`start` 对应第一个桶，`end` 为最后一个桶之后的时间。

时间戳示例（东八区 2026-11-02 00:00 至 2026-12-02 00:00）：

```text
start=1793548800
end=1796140800
tz=28800
```

### 响应信封

两条接口使用相同的外层结构：

```json
{
  "code": 0,
  "msg": "",
  "data": {
    "biz_code": 0,
    "biz_msg": "",
    "biz_data": {}
  }
}
```

判断成功时必须同时检查：

- `code == 0`
- `data` 不为 `null`
- `data.biz_code == 0`
- `data.biz_data` 为目标结构

不能只看 HTTP 状态码。实测令牌无效时 HTTP 仍为 `200`，但响应体为：

```json
{
  "code": 40003,
  "msg": "Authorization Failed (invalid token)",
  "data": null
}
```

## amount：Token 用量

### 响应结构

```json
{
  "code": 0,
  "msg": "",
  "data": {
    "biz_code": 0,
    "biz_msg": "",
    "biz_data": {
      "start": 1793548800,
      "end": 1796140800,
      "bucket": 86400,
      "models": ["deepseek-chat"],
      "series": [
        {
          "api_key": {
            "tracking_id": "00000000-0000-0000-0000-000000000000",
            "name": "示例密钥",
            "sensitive_id": "",
            "valid": true,
            "key_type": "<key-type>"
          },
          "model": "deepseek-chat",
          "buckets": [
            {
              "time": 1793548800,
              "usage": {
                "RESPONSE_TOKEN": 25,
                "REQUEST": 2,
                "PROMPT_CACHE_HIT_TOKEN": 100,
                "PROMPT_CACHE_MISS_TOKEN": 50
              }
            }
          ]
        }
      ],
      "functions": [],
      "function_series": []
    }
  }
}
```

### 字段说明

| 字段 | 类型 | 说明 |
|---|---|---|
| `biz_data.start` | number | 服务端实际使用的起始 Unix 秒 |
| `biz_data.end` | number | 服务端实际使用的结束 Unix 秒，排他 |
| `biz_data.bucket` | number | 分桶秒数，日桶为 `86400` |
| `biz_data.models` | string[] | 本次返回涉及的模型 |
| `biz_data.series` | object[] | 按 API Key × 模型分组的用量序列 |
| `series[].api_key` | object | API Key 元信息 |
| `series[].api_key.tracking_id` | string | 平台内部的 API Key 跟踪 ID，可用于分组 |
| `series[].api_key.name` | string | API Key 名称 |
| `series[].api_key.sensitive_id` | string | 敏感 ID；实测可能为空，不应依赖 |
| `series[].api_key.valid` | boolean | API Key 是否有效 |
| `series[].api_key.key_type` | string | API Key 类型 |
| `series[].model` | string | 模型名 |
| `series[].buckets` | object[] | 该 API Key/模型下的日桶 |
| `buckets[].time` | number | 桶起始 Unix 秒 |
| `buckets[].usage` | object | 该桶的用量字段 |
| `biz_data.functions` | string[] | 函数/MCP 名称列表，可能为空 |
| `biz_data.function_series` | object[] | 函数/MCP 用量序列，可能为空 |

### usage 字段

当前实测出现的键：

| 键 | 含义 |
|---|---|
| `PROMPT_CACHE_HIT_TOKEN` | 命中缓存的输入 Token |
| `PROMPT_CACHE_MISS_TOKEN` | 未命中缓存的输入 Token |
| `RESPONSE_TOKEN` | 输出 Token |
| `REQUEST` | 请求次数 |

值可能是 JSON 数字，也可能是数字字符串；实现时应同时兼容两种类型。

`function_series` 中可能出现 `FUNCTION_CALL`，它属于函数/MCP 调用统计，不应并入普通 Token 总量。

### 聚合规则

对 `biz_data.series` 中的所有序列、所有桶求和：

```text
输入 Token = PROMPT_CACHE_HIT_TOKEN + PROMPT_CACHE_MISS_TOKEN
输出 Token = RESPONSE_TOKEN
总 Token   = 输入 Token + 输出 Token
请求数     = REQUEST
```

今日统计：

```text
todayStart <= bucket.time < end
```

近 30 天统计：

- 直接汇总接口返回的全部桶。
- 不要只取第一个 `series`；多 API Key 或多模型会返回多条序列。

## cost：消费金额

### 响应结构

```json
{
  "code": 0,
  "msg": "",
  "data": {
    "biz_code": 0,
    "biz_msg": "",
    "biz_data": {
      "start": 1793548800,
      "end": 1796140800,
      "bucket": 86400,
      "models": ["deepseek-chat"],
      "functions": [],
      "data": [
        {
          "currency": "CNY",
          "series": [
            {
              "api_key": {
                "tracking_id": "00000000-0000-0000-0000-000000000000",
                "name": "示例密钥",
                "sensitive_id": "",
                "valid": true,
                "key_type": "<key-type>"
              },
              "model": "deepseek-chat",
              "buckets": [
                {
                  "time": 1793548800,
                  "cost": "0.12"
                }
              ]
            }
          ],
          "function_series": []
        }
      ]
    }
  }
}
```

### 字段说明

| 字段 | 类型 | 说明 |
|---|---|---|
| `biz_data.data` | object[] | 按币种分组的金额数据 |
| `data[].currency` | string | 币种；实测出现过 `CNY`，实现兼容 `USD` 等其他币种 |
| `data[].series` | object[] | 该币种下按 API Key × 模型分组的金额序列 |
| `series[].buckets` | object[] | 金额日桶 |
| `buckets[].time` | number | 桶起始 Unix 秒 |
| `buckets[].cost` | string/number | 金额，实测为字符串，按浮点数解析 |

### 币种选择

一个响应可能同时包含多个币种。本项目按以下优先级选择展示币种：

1. 有消费的 `CNY` 块。
2. 有消费的 `USD` 块。
3. 第一个有消费的币种块。
4. 第一个币种块。

“有消费”指该币种下至少有一个桶的 `cost > 0`。

### 聚合规则

```text
今日消费 = 所选币种下 todayStart <= time < end 的 cost 之和
近 30 天消费 = 所选币种下全部桶的 cost 之和
```

不要跨币种直接相加；不同币种金额不能合并成一个数字。接口只返回按日分桶的 `cost`，没有单独的“累计消费金额”字段；累计消费由所选币种下全部日桶求和，并在图表中按当前选择的时间范围展示。

## 请求示例

```bash
curl -sS \
  "https://platform.deepseek.com/api/v0/usage/by_api_key/amount?start=1793548800&end=1796140800&tz=28800" \
  -H "Authorization: Bearer $DEEPSEEK_USER_TOKEN" \
  -H "Accept: application/json" \
  -H "x-client-platform: web"
```

```bash
curl -sS \
  "https://platform.deepseek.com/api/v0/usage/by_api_key/cost?start=1793548800&end=1796140800&tz=28800" \
  -H "Authorization: Bearer $DEEPSEEK_USER_TOKEN" \
  -H "Accept: application/json" \
  -H "x-client-platform: web"
```

## 复用建议

### TypeScript 类型

```ts
type Numeric = number | string;

interface DeepSeekEnvelope<T> {
  code: Numeric;
  msg?: string;
  data: {
    biz_code: Numeric;
    biz_msg?: string;
    biz_data: T;
  } | null;
}

interface ApiKeyInfo {
  tracking_id: string;
  name: string;
  sensitive_id?: string;
  valid: boolean;
  key_type: string;
}

interface AmountBucket {
  time: number;
  usage: Record<string, Numeric>;
}

interface CostBucket {
  time: number;
  cost: Numeric;
}

interface AmountData {
  start: number;
  end: number;
  bucket: number;
  models: string[];
  series: Array<{
    api_key: ApiKeyInfo;
    model: string;
    buckets: AmountBucket[];
  }>;
}

interface CostData {
  start: number;
  end: number;
  bucket: number;
  models: string[];
  data: Array<{
    currency: string;
    series: Array<{
      api_key: ApiKeyInfo;
      model: string;
      buckets: CostBucket[];
    }>;
  }>;
}
```

### 解析注意事项

- `usage` 的值和 `cost` 都按“数字或数字字符串”处理。
- `series` 是多条序列，必须全部遍历。
- `api_key.sensitive_id` 可能为空，不要用它做唯一键；需要分组时优先用 `tracking_id`。
- `end` 是排他时间，判断今日时使用 `time >= todayStart && time < end`。
- 认证失败时 HTTP 仍可能是 `200`，必须检查响应体 `code` 和 `data.biz_code`。
- 令牌无效时不要继续展示旧的私有用量数据；配置了 API Key 时回退到余额并提示重新登录，仅配置令牌时直接显示认证失败。

## 本项目实现位置

- 私有接口请求、时间窗口、响应解析和回退逻辑：`rust/crates/core/src/provider/deepseek.rs`
- 平台用量与每日序列聚合：`rust/crates/core/src/provider/deepseek/usage.rs`
- 平台用量测试：`rust/crates/core/src/provider/deepseek_tests.rs`
- 内置登录窗口与 userToken 提取：`rust/tauri/src-tauri/src/desktop/deepseek_login.rs`
- 配置保存校验：`rust/tauri/src-tauri/src/service/draft.rs`

## 安全与限制

- `userToken` 是网页登录会话凭证，不要写入日志、截图、测试输出或提交到仓库。
- 只把令牌保存在本机配置文件中；前端只应暴露 `hasUserToken` 之类的布尔值。
- 令牌可能过期，平台也可能主动失效；收到 `40003` 时应提示用户重新登录。
- 私有接口没有公开的稳定性承诺，字段、路径和错误码可能变化。
- 不要高频轮询；建议跟随应用刷新间隔，并缓存最近一次成功结果。
- 本接口不能用于查询其他账户，也不能替代官方账单；对账请使用平台导出的账单数据。
