# Token 额度面板 Compose Desktop 设计

## 背景与目标

用户在 Windows 上同时使用多个 token 供应商或中转站，需要一个常驻桌面的小组件，集中查看剩余额度、已用额度、费用和接口异常。项目已经确定采用 Compose Desktop，而不是继续评估 WPF、Electron 或本地 Web 面板。

目标是先做一个本机自用的 MVP：

- 打开一个小型桌面窗口，显示所有已配置供应商的最新额度。
- 支持手动刷新和定时自动刷新。
- 每个供应商独立展示成功、加载中、失败三种状态。
- API Key 只保存在当前 Windows 用户目录中，不上传、不写入仓库。
- 后续可以打包为 Windows MSI，并隐藏到系统托盘。

## 使用者

使用者是本机开发者本人，没有登录、多用户、云端同步和后台服务的需求。界面上最重要的信息是“还剩多少、什么时候更新、失败原因”。

## MVP 范围

### 必须包含

- Compose Desktop 主窗口。
- 供应商配置列表。
- 每个供应商的额度卡片。
- 手动刷新按钮。
- 默认 5 分钟自动刷新，间隔可在配置中修改。
- 刷新时间与失败信息展示。
- 本地 JSON 配置文件。
- 可重复添加的供应商适配器接口。
- 单元测试覆盖配置读取、状态归并和适配器解析。

### 暂不包含

- 登录系统。
- 云端同步。
- 数据库。
- API Key 加密存储，MVP 只限制文件权限；后续可用 Windows DPAPI。
- 发票、订单和调用明细分页。
- 开机自启，等托盘形态稳定后再加。
- 所有中转站的通用自动识别。不同站点接口差异大，必须逐个适配。

## 方案选择

| 方案 | 结论 | 原因 |
| --- | --- | --- |
| Compose Desktop | 采用 | 用户已有 Compose 开发经验，跨平台 UI，可打包桌面应用 |
| WPF | 不采用 | Windows 原生且轻量，但本机缺少 .NET SDK，需补环境 |
| Electron | 不采用 | 包体和内存占用偏大，小组件场景不合适 |
| 本地 Web 面板 | 不采用 | 需要浏览器和本地服务，用户更希望客户端形态 |
| 官方 Windows Widgets | 不采用 | 开发、分发和系统版本限制多，不适合快速 MVP |

## 界面草图

主窗口默认尺寸为 340 × 420 像素，后续切换为无边框置顶模式。

```text
┌──────────────────────────────────────┐
│ Token 额度面板         上次 10:32 [刷新] │
├──────────────────────────────────────┤
│ OpenAI                               │
│ 剩余 $12.40 / $20.00                 │
│ 已用 $7.60 · 有效期 2026-12-31         │
├──────────────────────────────────────┤
│ DeepSeek                             │
│ 剩余 ¥38.20                          │
│ 已用 ¥61.80 · 更新 10:31              │
├──────────────────────────────────────┤
│ 中转站 A                             │
│ 剩余 32% · 已用 68%                   │
├──────────────────────────────────────┤
│ 中转站 B                             │
│ 请求失败：401 Unauthorized            │
└──────────────────────────────────────┘
```

窗口行为分为两个阶段：

1. MVP 阶段：普通小窗口，可关闭、可刷新，优先保证数据链路正确。
2. 体验阶段：无边框、可拖动、可置顶、关闭时隐藏到系统托盘。

## 数据流

```text
providers.json
    ↓
ConfigStore 读取配置
    ↓
QuotaRefreshService 按配置并发调用适配器
    ↓
各 ProviderAdapter 通过 Ktor 请求供应商接口
    ↓
统一转换为 QuotaSnapshot
    ↓
WidgetStateFlow
    ↓
Compose Desktop UI 渲染
```

网络请求不得直接写在 Composable 中。UI 通过状态流观察数据，刷新动作只触发仓库方法。

## 配置文件

配置路径优先使用：

```text
%APPDATA%\TokenQuotaWidget\config.json
```

开发调试时支持通过系统属性或启动参数指定备用路径，便于测试。

配置结构：

```json
{
  "refreshIntervalMinutes": 5,
  "providers": [
    {
      "id": "openai-main",
      "name": "OpenAI",
      "type": "custom-json",
      "baseUrl": "https://api.example.com",
      "endpoint": "/v1/dashboard/billing/subscription",
      "apiKey": "sk-local-only",
      "enabled": true
    }
  ]
}
```

约定：

- `id` 用于关联配置和快照，必须稳定且唯一。
- `name` 仅用于展示。
- `type` 决定使用哪个适配器。
- `enabled` 为 `false` 时仍保留配置，但不请求接口。
- API Key 不写入项目仓库、日志或测试快照。

## 通用 JSON 映射

`custom-json` 类型额外依赖 `CustomJsonMapping`。映射路径使用点号语法，例如 `data.hard_limit_usd`。未配置的路径返回空值，不为 null 伪造 0。

```kotlin
data class CustomJsonMapping(
    val remainingPath: String? = null,
    val usedPath: String? = null,
    val totalPath: String? = null,
    val currencyPath: String? = null,
    val expiresAtPath: String? = null,
)
```

## 适配器设计

```kotlin
interface QuotaProvider {
    suspend fun fetch(config: ProviderConfig): QuotaSnapshot
}
```

每个适配器只负责：

1. 读取 `ProviderConfig`。
2. 调用一个供应商接口。
3. 将响应转换为 `QuotaSnapshot`。
4. 捕获网络、认证、解析错误并转为 `ERROR` 状态。

适配器不得保存全局可变状态。HTTP 客户端通过构造函数注入，便于测试时替换为 Ktor `MockEngine`。

已知供应商接口文档尚未提供，因此第一轮实现必须包含 `CustomJsonProvider` 和测试用 `FakeQuotaProvider`。等用户给出具体供应商或中转站接口后，再逐个增加适配器，不在同一次改动里猜测接口格式。

## 状态与并发

- 使用 Kotlin coroutines 并发请求启用的供应商。
- 单个供应商失败不影响其他供应商。
- 请求结果按配置顺序展示，不因并发完成顺序跳动。
- 同时只允许一轮刷新；重复点击刷新应忽略或返回当前进行中的任务。
- 自动刷新使用可取消的循环任务，窗口退出时必须取消。

## 错误处理

错误分为三类：

| 场景 | 展示 | 记录 |
| --- | --- | --- |
| 网络超时或 DNS 失败 | “网络请求失败” | 保留异常类型和 provider id |
| HTTP 401/403 | “认证失败，请检查 API Key” | 不记录 API Key |
| 响应格式不符合预期 | “接口响应无法解析” | 记录缺失字段名，不记录完整响应 |

日志默认输出到应用数据目录，禁止输出请求头中的 Authorization 值。

## 安全要求

- API Key 仅保存在用户级配置文件。
- 日志和异常信息必须脱敏。
- 不把真实 Key 写入测试代码、文档或 Git 提交。
- 后续增强项：使用 Windows DPAPI 加密 API Key。

## 项目结构

```text
app/src/main/kotlin/com/tokenquota/widget/
    Main.kt                 # 桌面窗口入口
    domain/
        Model.kt            # 配置、快照、状态模型
        QuotaProvider.kt    # 适配器接口
    data/
        ConfigStore.kt      # JSON 配置读写
        QuotaRepository.kt  # 刷新服务与状态流
        providers/
            CustomJsonProvider.kt
    ui/
        WidgetScreen.kt     # 主界面
        QuotaCard.kt        # 供应商卡片

app/src/test/kotlin/com/tokenquota/widget/
    data/
        ConfigStoreTest.kt
        QuotaRepositoryTest.kt
        providers/
            CustomJsonProviderTest.kt
```

约束：

- Kotlin 文件不超过 400 行。
- 每层目录尽量不超过 8 个文件。
- UI 文件不包含网络请求和 JSON 解析。
- 适配器之间不互相依赖。
- 领域模型不依赖 Compose。

## 打包

使用 Compose Desktop Gradle 插件：

- 开发运行：`.\gradlew.bat run`
- 测试：`.\gradlew.bat test`
- 构建：`.\gradlew.bat build`
- Windows 安装包：`.\gradlew.bat packageMsi`

MVP 先保证开发运行和测试，MSI 打包在功能稳定后验证。

## 验收标准

1. `.\gradlew.bat test` 通过。
2. `.\gradlew.bat run` 能打开桌面窗口。
3. 修改配置文件后重启应用，供应商列表正确。
4. 手动刷新会并发请求所有启用供应商。
5. 单个供应商失败时其他卡片仍显示成功状态。
6. API Key 不出现在控制台、日志和测试输出中。
7. 配置读取、快照转换、状态归并和错误路径都有单元测试。
