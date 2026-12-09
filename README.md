# Token 额度面板（Tauri 版）

一个面向 Windows 与 macOS 的 Tauri 2 + Svelte 5 桌面小组件，用于集中查看多个 token 供应商与中转站的剩余额度、已用额度、费用和接口错误状态。

## 当前能力

- Tauri 2 + Svelte 5 + Material 3 深色界面，适配 420×760 桌面挂件。
- Windows 系统托盘与 macOS 菜单栏常驻，关闭窗口隐藏，单实例恢复。
- 启动时先读取本地历史，断网也能展示上次成功数据；启动不立即请求接口，支持手动刷新与 1–60 分钟周期自动刷新（首次触发在一个间隔之后）。
- 首页刷新与供应商“更多”按钮使用 `morphicons` 路径形变动画；加载旋转遵循系统减少动效设置。
- 支持添加、修改、删除供应商和拖拽排序。
- 支持 DeepSeek、onetoken、z.ai Coding Plan、CPA 本地用量、自定义五类模板。
- API Key 只保存在本机配置文件中，不进入前端视图、日志和测试输出。
- 用量历史按供应商分段保存在 `history/<provider>/`：`recent.json` 存最近 30 天，`archive/YYYY-MM.json` 按月存更早冷数据，每次刷新最多改动两个小文件；已结束日期首次成功即固定，今日数据可更新，查询失败时保留历史并把缺失日置空。

## 环境

- Rust stable。
- Node.js 20+ 与 npm。
- Windows：Visual Studio Build Tools（“使用 C++ 的桌面开发”）、WebView2 Runtime。
- macOS：Xcode Command Line Tools，以及 `aarch64-apple-darwin`、`x86_64-apple-darwin` 两个 Rust target。

## 开发

```powershell
cd rust
cargo test --workspace

cd tauri
npm ci
npm run check
npm run build
npm run tauri dev
```

VSCode 打开项目根目录后，按 `F5` 选择 `Tauri: Dev`，或按 `Ctrl+Shift+B` 运行默认任务。详细说明见 `docs/tauri.md`。

## 打包

Windows：

```powershell
cd rust\tauri
npm run build:windows
```

macOS：

```bash
cd rust/tauri
npm ci
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build:macos
```

## 目录结构

```text
rust/
├── crates/core/       公共领域模型、配置、供应商与编辑逻辑
└── tauri/
    ├── src/           Svelte 界面与状态层
    └── src-tauri/     Tauri commands、托盘、窗口与平台配置
```

`rust/crates/core` 是不依赖任何 UI 的公共层；Tauri 命令层只负责平台适配和序列化，前端不直接处理网络请求、文件读写或 JSON 解析。

## 文档

- Tauri 开发与打包：`docs/tauri.md`
- onetoken 接口文档：`docs/providers/onetoken.md`
- z.ai Coding Plan 接口文档：`docs/providers/zai-coding-plan.md`
- CPA Token Usage 接口文档：`docs/providers/cpa-token-usage.md`
- DeepSeek 余额与平台登录文档：`docs/providers/deepseek.md`
- DeepSeek 平台私有用量接口文档：`docs/providers/deepseek-private-usage-api.md`

## 安全提醒

API Key 只允许保存在本机配置文件中，不允许写入仓库、文档、日志或测试输出。Windows 安装包未做代码签名，首次运行可能出现 SmartScreen 提示；macOS 未签名应用需要右键选择“打开”，或按 `docs/tauri.md` 清理 quarantine 属性。
