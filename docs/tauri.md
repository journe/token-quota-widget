# Tauri 双平台版

本目录记录 Token 额度面板的 Tauri 2 + Svelte 5 实现。它复用 `rust/crates/core` 的配置、供应商适配、展示模型和编辑逻辑，并保持与既有配置格式兼容。

## 当前能力

- Windows 主窗口、深色标题栏与额度卡片列表。
- Material 3 深色主题：基于 Svelte 5 + m3-svelte 7，使用紧凑密度适配 420×760 桌面挂件。
- 系统托盘、关闭窗口隐藏、托盘“显示/隐藏”“刷新”“设置”“退出”。
- 单实例：重复启动时恢复并聚焦现有窗口。
- 启动时只读取本地历史并立即展示，不请求接口；支持手动刷新、托盘“刷新”，以及托盘“设置”中的 1–60 分钟自动刷新间隔（首次触发发生在一个间隔之后）。
- 编辑、删除供应商；修改弹窗展示并允许修改 Base URL，API Key 留空会保留旧密钥。
- DeepSeek（可选平台 User Token 用量）、OneToken、z.ai Coding Plan、CPA 本地用量、自定义五类模板。
- DeepSeek 填写平台 User Token 后展示今日与近 30 天 Token、消费金额；平台卡片以 1d / 7d / 30d 切换的玻璃质感柱状图展示每日输入 / 输出 Token，并同步显示区间总 Token 与消费金额；每张卡片会记住上次选择的周期，刷新或重启后自动恢复；API Key 与令牌至少填写一项，同时填写 API Key 时私有接口失败会回退并显示原因，仅填写令牌失败时显示明确错误。
- CPA 本地用量卡片复用 DeepSeek 的玻璃质感柱状图样式，按插件 `model_series` 以 7d / 30d / 全部切换展示模型 Token 堆叠：7d 每 12 小时一个柱子、30d 每 2 天一个柱子、全部等分 15 个柱子；模型图例通过 info 按钮的锚点 popover 查看，并记住上次选择的区间，不展示消费金额。
- onetoken 卡片沿用 CPA 的用量卡外观与玻璃质感柱状图，展示余额、今日/累计消费以及每日输入、输出、缓存 Tokens；支持 7d / 30d / 全部切换并记住上次选择，解析 `daily_usage` 后离线启动也能恢复图表。
- DeepSeek 配置支持内置登录窗口自动读取平台 User Token；登录窗口为独立远程 WebView，不授予 Tauri IPC 权限。
- 拖拽排序，以及菜单中的“上移”“下移”；排序失败会重新加载回滚。
- 首页卡片采用自适应 Flow 布局：窄窗口保持单列，宽窗口自动换行，单卡最大宽度 420px；内容区滚动条仅在悬停或聚焦时显示。
- 添加与修改使用独立编辑器：添加时通过模板卡片选择类型，修改时只展示当前模板卡片并锁定模板类型；两者均为原生模态 Dialog，支持 Esc 关闭、焦点限制和行内错误提示。
- 模板配置使用卡片折叠列表：添加时默认不展开任何卡片；展开项自动置顶并铺满，其余卡片收成仅含图标的小卡并平滑下移，收起后恢复原顺序。
- 模板卡片徽章依据现有供应商动态计算：编辑项显示“已配置”，存在同类供应商显示“已有 N 个”，首次添加且无任何供应商时 DeepSeek 显示“推荐”，其余显示“未配置”。
- API Key 与平台 User Token 不进入前端视图、日志或测试输出，只保存在本机配置文件。
- macOS 使用菜单栏模式并隐藏 Dock 图标；当前配置已完成，真机验收待补做。

## 目录结构

```text
rust/
├── crates/
│   └── core/             配置、供应商适配、展示模型与编辑逻辑
└── tauri/
    ├── src/
    │   ├── components/     Material 3 业务组件
    │   │   ├── charts/     通用柱状图（无供应商与 M3 插件依赖）
    │   │   ├── deepseek/   DeepSeek 用量图表适配
    │   │   └── provider-card/
    │   │       └── bodies/ 各供应商独立卡片主体
    │   ├── lib/            状态、类型与 Tauri 调用
    │   └── styles/         M3 主题、密度与应用壳层样式
    └── src-tauri/        Tauri commands、托盘、窗口与平台配置
```

## 环境前置

Windows：

- Rust stable（实测 `rustc 1.100.0`）。
- Node.js 20+（实测 `v26.13.1`）与 npm。
- Visual Studio Build Tools，安装“使用 C++ 的桌面开发”工作负载。
- WebView2 Runtime；Windows 11 通常已内置，缺失时安装器会通过 bootstrapper 下载。
- 首次打包需要联网下载 NSIS 工具链。

macOS：

- Xcode Command Line Tools。
- Rust stable。
- Node.js 20+ 与 npm。
- Rust 双架构 target：`aarch64-apple-darwin`、`x86_64-apple-darwin`。
- 当前代码已保留 macOS 托盘、Accessory 与单实例逻辑，但尚未在 Mac 真机完成打包验收。

## 开发

```powershell
cd F:\codeprojects\token-quota-widget\rust
cargo test --workspace

cd tauri
npm ci
npm run check
npm run build
npm run tauri dev
```

开发模式默认打开 `http://localhost:1420`，由 Tauri WebView2 承载。不要直接用普通浏览器访问该地址，因为 `invoke` 命令只在 Tauri 窗口中可用。

### VSCode 启动

项目已提供 `.vscode/launch.json` 与 `.vscode/tasks.json`：

1. 用 VSCode 打开项目根目录 `F:\codeprojects\token-quota-widget`。
2. 首次启动前安装前端依赖：`cd rust\tauri; npm ci`。
3. 按 `F5`，选择 `Tauri: Dev`；或按 `Ctrl+Shift+B` 运行默认任务 `Tauri: Dev`。
4. 也可从“终端 > 运行任务”执行 `Tauri: Check` 或 `Tauri: Build (frontend)`。

`Tauri: Dev` 直接调用 `rust/tauri/node_modules/@tauri-apps/cli/tauri.js`，因此未执行 `npm ci` 时启动会失败。配置已把 `C:\Program Files\nodejs` 注入任务和调试进程的 `PATH`；如果 VSCode 是在安装 Node 之前启动的，仍建议完全退出并重新打开 VSCode，让集成终端继承最新的系统环境变量。

## UI 方案（m3-svelte）

- 组件统一从 `m3-svelte` 按需导入，图标从 `@ktibow/iconset-material-symbols` 按需导入，不依赖运行时 CDN。
- `vite.config.ts` 必须启用 `functionsMixins({ deps: ["m3-svelte"] })`。该插件负责编译 m3-svelte 的函数、mixin 和 `--translucent()`，不要移除。
- m3-svelte 的库样式必须通过 CSS `@import` 引入，不能从 `main.ts` 直接导入：`style` 导出条件只在 CSS 解析时生效。`src/styles/theme.css` 顶部保持：
  ```css
  @import "m3-svelte/etc/styles.css";
  @import "m3-svelte/etc/recommended-styles.css";
  ```
- `src/styles/theme.css` 定义深色 M3 颜色角色、字体与 `--m3-density()`。应用壳层、按钮和卡片可使用紧凑密度（`size - 0.5rem`，约 `-2`）适配 420×760 挂件；但表单输入框等 M3 标准控件不得随壳层一起压缩，必须保持 Material 3 规范尺寸。
- `src/styles/app.css` 只保留应用壳层布局、滚动条、提示、跨组件动效和必要的 m3-svelte 规范覆盖；组件内部样式写在各自 Svelte 文件中。覆盖 m3-svelte 内部节点时必须限定到具体组件结构，并写明对应的 Material 3 规范依据。
- 内容区滚轮使用 `src/lib/smooth-wheel.ts` 做逐帧平滑滚动。产品明确要求丝滑滚动，因此该动作不跟随 `prefers-reduced-motion`；影响范围仅限主内容区，验收方式为实际滚轮滚动连续、无段落式跳变。
- m3-svelte 组件根节点不接受自定义 `class`。需要布局时加 wrapper；确需覆盖内部节点时使用 `:global(.m3-container)`，不要用全局标签选择器大面积覆盖。
- `npm run check` 可能对 `@apply` 报 `Unknown at rule @apply` 静态告警，这是 svelte-check 不认识函数式 CSS 的限制。以 `npm run build` 成功、且产物中不残留 `@apply` 或 `--m3-density` 为准。

### 图标与 Morphicons

- 动态图标使用 `morphicons` 的 Svelte 绑定，依赖在 `rust/tauri/package.json` 中声明（当前 `^2.0.2`），`npm ci` 自动安装；静态图标继续使用 `@ktibow/iconset-material-symbols`，不引入图标字体、运行时 CDN 或额外图标包。
- Material Symbols 提供的是 Iconify 数据，必须经 `src/lib/icons/morph.ts` 的 `toMorphIcon()` 转换为 `morphicons` 可识别的 `IconInput`，不要直接把 Iconify 对象传给 `MorphIcon`。
- 转换后的图标在 `<script module>` 中定义为常量，避免每次渲染重新解析 SVG。
- 使用方式：
  ```svelte
  <MorphIcon
    icon={refreshing ? loadingIcon : refreshIcon}
    size={20}
    reducedMotion="user"
  />
  ```
- `icon` 变化时自动做路径形变；`size` 使用数值，按 M3 dp 取值（WebView 中对应 CSS px），颜色继承 `currentColor`，未传 `label` 时自动设置 `aria-hidden="true"`。
- 当前应用场景：首页刷新按钮在 `refresh-rounded` 与 `progress-activity` 间形变并旋转；供应商“更多”按钮在 `more-vert` 与 `close-rounded` 间形变。
- 若加载图标需要持续旋转，使用组件局部 CSS 动画，并在 `prefers-reduced-motion: reduce` 下关闭；形变本身通过 `reducedMotion="user"` 遵循系统设置。
- `morphicons` 按路径形变，优先使用单路径 Material Symbols 图标；引入多路径图标前必须验证形变后的填充与轮廓效果。

### M3 组件规范

所有 `m3-svelte` 组件（按钮、Chip、Dialog、TextField 等）都必须以官方 Material 3 规范为准，不得只凭视觉感觉修改尺寸、间距、排版或状态样式。需要适配小窗口时，优先调整外层布局或使用 M3 官方 density；不得压缩关键控件的标签、文字、点击区域和状态间距。

填充式文本框按 M3 标准实现：

- 容器高度 56dp。
- 浮动标签距顶部 8dp，浮动状态行高 12dp。
- 标签与输入行之间保留 4dp。
- 输入行高度 24dp，底部内边距 8dp。
- 水平内边距 16dp。
- 当前通过 `src/styles/app.css` 对 m3-svelte `TextField` 做有限覆盖；修改该规则后必须实机检查空白、聚焦、已填值、错误和禁用状态。

使用 `TextField` 时：

- 带浮动标签时不要同时传 `placeholder`。m3-svelte 当前实现会让标签与 placeholder 同时占用输入行，导致排版错误；需要提示时使用字段下方的 `small` 或 supporting text。
- 供应商配置中的填充式输入框在 `FormField` 作用域使用 `--m3-field-filled-shape: var(--m3-shape-medium)`（12dp）；M3 默认 `extra-small`（4dp）与 16dp 卡片差异过大。该覆盖仅作用于供应商表单，不改变其他 `TextField`。
- 表单错误和辅助说明放在字段下方，不挤占标准 56dp 控件高度。
- 供应商配置表单统一通过 `FormField` 包装 `TextField`：必填项显示 `*`，辅助说明与输入框间距 4dp，失焦或提交后显示字段级错误。
- 字段错误必须绑定到具体输入框，并同步设置 `aria-invalid`、`aria-describedby`；跨字段校验（例如 API Key 与 User Token 至少填一项）保留在表单级提示。
- 密码类字段提供显示/隐藏按钮，图标按钮需有可读的 `aria-label` 和 `title`。
- `size="s"` 的按钮视觉高度为 40dp，必须通过透明外扩命中区域补足 48dp 最小触控目标，不改变按钮视觉尺寸。

- 供应商卡片的“更多”按钮按 M3 standard icon button 处理：视觉尺寸 32dp、命中区 48dp、图标使用 `on-surface-variant`；菜单打开时保持 8dp pressed 圆角和 10% 状态层。
- 供应商卡片溢出菜单的容器圆角使用 `var(--m3-shape-medium)`（12dp），比 M3 基线菜单的 4dp 更圆，以匹配卡片圆角；菜单项状态层由容器圆角裁切。该覆盖仅作用于供应商卡片菜单。
- 供应商卡片菜单进入使用 emphasized decelerate（180ms）自右上角缩放淡入，退出使用 emphasized accelerate（140ms）缩放淡出；退出动画结束后再卸载，`prefers-reduced-motion` 下缩短为 1ms。

Dialog 等带进出场的组件：

- 进入使用 Material 3 emphasized decelerate，退出使用 emphasized accelerate；关闭时先播放退出动画，再卸载组件，不能直接清空父级状态导致 DOM 立即移除。
- 动效时长与 JS 关闭延迟必须保持一致。
- 供应商配置弹窗的自动高度通过 `SmoothHeight` 视口组件平滑追高；卡片展开、收起、字段错误或提示出现时，不得让 Dialog 高度瞬间跳变。

任何偏离上述规范的特例，都必须在本文档记录原因、影响范围和验收方式。

参考：<https://m3.material.io/components/text-fields/overview>

## 供应商卡片架构

- `components/provider-card/ProviderCard.svelte` 只负责所有供应商共用的壳层：状态点、名称与副标题、拖拽手柄、菜单、卡片外框，以及主体组件的选择与挂载。
- `components/provider-card/registry.ts` 是组件注册表，将 `CardVariant` 映射到 `CardVariantDefinition`。注册项提供主体组件，并可附带供应商特有的 `tag` 与 `cardStyle`，避免通用壳层继续出现供应商判断。
- `components/provider-card/bodies/` 存放各供应商的卡片主体。`DefaultCardBody` 展示金额、更新时间、剩余额度进度、额度行与用量表；`DeepSeekPlatformBody` 在存在每日数据时展示 Token 柱状图，否则回退到默认主体。
- 新增供应商专属 UI 时，新增主体组件并在注册表登记即可，不要在通用壳层增加 `variant` 分支。该方案组合使用注册表、策略模式与组合模式；不采用类工厂，因为这里选择的是 Svelte 组件，注册表更直接，也能获得完整的类型约束。
- 新增 variant 时，需同步修改 `lib/types.ts` 的 `CardVariant` 与 Rust DTO 的映射，确保前后端枚举一致。

## 通用柱状图组件

- `components/charts/UsageBarChart.svelte` 是纯展示组件，只接收 `UsageBarItem[]`，不读取供应商配置、不发起请求，也不依赖项目格式化函数或 `m3-svelte` 的 `@apply`。
- 时间序列由调用方自行切片、过滤零值；`items` 的顺序即横轴顺序。`total` 决定柱高，`segments` 按从上到下的顺序堆叠，各段的 `value / total` 决定占比。
- `mode="timeline"` 显示多日堆叠柱与悬停弹层；`mode="single"` 将最后一项的各个 segment 拆成并排柱，用于 1d 视图。
- 通过 `formatValue` 注入数值格式化；`unit` 只作为弹层总计后缀；`footer` 可放消费金额等附加信息；`accentColor` 控制当前柱的高亮色。
- 颜色完全由 segment 的 `color` 决定，支持普通颜色或 CSS 变量。DeepSeek 适配层在 `DeepSeekUsageChart.svelte` 中传入输入蓝 `#4d6bfe` 与应用主题绿 `var(--m3c-primary)`。
- 样式位于 `UsageBarChart.css`，默认回退到 M3 变量，但宿主不要求使用 M3。迁移到其他前端项目时可整体复制 `components/charts/`，通过 `--ubc-*` 覆盖高度、文字色、轨道色、字体尺寸和高亮色。
- 视觉效果拆分为 `UsageBarChart.effects.css` 与 `particles.ts`：前者负责外圈荧光、分段高亮描边和柱内闪烁粒子动画，后者按 `item.key + segment.key` 生成稳定的粒子分布；在 `prefers-reduced-motion: reduce` 下粒子静止。
- 其他供应商视图复用方式：把每日数据映射为 `UsageBarItem[]` 后直接渲染；区间切换、余额或消费摘要留在各自主体组件中组合，避免把供应商文案塞回通用图表。

```svelte
<UsageBarChart
  items={items}
  formatValue={(value) => value.toLocaleString()}
  unit="tokens"
/>
```

## 测试与检查

```powershell
cd F:\codeprojects\token-quota-widget\rust
cargo test --workspace

cd tauri
npm run check
npm run build
```

验证目标：

- Rust workspace 全部单元测试与集成测试通过。
- Tauri commands、配置写入和供应商适配测试通过。
- Svelte/TypeScript 类型检查为 0 错误；`@apply` 的静态告警可接受，见上文说明。
- CSS 产物中不残留 `@apply` 或 `--m3-density`，确认函数与 mixin 已编译。
- Vite 前端生产构建成功。

## 视觉验收

- 本项目不要求编码代理进行自动视觉验收；代理不得为了像素级判断启动界面、截图或操作桌面窗口。
- 代理完成任务后只负责自动检查（`cargo test`、`svelte-check`、构建），并在交付说明中明确提示“需人工进行视觉验收”。
- 视觉验收由人工完成，重点包括：卡片在 360–420px 宽度下的可读性、玻璃质感柱状图、DeepSeek 的 1d / 7d / 30d 与 CPA 的 7d / 30d / 全部切换、悬停提示、深色主题对比度，以及空数据、单日高值、长数字等极端情况下的布局。

## 配置

Windows：

```text
%APPDATA%\TokenQuotaWidget\config.json
```

macOS：

```text
~/Library/Application Support/TokenQuotaWidget/config.json
```

同一用户下建议只运行一个实例，避免多实例同时编辑配置时后写入者覆盖先写入者；当前暂不提供跨进程配置锁。

## 本地历史

用量历史按供应商分段保存在与 `config.json` 同一目录下：

```text
Windows: %APPDATA%\TokenQuotaWidget\history\<provider>\recent.json
         %APPDATA%\TokenQuotaWidget\history\<provider>\archive\2026-11.json
macOS:   ~/Library/Application Support/TokenQuotaWidget/history/<provider>/recent.json
         ~/Library/Application Support/TokenQuotaWidget/history/<provider>/archive/2026-11.json
```

- `<provider>` 是转义为文件系统安全的供应商目录名，例如 `p_ds`。
- `recent.json` 保存最近 30 天每日数据与最近一次快照，启动与刷新只需读取它，单文件大小有上界。
- `archive/YYYY-MM.json` 按月份保存 30 天以前的冷历史，每个月最多 31 条记录；常规启动与刷新不读取这些文件。
- 常规刷新中每天只有一天滑出 30 天窗口，因此一轮更新最多改写 `recent.json` 与一个月份文件，通常就是两个小 JSON 文件。
- 月份文件采用“读取当月、按日期合并、原子替换”的方式写入；同一日期只写一次，接口重复返回更早日期不会让文件持续膨胀。
- 需要查看更早历史时由用户主动触发 `load_archive_usage` 命令，按月份读取后再合并；主界面默认不加载。
- 旧版本的单文件 `history.json` 会在启动时自动拆分为上述分段结构，原文件改名为 `history.json.migrated` 保留备份；上一版 `archive.ndjson` 也会自动拆分为月份文件，并改名为 `archive.ndjson.migrated`。
- 文件只保存用量数据与展示快照，不保存 API Key、平台 User Token 或请求头。
- 启动时先恢复历史，断网也能展示最近一次成功获取的数据；无历史时卡片保持加载态，等待手动刷新。
- 接口成功返回后按日期合并：已结束日期的数据首次成功即视为可靠历史，接口重复返回不会重复写盘；今日数据单独保存，同一天内可随查询增长覆盖。
- 一轮刷新结束只批量提交一次历史，每个供应商只写自己那一份文件，避免逐供应商整文件重写。
- 接口失败时保留历史，把成功日期之后的空档标记为“未获取”；今日用量展示为零值占位，避免 1d 视图把昨天误当今天，并提示具体缺失日期。
- DeepSeek 与 CPA 按每日明细合并；CPA 每日用量由 `retention` 区间的 `model_series` 按上海时区聚合，成功后即使今天暂无用量也会写入今日零值，用于判定今日已成功查询。
- 不提供每日明细的供应商只保留最近一次成功快照；数据未变化时不重复写盘，但跨天后的首次成功查询会更新成功日期，供离线提示判断。
- 连续缺失超过 7 天时整体标记为“历史数据中断”，避免把空柱误读为零用量。
- 手动刷新与周期自动刷新仍走同一合并链路；启动本身不再请求接口，避免频繁重启时反复调用供应商接口。

## Windows 打包

```powershell
cd F:\codeprojects\token-quota-widget\rust\tauri
npm run build:windows
```

产物：

- 可执行文件：`rust/target/release/token-quota-tauri.exe`
- NSIS 安装包：`rust/target/release/bundle/nsis/TokenQuotaWidget_0.5.0_x64-setup.exe`

安装器配置：

- 当前用户安装，无需管理员权限。
- 简体中文界面。
- WebView2 使用 `downloadBootstrapper` 静默安装；首次安装且系统缺少 WebView2 时需要联网。
- 创建开始菜单快捷方式；静默安装会创建桌面快捷方式。
- 卸载时删除安装目录与快捷方式，不删除 `%APPDATA%\TokenQuotaWidget\config.json`。

静默安装与卸载冒烟测试：

```powershell
$setup = "F:\codeprojects\token-quota-widget\rust\target\release\bundle\nsis\TokenQuotaWidget_0.5.0_x64-setup.exe"
$target = "F:\codeprojects\token-quota-widget\work\nsis-smoke"
Start-Process -FilePath $setup -ArgumentList "/S", "/D=$target" -WindowStyle Hidden -Wait
Start-Process -FilePath "$target\token-quota-tauri.exe" -WindowStyle Hidden
Start-Process -FilePath "$target\uninstall.exe" -ArgumentList "/S" -WindowStyle Hidden -Wait
```

实测结果：

- 安装器退出码 `0`。
- 安装目录包含 `token-quota-tauri.exe`、`uninstall.exe`、`WebView2Loader.dll`。
- 启动后进程常驻，窗口标题为“Token 额度面板”。
- 卸载器退出码 `0`，安装目录、开始菜单快捷方式、桌面快捷方式和卸载注册表项均已清理。

## macOS 打包

平台专用配置 `tauri.macos.conf.json` 会把 bundle target 覆盖为 `app` 与 `dmg`，最低系统版本为 11.0。Windows 上只能完成配置准备，最终产物必须在 macOS 构建机生成。

```bash
cd rust/tauri
npm ci
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build:macos
```

预期产物：

- `rust/target/universal-apple-darwin/release/bundle/macos/TokenQuotaWidget.app`
- `rust/target/universal-apple-darwin/release/bundle/dmg/TokenQuotaWidget_0.5.0_universal.dmg`

当前未做代码签名和公证。首次打开未签名应用时，可右键选择“打开”，或执行：

```bash
xattr -dr com.apple.quarantine "/Applications/TokenQuotaWidget.app"
```

macOS 真机需要重点验收：

- Dock 中不显示图标，菜单栏图标在深浅模式下可见。
- 关闭窗口后进程常驻，菜单可恢复窗口。
- 单实例第二次启动会聚焦现有窗口。
- 编辑配置写入 `~/Library/Application Support/TokenQuotaWidget/config.json`。
- 记录 `.app`、`.dmg` 体积和实际 macOS 版本。

以上 macOS 项目尚未在当前 Windows 环境执行，需在 Mac 构建机补做并记录结果。

## 实测体积

构建日期：2026-11-30 21:31:11（Asia/Shanghai）

| 产物 | 字节 | 约合 |
| --- | ---: | ---: |
| Tauri 可执行文件 `token-quota-tauri.exe` | 6,599,680 | 6.29 MiB |
| NSIS 安装包 `TokenQuotaWidget_0.5.0_x64-setup.exe` | 2,413,254 | 2.30 MiB |

NSIS 安装包 SHA256：

```text
19DCB4B8F8E963251A0FE71F23C6D3EC8C9E5E927FD06CE1AC55780643E328B2
```

构建环境：

- `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- `tauri-cli 2.13.0`
- Tauri crate `2.13.0`
- Node.js `v26.13.1`
- Vite `7.3.8`

说明：NSIS 安装包不内置 WebView2 Runtime，而是按需下载安装，因此安装包体积明显小于 Chromium 类桌面应用。macOS universal 产物体积待真机构建后补充。

## 安全

- `tauri.conf.json` 已关闭 `withGlobalTauri`。
- CSP 为 `default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'`。
- 前端只接收 `hasApiKey` 与 `hasUserToken`，不接收真实 API Key 或平台 User Token。
- DeepSeek 内置登录窗口只加载平台用量页，capability 仍仅绑定 `main` 窗口；远程页面无法调用 Tauri 命令。
- 安装包未做代码签名，Windows 首次运行可能出现 SmartScreen 提示，macOS 可能被 Gatekeeper 拦截。

## 已知限制

- macOS 尚未在真机完成 `.app` / `.dmg` 验收。
- 未配置自动更新与代码签名。
- 自动刷新在程序运行期间生效，系统休眠恢复后的补偿刷新尚未单独处理。
- 多实例同时编辑配置时，后写入者会覆盖先写入者；暂不提供跨进程配置锁。
- DeepSeek 内置登录窗口依赖平台页面的 `localStorage.userToken`；平台限制嵌入式登录或调整存储结构时，需改用外部浏览器手动粘贴。
