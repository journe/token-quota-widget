# DeepSeek 数据源

DeepSeek 卡片支持两种数据口径：

1. **默认口径：API Key 余额**
   - 请求 `GET https://api.deepseek.com/user/balance`
   - 使用 `Authorization: Bearer <API Key>`
   - 只返回账户余额，不返回 Token 用量或消费明细。
2. **平台口径：平台 User Token 用量**
   - API Key 与平台 User Token 至少填写一项；只填写平台 User Token 也可以保存并查询平台用量。
   - 平台用量接口成功时，优先展示今日和近 30 天的 Token、消费金额与请求数。
   - 填写 API Key 时，余额仍通过 API Key 获取；平台用量成功但余额失败时，卡片仍显示平台用量。
   - 同时填写 API Key 时，平台接口失败会自动回退到余额口径，并在卡片上显示“已回退”和具体原因。
   - 只填写平台 User Token 时，私有接口失败会在卡片上直接显示明确错误，提示重新登录获取令牌或补充 API Key。

## 平台用量接口

> 完整请求、响应字段、错误码与复用示例见 [DeepSeek 平台私有用量接口](./deepseek-private-usage-api.md)。

平台用量来自 DeepSeek 网页控制台使用的私有接口：

```text
GET https://platform.deepseek.com/api/v0/usage/by_api_key/amount
GET https://platform.deepseek.com/api/v0/usage/by_api_key/cost
```

请求参数：

- `start`：起始 Unix 时间戳（秒）。
- `end`：结束 Unix 时间戳（秒）。
- `tz`：时区偏移秒数，本项目固定为 `28800`（东八区）。

请求头：

```text
Authorization: Bearer <平台 User Token>
Accept: application/json
x-client-platform: web
```

本项目按“今日 + 近 30 天”统计：起始为东八区 29 天前零点，结束为明日零点；同时保留完整 30 个日桶，用于卡片的 1d / 7d / 30d 图表。

## User Token 获取方式

推荐使用配置弹窗中的“登录并自动获取令牌”：

1. 打开 DeepSeek 供应商配置，点击“登录并自动获取令牌”。
2. 应用会打开内置登录窗口并加载 `https://platform.deepseek.com/usage`。
3. 在内置窗口完成登录后，应用自动读取该页面 `localStorage` 中的 `userToken`。
4. 读取成功后登录窗口自动关闭，令牌回填到配置弹窗；点击“保存”后才会写入本机配置文件。

内置登录窗口是独立的远程 WebView 窗口，不授予 Tauri IPC 权限；令牌只通过应用内事件回传主窗口，不写入日志。

也可以手动填写：

1. 登录 `https://platform.deepseek.com`。
2. 打开浏览器开发者工具。
3. 在 Application / Storage → Local Storage → `https://platform.deepseek.com` 中找到 `userToken`。
4. 复制其值，填入供应商配置的“平台 User Token（选填）”。

如果内置窗口无法完成登录（例如平台限制嵌入式 WebView 或第三方登录），请使用手动方式；同时填写 API Key 时，平台接口失败仍会自动回退到余额口径。

`userToken` 是网页登录会话凭证，不是 API Key。它可能过期，也可能随平台改版失效；失效时若已填写 API Key 会回退到余额口径，否则卡片直接显示认证失败。

## 统计口径

- 输入 Tokens：`PROMPT_CACHE_HIT_TOKEN` + `PROMPT_CACHE_MISS_TOKEN`。
- 输出 Tokens：`RESPONSE_TOKEN`。
- 总 Tokens：输入与输出之和。
- 请求数：`REQUEST`。
- 消费金额：`by_api_key/cost` 返回的当日/近 30 天金额；每日金额与每日 Token 一同聚合成图表序列。接口没有单独的“累计消费金额”字段，累计值由所选币种下所有日桶的 `cost` 求和得到。
- 币种：优先使用有消费的人民币账单，其次美元账单；没有金额数据时使用余额币种。

## 卡片差异

使用平台用量数据时：

- 卡片带有“平台”标签和强调色背景。
- 主体金额仍优先显示 API Key 查询到的余额；余额不可用时显示近 30 天 Token 总量。
- 用量区使用玻璃质感柱状图，可在 1d / 7d / 30d 之间切换：1d 显示今日输入 / 输出对比柱，7d / 30d 显示每日堆叠柱。
- 图表顶部显示当前区间总 Token 与消费金额，图例显示输入 / 输出合计；悬停单日柱可查看当日输入、输出、总 Token 与消费。
- 私有接口失败但回退到余额时，卡片显示“已回退”徽标和具体原因；仅配置令牌且请求失败时，主体金额位置直接显示错误信息。

## 安全与限制

- 真实 API Key 和平台 User Token 只保存在本机配置文件中，不进入前端视图、日志或测试输出。
- 平台用量接口属于网页控制台私有接口，未对外承诺，可能无预告变更。
- 平台令牌与 API Key 不通用，API Key 无权调用用量接口。
- 本功能不替代官方账单；如需对账，请以 DeepSeek 平台导出的账单数据为准。
