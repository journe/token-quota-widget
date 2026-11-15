# Token 额度面板实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 交付一个 Compose Desktop Windows 小组件，集中展示各 token 供应商与中转站的额度、费用和错误状态。

**Architecture:** 配置由 JSON 读入领域模型，`QuotaRepository` 并发调用可替换的 `QuotaProvider` 适配器，并以状态流暴露给 Compose Desktop UI。UI 不做网络请求和 JSON 解析，新增供应商时只增加适配器。

**Tech Stack:** Kotlin 2.4.0、Compose Multiplatform Desktop 1.11.1、Gradle 9.7.0、Ktor Client、kotlinx.serialization、kotlinx-coroutines。

**Spec:** `docs/superpowers/specs/2026-11-15-token-quota-widget-design.md`

## Global Constraints

- 项目根目录：`F:\codeprojects\token-quota-widget`。
- 每个源码文件不超过 400 行，每层目录尽量不超过 8 个文件。
- UI 不依赖 Ktor、JSON 解析或文件系统。
- 领域模型不依赖 Compose。
- API Key 不写入仓库、测试、日志和文档。
- 单个供应商失败不得影响其他供应商刷新。
- 刷新结果按配置顺序展示。
- 自动刷新任务必须可取消。
- Gradle wrapper 必须保持腾讯云镜像。
- 开发验证命令统一使用 `.\gradlew.bat test` 和 `.\gradlew.bat run`。

## Review Focus

- 配置中存在重复 `id` 时是否拒绝或明确归一化。
- HTTP 401/403、超时、响应缺字段是否分别呈现明确错误。
- 并发刷新完成顺序是否会导致卡片顺序跳动。
- 刷新进行中重复点击是否会产生重复请求。
- 日志或异常输出是否泄露 Authorization 或 API Key。
- `refreshIntervalMinutes` 为 0、负数或超大值时是否有边界处理。
- JSON 数字为字符串、空值或科学计数法时解析是否稳定。

---

### Task 1: 领域模型与配置校验

**Files:**
- Create: `app/src/main/kotlin/com/tokenquota/widget/domain/Model.kt`
- Test: `app/src/test/kotlin/com/tokenquota/widget/domain/ModelTest.kt`

**Interfaces:**
- Produces: `WidgetConfig.normalized(): WidgetConfig`
- Produces: `WidgetConfig.validate(): List<String>`
- Produces: `ProviderConfig`、`QuotaSnapshot`、`QuotaLoadState`、`CustomJsonMapping`

- [x] **Step 1: 写失败测试**：`normalized clamps refresh interval and drops disabled invalid duplicate ids`，断言 `refreshIntervalMinutes = 0` 归一为 1、`720` 归一为 60，并检查重复 `id` 会进入 `validate()` 错误列表。
- [x] **Step 2: 运行确认失败**：执行 `.\gradlew.bat test --tests "com.tokenquota.widget.domain.ModelTest"`，预期编译失败且缺少 `WidgetConfig`。
- [x] **Step 3: 实现模型**：在 `Model.kt` 中定义设计文档列出的模型；`CustomJsonMapping` 至少包含 `remainingPath`、`usedPath`、`totalPath`、`currencyPath`、`expiresAtPath`。
- [x] **Step 4: 运行确认通过**：执行同一测试命令，预期全部通过。
- [x] **Step 5: 提交**：提交信息 `feat: 增加额度面板领域模型`。

---

### Task 2: JSON 配置仓库

**Files:**
- Create: `app/src/main/kotlin/com/tokenquota/widget/data/ConfigStore.kt`
- Test: `app/src/test/kotlin/com/tokenquota/widget/data/ConfigStoreTest.kt`
- Modify: `app/build.gradle.kts`
- Modify: `gradle/libs.versions.toml`

**Interfaces:**
- Consumes: Task 1 的 `WidgetConfig`
- Produces: `interface ConfigStore { fun load(): Result<WidgetConfig>; fun save(config: WidgetConfig): Result<Unit> }`
- Produces: `class JsonConfigStore(private val path: Path) : ConfigStore`

- [x] **Step 1: 添加依赖测试**：先写 `load returns default config when file missing`、`save and load round trips provider config`、`invalid json returns failure`。
- [x] **Step 2: 运行确认失败**：执行 `.\gradlew.bat test --tests "com.tokenquota.widget.data.ConfigStoreTest"`，预期缺少 `ConfigStore`。
- [x] **Step 3: 实现配置仓库**：加入 `kotlinx-serialization-json` 与 Kotlin serialization 插件；默认配置为空供应商列表和 5 分钟刷新间隔；读写使用 UTF-8；文件不存在时不自动创建。
- [x] **Step 4: 运行确认通过**：执行 `.\gradlew.bat test`，预期全部通过。
- [x] **Step 5: 提交**：提交信息 `feat: 增加本地 JSON 配置仓库`。

---

### Task 3: 并发刷新仓库

**Files:**
- Create: `app/src/main/kotlin/com/tokenquota/widget/data/QuotaRepository.kt`
- Test: `app/src/test/kotlin/com/tokenquota/widget/data/QuotaRepositoryTest.kt`
- Modify: `app/build.gradle.kts`
- Modify: `gradle/libs.versions.toml`

**Interfaces:**
- Consumes: Task 1 的 `ProviderConfig`、`QuotaSnapshot`
- Produces: `interface QuotaProvider { suspend fun fetch(config: ProviderConfig): QuotaSnapshot }`
- Produces: `class QuotaRepository(private val providers: Map<ProviderType, QuotaProvider>)`
- Produces: `suspend fun refreshAll(config: WidgetConfig): List<QuotaSnapshot>`

- [x] **Step 1: 写失败测试**：定义 `FakeQuotaProvider`；覆盖“成功与失败混合时保留配置顺序”、“disabled provider 不请求”、“未知 type 返回 ERROR”。
- [x] **Step 2: 运行确认失败**：执行 `.\gradlew.bat test --tests "com.tokenquota.widget.data.QuotaRepositoryTest"`，预期缺少仓库类型。
- [x] **Step 3: 实现刷新仓库**：启用协程并发，捕获 `Throwable` 转为 `ERROR` 快照，不得让单个异常取消其他请求。
- [x] **Step 4: 运行确认通过**：执行 `.\gradlew.bat test`，预期全部通过。
- [x] **Step 5: 提交**：提交信息 `feat: 增加并发额度刷新仓库`。

---

### Task 4: 通用 JSON 供应商适配器

**Files:**
- Create: `app/src/main/kotlin/com/tokenquota/widget/data/providers/CustomJsonProvider.kt`
- Test: `app/src/test/kotlin/com/tokenquota/widget/data/providers/CustomJsonProviderTest.kt`
- Modify: `app/build.gradle.kts`
- Modify: `gradle/libs.versions.toml`

**Interfaces:**
- Consumes: Task 3 的 `QuotaProvider`
- Produces: `class CustomJsonProvider(client: HttpClient) : QuotaProvider`

- [x] **Step 1: 写失败测试**：使用 Ktor `MockEngine` 覆盖“携带 Authorization 请求 baseUrl + endpoint”、“解析 JSON 路径为金额和货币”、“401 返回认证失败”、“缺少 remaining 字段返回解析失败”。
- [x] **Step 2: 运行确认失败**：执行 `.\gradlew.bat test --tests "com.tokenquota.widget.data.providers.CustomJsonProviderTest"`，预期缺少适配器。
- [x] **Step 3: 实现适配器**：加入 Ktor client、content negotiation 和 kotlinx serialization；JSON 路径使用点号语法，例如 `data.hard_limit_usd`；所有金额支持数字和数字字符串。
- [x] **Step 4: 运行确认通过**：执行 `.\gradlew.bat test`，预期全部通过。
- [x] **Step 5: 提交**：提交信息 `feat: 增加通用 JSON 额度适配器`。

---

### Task 5: 主界面与展示模型

**Files:**
- Create: `app/src/main/kotlin/com/tokenquota/widget/ui/QuotaDisplayText.kt`
- Create: `app/src/main/kotlin/com/tokenquota/widget/ui/WidgetScreen.kt`
- Create: `app/src/main/kotlin/com/tokenquota/widget/ui/QuotaCard.kt`
- Test: `app/src/test/kotlin/com/tokenquota/widget/ui/QuotaDisplayTextTest.kt`
- Modify: `app/src/main/kotlin/com/tokenquota/widget/Main.kt`

**Interfaces:**
- Consumes: Task 1 的 `QuotaSnapshot`
- Produces: `QuotaDisplayText.amount(snapshot: QuotaSnapshot): String`
- Produces: `QuotaDisplayText.updatedAt(snapshot: QuotaSnapshot, zone: ZoneId): String`
- Produces: `@Composable fun WidgetScreen(state: WidgetUiState, onRefresh: () -> Unit)`

- [x] **Step 1: 写失败测试**：覆盖“有总额显示剩余/总额”、“只有剩余显示剩余”、“ERROR 显示错误消息”、“时间按 Asia/Shanghai 格式化”。
- [x] **Step 2: 运行确认失败**：执行 `.\gradlew.bat test --tests "com.tokenquota.widget.ui.QuotaDisplayTextTest"`，预期缺少展示模型。
- [x] **Step 3: 实现界面**：卡片使用深色主题，包含名称、额度、刷新时间、错误状态；刷新按钮位于标题栏区域；列表可滚动。
- [x] **Step 4: 运行确认通过**：执行 `.\gradlew.bat test`，预期全部通过。
- [x] **Step 5: 提交**：提交信息 `feat: 增加额度面板主界面`。

---

### Task 6: 应用装配与自动刷新

**Files:**
- Create: `app/src/main/kotlin/com/tokenquota/widget/app/ApplicationGraph.kt`
- Modify: `app/src/main/kotlin/com/tokenquota/widget/Main.kt`
- Test: `app/src/test/kotlin/com/tokenquota/widget/app/ApplicationGraphTest.kt`

**Interfaces:**
- Consumes: Task 2 的 `ConfigStore`
- Consumes: Task 3 的 `QuotaRepository`
- Produces: `class WidgetViewModel(configStore: ConfigStore, repository: QuotaRepository)`
- Produces: `val uiState: StateFlow<WidgetUiState>`
- Produces: `fun refresh()`、`fun startAutoRefresh(scope: CoroutineScope)`、`fun dispose()`

- [ ] **Step 1: 写失败测试**：覆盖“初始加载配置并触发一次刷新”、“refreshIntervalMinutes 生效”、“dispose 取消自动刷新任务”；协时序使用虚拟时间测试。
- [ ] **Step 2: 运行确认失败**：执行 `.\gradlew.bat test --tests "com.tokenquota.widget.app.ApplicationGraphTest"`，预期缺少装配类型。
- [ ] **Step 3: 实现装配**：从 `%APPDATA%\TokenQuotaWidget\config.json` 读取配置；开发时可用 `tokenquota.config` 系统属性覆盖；刷新中忽略重复请求。
- [ ] **Step 4: 运行确认通过**：执行 `.\gradlew.bat test`，预期全部通过。
- [ ] **Step 5: 手工验证**：执行 `.\gradlew.bat run`，确认窗口打开、空配置有明确占位、退出无协程泄漏。
- [ ] **Step 6: 提交**：提交信息 `feat: 装配额度面板应用`。

---

### Task 7: 托盘与无边框体验

**Files:**
- Create: `app/src/main/resources/icon.png`
- Create: `app/src/main/kotlin/com/tokenquota/widget/app/WindowController.kt`
- Modify: `app/src/main/kotlin/com/tokenquota/widget/Main.kt`
- Test: `app/src/test/kotlin/com/tokenquota/widget/app/WindowControllerTest.kt`

**Interfaces:**
- Produces: `class WindowController`，状态包含 `isVisible`、`isAlwaysOnTop`
- Produces: `WindowController.toggleVisible()`、`WindowController.toggleAlwaysOnTop()`

- [ ] **Step 1: 写失败测试**：覆盖“关闭窗口隐藏而不退出”、“托盘切换显示状态”、“置顶状态可切换”。
- [ ] **Step 2: 运行确认失败**：执行 `.\gradlew.bat test --tests "com.tokenquota.widget.app.WindowControllerTest"`，预期缺少控制器。
- [ ] **Step 3: 实现窗口体验**：窗口设为 `undecorated = true`、`transparent = true`、`resizable = false`，增加自绘标题栏拖动区域和托盘菜单；仅退出菜单调用 `exitApplication`。
- [ ] **Step 4: 运行确认通过**：执行 `.\gradlew.bat test`，再执行 `.\gradlew.bat run` 手工验证拖动、置顶、隐藏、显示和退出。
- [ ] **Step 5: 提交**：提交信息 `feat: 增加桌面小组件窗口体验`。

---

## 完成前验证

- [ ] `.\gradlew.bat clean test`
- [ ] `.\gradlew.bat run`
- [ ] 检查 `git status`，确认没有真实 API Key 或本地配置文件被提交。
- [ ] 阅读 UI 截图或实际窗口，确认成功、加载、空配置、错误四种状态可用。
- [ ] 项目文件均不超过 400 行，目录结构仍符合设计文档。

## 交给用户的待确认信息

需要用户提供每个供应商或中转站的以下信息后，才能新增真实适配器：

1. 供应商显示名称。
2. 查询额度或费用的接口文档。
3. 请求方法、路径和认证方式。
4. 一份脱敏后的响应 JSON 示例。
5. 金额字段、货币字段、有效期字段和总额字段的含义。
