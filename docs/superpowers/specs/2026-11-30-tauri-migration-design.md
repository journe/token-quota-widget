# Tauri 2 + Svelte 5 迁移设计

- 日期：2026-11-30
- 状态：待批准
- 范围：Windows + macOS 双平台桌面端
- 关联现状：`rust/` 下 Rust + egui 版本 `0.4.0`

## 1. 背景与目标

现有 Rust + egui 版本已经解决了 Windows 安装体积问题，但只有 Windows 实现，也没有托盘常驻能力。用户希望同一款额度面板能在 Windows 和 macOS 上使用，并以菜单栏/托盘常驻的方式工作。

本次迁移的目标：

1. 用 Tauri 2 承载 Windows 与 macOS 两端的应用壳、窗口、托盘和打包。
2. 用 Svelte 5 + Vite + TypeScript 重写界面，复刻现有 egui 版的视觉与交互。
3. 复用现有 Rust 业务核心：配置、额度模型、供应商适配器、编辑与排序逻辑。
4. 长期保留 egui 版作为 Windows 轻量实现，两套 UI 共享同一个 Rust 核心和同一份配置。
5. Windows 保持现有配置路径与使用习惯；macOS 首版面向自用/内测，不做签名和公证。

## 2. 已确认决策

- 目标平台：Windows + macOS。
- 托盘/菜单栏是必需能力。
- macOS 形态：仅菜单栏常驻，隐藏 Dock 图标。
- macOS 首版生成未签名 `.app` / `.dmg`，不做 Developer ID 签名、公证和 App Store 上架。
- 前端技术栈：Svelte 5 + Vite + TypeScript。
- 长期保留两套 UI，egui 版不删除。
- 用户具备 macOS 构建机，可实测 WKWebView、托盘和打包。

## 3. 非目标与反目标

非目标：

- 首版不做无边框自绘标题栏、开机自启、多语言、自动更新。
- 首版不做 App Store 分发、签名与公证。
- 不把网络请求、文件读写或 JSON 解析放进 WebView 前端。
- 不重写供应商适配器与额度解析逻辑。

反目标（即使能运行也算失败）：

- API Key 出现在前端内存、DOM、日志或测试输出中。
- Windows 已有配置文件需要手动迁移才能继续使用。
- Tauri 版缺失托盘、关闭隐藏或单实例能力。
- 为了接入 Tauri 而破坏 egui 版现有测试与打包。

## 4. 现状与复用边界

现有 `rust/src` 的分层：

- `config`：`WidgetConfig`、`ProviderConfig`、校验、配置路径与读写。
- `domain`：`QuotaSnapshot`、额度窗口、展示格式化。
- `provider`：`HttpClient`、仓库、四类供应商适配器。
- `editor`：供应商草稿、模板、增删改排序、配置落盘。
- `model`：`AppState`、`ProviderCard` 等纯数据视图模型，不含 egui 类型。
- `app`、`ui`、`main.rs`：egui 专用状态机、界面与入口。

可直接复用的部分：`config`、`domain`、`provider`、`editor`、`model`。这些模块不依赖 egui，可以同时被 egui 壳和 Tauri 壳引用。

只属于 egui 壳的部分：`app`、`ui`、`main.rs`。迁移时不改写它们的行为，只调整 crate 路径。

现有测试基线：66 项单元测试 + 2 项集成测试。迁移过程中该基线必须保持通过。

## 5. 备选方案与选择

### 方案 A：单 Cargo 包 + Tauri path 依赖

保持 `rust/` 现有 package 不变，`rust/tauri/src-tauri` 通过 path 依赖 `token-quota-rust`。

- 优点：改动最小，现有测试与打包脚本几乎不动。
- 缺点：Tauri 构建仍会编译 eframe/egui 依赖树，编译时间增加；UI 壳与核心的边界只靠约定，长期容易混在一起。

### 方案 B：Cargo workspace 拆分为 core / egui / tauri（采用）

把现有代码拆成三个 crate：

- `token-quota-core`：业务核心，无 UI 依赖。
- `token-quota-egui`：现有 egui 壳，保留 Windows 轻量版。
- `token-quota-tauri`：Tauri 壳，依赖 core。

- 优点：两套 UI 长期共存时边界清晰；Tauri 构建不编译 egui；core 可独立测试。
- 缺点：需要移动文件、替换 crate 名、更新打包脚本，首轮回归风险略高。

选择方案 B。用户明确要求长期保留两套 UI，清晰的核心边界比一次性少改几个文件更重要。迁移按“先拆 workspace 并保持全绿，再搭 Tauri”的顺序进行，降低风险。

## 6. 目标架构

### 6.1 目录结构

```text
rust/
├── Cargo.toml                 # workspace 根
├── crates/
│   ├── core/                  # token-quota-core
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── config.rs
│   │       ├── domain/
│   │       ├── editor/
│   │       ├── model.rs
│   │       └── provider/
│   └── egui-app/              # token-quota-egui
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── app.rs
│           ├── app/
│           └── ui/
├── tauri/
│   ├── package.json
│   ├── vite.config.ts
│   ├── tsconfig.json
│   ├── index.html
│   ├── src/                   # Svelte 5
│   └── src-tauri/
│       ├── Cargo.toml
│       ├── build.rs
│       ├── tauri.conf.json
│       ├── capabilities/
│       ├── icons/
│       └── src/
└── targets/                   # 现有 assets / installer 等，按需调整
```

`assets/`、`installer/`、`tools/` 继续供 egui 壳使用；Tauri 图标从同一源图生成，避免维护两套图。

### 6.2 依赖方向

```text
token-quota-core  ←  token-quota-egui
        ↑
token-quota-tauri
```

- core 不依赖 egui、eframe、Tauri。
- egui 壳依赖 core 和 eframe。
- Tauri 壳依赖 core 和 Tauri 2。
- 两个壳之间不互相依赖。

### 6.3 workspace 配置

`rust/Cargo.toml` 增加 workspace：

```toml
[workspace]
members = ["crates/core", "crates/egui-app", "tauri/src-tauri"]
default-members = ["crates/core", "crates/egui-app"]
resolver = "2"
```

`default-members` 不包含 Tauri，保证现有 `cargo test` 仍然快速、无需 WebView 构建环境；需要全量验证时使用 `cargo test --workspace`。

egui 壳的可执行文件名继续使用 `token-quota-rust`，避免既有安装脚本、快捷方式和产物命名全部变化。Tauri 壳产物使用 `TokenQuotaWidget`。

## 7. 状态与数据契约

### 7.1 前端可见视图

```text
AppViewDto
  cards: CardDto[]
  refreshing: boolean
  lastUpdated: string | null
  usingDemoData: boolean
  configPath: string
  configError: string | null
  notice: string | null
  refreshIntervalMinutes: number

CardDto
  providerId, name, subtitle, amount, updated
  status: "success" | "loading" | "error"
  badge, remainingPercent
  quotaWindowRows: { label, used, resetsAt }[]
  usageRows: { label, today, total }[]

ProviderViewDto
  id, name, type, baseUrl, endpoint, enabled
  hasApiKey: boolean
  mapping: CustomJsonMapping

ProviderDraftDto
  id: string | null
  name, type, baseUrl, endpoint, enabled
  apiKey: string | null
  mapping: CustomJsonMapping

TemplateDto
  key, label, type, baseUrl, endpoint, mapping
```

DTO 在 Tauri 壳内定义并实现 `serde::Serialize`。core 的 `ProviderConfig` 不直接返回给前端，因为其中包含 API Key。

### 7.2 API Key 脱敏与编辑

- `ProviderViewDto` 只暴露 `hasApiKey`，不返回密钥内容。
- 编辑已有供应商时，前端 API Key 输入框默认为空，并提示“留空表示保持原密钥”。
- 保存草稿时，若 `apiKey` 为空或 `None`，后端沿用该 id 对应的旧密钥；若为新增供应商且密钥为空，则返回校验错误。
- 前端日志、错误信息、事件载荷都不得包含密钥。
- 真实密钥只存在于 core 内存、Rust 侧命令参数和本机配置文件中。

### 7.3 配置路径

解析顺序：

1. 环境变量 `TOKENQUOTA_CONFIG`，用于调试和测试覆盖。
2. 平台默认路径：
   - Windows：`%APPDATA%\TokenQuotaWidget\config.json`
   - macOS：`~/Library/Application Support/TokenQuotaWidget/config.json`
   - 其他 Unix：`$XDG_CONFIG_HOME/token-quota-widget/config.json`，无 XDG 时用 `~/.config/token-quota-widget/config.json`

Windows 路径保持不变，无需迁移。macOS 首版没有历史版本，不存在迁移问题。配置 JSON 格式保持 camelCase，与 egui 版完全互通。

两个应用同时运行时会写同一份配置，采用“最后写入生效”，首版不做跨进程实时同步；文档中提示不要同时编辑配置。

## 8. Tauri 后端设计

### 8.1 服务与状态

Tauri 壳内维护一个 `QuotaService`：

- `config_path: PathBuf`
- `config: RwLock<WidgetConfig>`
- `snapshots: RwLock<Vec<QuotaSnapshot>>`
- `refreshing: AtomicBool`
- `last_refresh: Mutex<Instant>`

职责：

- 启动时加载配置；配置不存在时使用空配置，不阻止应用启动。
- 保存配置后更新内存状态，并触发一次刷新。
- 提供增删改、排序、刷新间隔修改。
- 调用 core 的 `QuotaRepository::refresh_all`，把结果转成 DTO。
- 刷新完成后发出 Tauri 事件，供前端和托盘共享。

刷新使用 `tauri::async_runtime::spawn_blocking` 包装同步的 `refresh_all`，避免阻塞命令线程。`refreshing` 使用 compare-and-swap 防重入。

自动刷新由后端后台任务负责：每 30 秒检查一次 `last_refresh` 与配置间隔，达到间隔且当前没有刷新时启动刷新。配置变化后无需重建任务，下一轮检查自然生效。

### 8.2 Commands

| Command | 参数 | 返回 | 说明 |
| --- | --- | --- | --- |
| `get_app_view` | 无 | `AppViewDto` | 首次加载与窗口重新显示时拉取 |
| `refresh_now` | 无 | `{ started: boolean }` | 立即刷新，完成走事件 |
| `add_provider` | `ProviderDraftDto` | `AppViewDto` | 新增并保存 |
| `update_provider` | `ProviderDraftDto` | `AppViewDto` | 修改并保存，空密钥沿用旧值 |
| `delete_provider` | `{ id }` | `AppViewDto` | 删除并保存 |
| `reorder_provider` | `{ from, to }` | `AppViewDto` | 保存排序 |
| `set_refresh_interval` | `{ minutes }` | `AppViewDto` | 校验 1–60 分钟 |
| `open_config_folder` | 无 | `void` | 打开配置目录 |
| `get_provider_templates` | 无 | `TemplateDto[]` | 编辑器模板下拉 |
| `get_app_info` | 无 | `{ version, configPath }` | 关于信息 |

命令层保持薄：解析参数、调用 service、转换错误为 `Result<T, String>`。业务校验尽量复用 core 的 `WidgetConfig::validate`、`upsert_provider`、`move_provider`。

### 8.3 Events

- `quota://refresh-started`：无载荷或 `{ startedAt }`，前端进入加载态。
- `quota://refreshed`：`AppViewDto`，刷新成功后更新界面。
- `quota://config-changed`：`AppViewDto`，增删改排序后广播，保证托盘触发的操作也能同步到已打开窗口。
- `quota://notice`：`{ message }`，保存失败等非致命提示。

事件名称使用 `quota://` 前缀，避免与插件事件冲突。前端只监听这些事件，不轮询后端。

### 8.4 托盘触发的刷新

托盘“立即刷新”直接调用 service，不经过 WebView。刷新完成后发出 `quota://refreshed`；窗口隐藏时事件仍会被前端接收并更新状态，窗口再次显示时无需重新拉取。

## 9. 窗口、托盘与平台行为

### 9.1 通用窗口行为

- 主窗口尺寸 420 × 760，最小 360 × 520，可调整大小。
- 首版保留系统标题栏，不做无边框自绘。
- 关闭按钮拦截为隐藏窗口，不退出进程。
- 托盘菜单“退出”才真正结束进程。
- 启动时显示主窗口；用户关闭后保持托盘/菜单栏常驻。

### 9.2 Windows

- 托盘图标使用 `app.ico` 或 32px PNG。
- 左键单击托盘：显示/隐藏主窗口。
- 右键：弹出菜单（显示/隐藏、立即刷新、打开配置目录、退出）。
- 关闭窗口隐藏到托盘，任务栏图标随之消失。
- 单实例：第二次启动时聚焦并显示已有窗口。

### 9.3 macOS

- 使用 `ActivationPolicy::Accessory` 隐藏 Dock 图标，仅保留菜单栏图标。
- 菜单栏图标使用单色 template image，适配浅色/深色菜单栏。
- 左键或右键点击菜单栏图标：弹出菜单，遵循菜单栏应用惯例。
- 窗口关闭后隐藏，不退出；菜单“退出”结束进程。
- 首次启动仍显示窗口，方便完成配置。

### 9.4 单实例

使用 `tauri-plugin-single-instance`，并在 builder 中第一个注册。第二次启动时：

1. 显示主窗口。
2. 取消最小化。
3. 聚焦窗口。

macOS 上通过 `ActivationPolicy` 显示窗口时，必要时临时切换为 `Regular` 再切回 `Accessory` 的方案不作为首版要求；首版直接 `show` + `set_focus`，实测不满足再补。

## 10. 前端设计（Svelte 5）

### 10.1 目录

```text
tauri/src/
├── main.ts
├── App.svelte
├── lib/
│   ├── api.ts          # invoke 封装
│   ├── events.ts       # listen 封装
│   ├── types.ts        # DTO 类型
│   └── view.svelte.ts  # 应用状态
├── components/
│   ├── Header.svelte
│   ├── ProviderCard.svelte
│   ├── QuotaRows.svelte
│   ├── EditorDialog.svelte
│   ├── DeleteDialog.svelte
│   └── EmptyState.svelte
└── styles/
    ├── tokens.css
    └── app.css
```

### 10.2 状态与交互

- 使用 Svelte 5 runes：`$state` 保存 `AppViewDto`，`$derived` 计算空状态、刷新按钮禁用等。
- 启动时调用 `get_app_view`，再注册事件监听。
- 刷新按钮调用 `refresh_now`，收到 `refresh-started` 后进入加载态。
- 增删改排序命令直接返回最新视图，同时监听 `config-changed` 兜底。
- 拖拽排序使用原生 HTML5 `draggable` 与 `dragstart/dragover/drop`，不引入拖拽库；失败时重新拉取视图回滚。
- 删除使用应用内确认对话框，不复用系统确认框。

### 10.3 视觉复刻

- 深色背景、卡片圆角、额度进度条、状态徽章与现有 egui 版一致。
- 颜色、间距、圆角提取到 `tokens.css`，组件不写死色值。
- 字体使用 CSS 系统字体栈：`system-ui, "Microsoft YaHei", "PingFang SC", "Noto Sans CJK SC", sans-serif`，不打包字体文件。
- 中文文本、金额格式、更新时间格式与 core 的展示函数保持一致；格式化仍在 Rust 侧完成，前端只渲染字符串。

### 10.4 无障碍与键盘

- 对话框打开时聚焦首个输入框，Esc 关闭，Tab 在对话框内循环。
- 图标按钮提供 `aria-label`。
- 拖拽提供键盘替代：卡片菜单中的上移/下移。

## 11. 安全与权限

- CSP：`default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'`。
- 不启用 `shell`、`fs`、`http` 等 Tauri 插件权限。
- capabilities 只保留核心窗口与事件所需的最小集合。
- 前端不接触 API Key、不解析配置文件、不发网络请求。
- 错误信息不拼接请求头或密钥；测试使用固定假密钥，不使用真实密钥。
- 配置目录打开由 Rust 侧实现，前端只发命令。

## 12. 打包与发布

### 12.1 Windows

- Tauri bundle target：NSIS。
- 安装模式：当前用户安装，避免管理员权限。
- NSIS 语言：简体中文。
- WebView2：`downloadBootstrapper` + 静默安装，兼容缺少 WebView2 的 Windows 10。
- 产物命名：`TokenQuotaWidget_<version>_x64-setup.exe`。
- egui 版继续产出 `token-quota-rust-<version>-setup.exe`，两者可并存安装。

### 12.2 macOS

- 产物：`.app` 与 `.dmg`。
- 构建架构：优先 `universal-apple-darwin`，同时覆盖 Apple Silicon 与 Intel；若通用构建时间过长，首版可先产出本机架构。
- 未签名、未公证。首次打开需右键“打开”，或执行：

```bash
xattr -dr com.apple.quarantine "/Applications/Token 额度面板.app"
```

- 不启用 App Sandbox；配置文件写入用户目录。
- 菜单栏图标使用 template image。

### 12.3 体积预算

| 产物 | 目标上限 | 说明 |
| --- | --- | --- |
| Windows exe | 8 MB | 不含系统 WebView2 |
| Windows NSIS 安装包 | 6 MB | 含 WebView2 bootstrapper 时允许上浮 |
| macOS `.app` | 20 MB | universal 二进制 |
| macOS `.dmg` | 10 MB | 压缩后 |

实测值记录到 `docs/tauri.md`，与 egui 版（exe 约 5.27 MiB、ZIP 约 2.74 MiB、安装包约 4.17 MiB）并列对比。

## 13. 测试计划

### 13.1 自动化

- core：现有 66 项单元测试 + 2 项集成测试保持通过。
- core 新增：平台配置路径解析、模板默认值暴露、密钥保留纯函数测试。
- Tauri 后端：DTO 脱敏、空密钥沿用、排序、刷新间隔校验的单元测试；不启动完整 Tauri runtime。
- 前端：`npm run check`（svelte-check）与 `npm run build` 必须通过；可选 Vitest 覆盖 `api.ts` 和视图状态。
- Rust 全量：`cargo test --workspace`。

### 13.2 手工验收矩阵

Windows 10/11：

- 首次启动、配置不存在、配置文件损坏。
- 托盘显示/隐藏、关闭隐藏、托盘退出。
- 单实例第二次启动聚焦。
- 手动刷新、自动刷新、刷新失败隔离。
- 添加/修改/删除/排序、空密钥保留、中文输入。
- 安装包安装、卸载、开始菜单快捷方式。
- 无 WebView2 环境下的安装引导。

macOS 14+：

- 菜单栏图标显示，Dock 无图标。
- 菜单显示/隐藏、刷新、打开配置目录、退出。
- 关闭窗口后进程常驻，菜单可恢复。
- WKWebView 中文渲染、深色模式。
- `.app` 首次打开（Gatekeeper 提示路径）。
- `.dmg` 挂载与拖入 Applications。

### 13.3 体积记录

每次发布记录：exe、安装包、`.app`、`.dmg` 大小，构建工具链版本，是否 universal。

## 14. 实施阶段与工作量

预计 4–6 个工作日，不含 macOS 构建机环境准备。

1. **workspace 拆分**：建立 core / egui-app，移动文件，替换 crate 名，跑通现有测试与 egui 打包。
2. **Tauri 脚手架**：Svelte 5 + Vite + TS，空窗口能启动，配置 CSP 与 capabilities。
3. **后端服务层**：QuotaService、DTO、commands、events、自动刷新与单元测试。
4. **窗口与托盘**：关闭隐藏、托盘菜单、单实例、macOS ActivationPolicy。
5. **前端界面**：卡片、空状态、编辑/删除对话框、拖拽排序、深色主题。
6. **打包**：Windows NSIS、macOS dmg、图标生成、版本号与产物命名。
7. **双端验收**：按矩阵手工测试，记录体积，修复差异。
8. **文档与提交**：更新 README、`docs/tauri.md`、构建说明。

每个阶段独立可回退、独立提交。阶段 1 完成后先提交一次，确保 egui 版仍可打包，再进入 Tauri。

## 15. 风险与回退

| 风险 | 影响 | 应对 |
| --- | --- | --- |
| workspace 拆分导致 egui 打包回归 | Windows 版不可用 | 阶段 1 结束立即跑 `cargo test` 与 `package.ps1`，失败则回退该提交 |
| Windows 当前为 GNU 工具链，Tauri 官方推荐 MSVC | 构建失败或运行异常 | 优先安装 VS Build Tools 使用 MSVC；若坚持 GNU，先做最小 WebView2 窗口验证 |
| macOS 未签名被 Gatekeeper 拦截 | 无法直接双击打开 | 文档提供右键打开与 `xattr` 命令；首版定位内测 |
| WebView2 缺失 | 旧 Windows 无法启动 | NSIS 使用 downloadBootstrapper 静默安装 |
| 双 UI 同时写配置 | 后写覆盖先写 | 文档提示不要同时编辑；首版不做跨进程锁 |
| 托盘图标在 macOS 深浅模式不可见 | 菜单栏图标消失 | 使用 template image，双模式实测 |
| Tauri 体积高于预期 | 违背轻量目标 | 关闭不需要的 feature，记录实测；egui 版保留作为轻量回退 |

回退策略：两套 UI 并存，Tauri 版出现阻塞问题时继续使用 egui 版；两者共享配置格式，切换成本低。

## 16. 验收清单

- [ ] core / egui / tauri 三个 crate 边界清晰，core 不依赖 UI。
- [ ] egui 版现有测试与 Windows 打包保持通过。
- [ ] Tauri 版 Windows 与 macOS 均可启动、刷新、编辑配置。
- [ ] 两端托盘/菜单栏常驻，关闭窗口不退出。
- [ ] macOS 无 Dock 图标，菜单栏图标适配深浅模式。
- [ ] 单实例第二次启动聚焦已有窗口。
- [ ] 前端任何位置都拿不到 API Key。
- [ ] Windows 配置路径与现有版本一致。
- [ ] Windows NSIS 与 macOS dmg 产物可安装/打开。
- [ ] 体积实测记录完成。

## 17. 留给实现者的决定

- Tauri 2 的具体小版本与插件版本，以当时最新稳定版为准。
- 托盘菜单是否增加“开机自启”，首版默认不做。
- 拖拽排序的视觉反馈细节。
- 是否在阶段 7 后补充 Vitest 组件测试。
- macOS 通用构建是否在首版启用，取决于构建时间实测。