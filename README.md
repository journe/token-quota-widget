# Token 额度面板

一个跨平台桌面小组件，用于集中查看多个 token 供应商与中转站的剩余额度、已用额度、费用和接口错误状态。

## 当前状态

当前已实现：

- Compose Desktop 主窗口与额度列表。
- `custom-json` 供应商配置读取、保存与自动刷新。
- `onetoken` 供应商查询适配、配置模板与用量接口文档。
- `zai-coding-plan` 供应商额度、套餐查询与配置模板。
- `cpa-token-usage` 本机 CPA 全部 Token 用量查询适配与配置模板。
- 在界面中添加供应商配置，保存到 `%APPDATA%\TokenQuotaWidget\config.json` 并立即加载。
- 顶部“目录”按钮可直接打开配置文件所在文件夹。
- 供应商 `id` 会根据 Base URL 域名和 API Key 后 4 位自动生成，重复时追加序号。
- 真实 API Key 只保存在本机配置文件中。

Compose Desktop 版尚未实现托盘、无边框窗口和更多内置供应商类型；Tauri 版已提供托盘、关闭隐藏和 macOS 适配基础。

## Rust / egui Windows 版

仓库内的 `rust/` 是低体积 Windows 实现，当前版本 `0.4.0`，提供便携 ZIP 与中文安装包。构建需要 Rust 与 Inno Setup 6：

```powershell
cd rust
.\package.ps1
```

产物位于 `rust/target/release/`：`token-quota-rust-0.4.0-windows-x64.zip` 和 `token-quota-rust-0.4.0-setup.exe`。详细说明见 `docs/rust-egui.md`。

VS Code 开发配置位于 `rust/.vscode/`，用 VS Code 打开 `rust/` 目录即可使用调试、测试、Clippy 和打包任务。

## Tauri 双平台版

仓库内的 `rust/tauri` 是 Tauri 2 + Svelte 5 实现，当前版本 `0.5.0`，复用 `rust/crates/core` 与 egui 版共享配置和业务逻辑，面向 Windows 与 macOS 双平台。Windows 已提供 NSIS 安装包，macOS 打包仍需 Mac 构建机完成最终验收。

开发：

```powershell
cd rust\tauri
npm install
npm run tauri dev
```

Windows 打包：

```powershell
cd rust\tauri
npm run build:windows
```

产物位于 `rust/target/release/`：`token-quota-tauri.exe` 与 `bundle/nsis/TokenQuotaWidget_0.5.0_x64-setup.exe`。当前实测 exe 约 6.29 MiB，NSIS 安装包约 2.30 MiB。macOS 打包需在 Mac 构建机执行 `npm run build:macos`，详细说明见 `docs/tauri.md`。

## 常用命令

```powershell
.\gradlew.bat run
.\gradlew.bat test
.\gradlew.bat build
```

## 文档

- 设计文档：`docs/superpowers/specs/2026-11-15-token-quota-widget-design.md`
- 实施计划：`docs/superpowers/plans/2026-11-15-token-quota-widget.md`
- onetoken 接口文档：`docs/providers/onetoken.md`
- z.ai Coding Plan 接口文档：`docs/providers/zai-coding-plan.md`
- CPA Token Usage 接口文档：`docs/providers/cpa-token-usage.md`
- Rust / egui Windows 版：`docs/rust-egui.md`
- Tauri 双平台版：`docs/tauri.md`

新对话可直接从实施计划 Task 1 开始开发。开始前建议先执行 `.\gradlew.bat build` 确认依赖可用。

## 安全提醒

API Key 不允许写入仓库、文档或测试代码。真实配置文件应放在：

```text
%APPDATA%\TokenQuotaWidget\config.json
```
