# Token 额度面板

一个跨平台桌面小组件，用于集中查看多个 token 供应商与中转站的剩余额度、已用额度、费用和接口错误状态。

## 当前状态

仓库长期保留两套 Rust 桌面 UI，并共享同一份配置格式：

- **Tauri 2 + Svelte 5 双平台版**：面向 Windows 与 macOS，提供系统托盘/菜单栏常驻、关闭隐藏、单实例恢复和更完整的配置编辑。
- **Rust + egui Windows 版**：低体积 Windows 实现，保留便携 ZIP 与 Inno Setup 中文安装包。
- 两套 Rust UI 共享 `rust/crates/core`；API Key 不进入前端、日志和测试输出。
- 根目录的 Compose Desktop 实现继续保留，原有 Gradle 命令仍可使用。

## Tauri 双平台版

技术栈：Tauri 2、Rust、Svelte 5、Vite、WebView2/WKWebView。

环境前置：

- Rust stable。
- Node.js 20+ 与 npm。
- Windows：Visual Studio Build Tools（“使用 C++ 的桌面开发”）。
- macOS：Xcode Command Line Tools，以及 `aarch64-apple-darwin`、`x86_64-apple-darwin` 两个 Rust target。

开发与检查：

```powershell
cd rust
cargo test --workspace

cd tauri
npm ci
npm run check
npm run build
npm run tauri dev
```

Windows 打包：

```powershell
cd rust\tauri
npm run build:windows
```

产物位于 `rust/target/release/`：`token-quota-tauri.exe` 与 `bundle/nsis/TokenQuotaWidget_0.5.0_x64-setup.exe`。当前实测 exe 约 6.29 MiB，NSIS 安装包约 2.30 MiB。

macOS 打包需在 Mac 构建机执行：

```bash
cd rust/tauri
npm ci
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build:macos
```

macOS 产物为 universal `.app` 与 `.dmg`，最低系统版本 11.0。详细构建、Gatekeeper 和真机验收说明见 `docs/tauri.md`。

## Rust / egui Windows 版

仓库内的 `rust/crates/egui-app` 是低体积 Windows 实现，当前版本 `0.4.0`，提供便携 ZIP 与中文安装包。构建需要 Rust 与 Inno Setup 6：

```powershell
cd rust
cargo run --release -p token-quota-egui -- --demo
cargo build --release -p token-quota-egui
.\package.ps1
```

产物位于 `rust/target/release/`：`token-quota-rust-0.4.0-windows-x64.zip` 和 `token-quota-rust-0.4.0-setup.exe`。详细说明见 `docs/rust-egui.md`。

VS Code 开发配置位于 `rust/.vscode/`，用 VS Code 打开 `rust/` 目录即可使用 egui 调试、Tauri 开发、测试、Clippy、格式化和打包任务。

## 配置文件

两套 Rust UI 共用同一份配置：

```text
Windows: %APPDATA%\TokenQuotaWidget\config.json
macOS:   ~/Library/Application Support/TokenQuotaWidget/config.json
```

不要同时编辑两套 UI 的同一份配置；后写入者会覆盖先写入者，建议启动另一版本前先退出当前版本。

## Compose Desktop

```powershell
.\gradlew.bat run
.\gradlew.bat test
.\gradlew.bat build
```

## 文档

- 设计文档：`docs/superpowers/specs/2026-11-15-token-quota-widget-design.md`
- 实施计划：`docs/superpowers/plans/2026-11-15-token-quota-widget.md`
- Tauri 迁移计划：`docs/superpowers/plans/2026-11-30-tauri-migration.md`
- onetoken 接口文档：`docs/providers/onetoken.md`
- z.ai Coding Plan 接口文档：`docs/providers/zai-coding-plan.md`
- CPA Token Usage 接口文档：`docs/providers/cpa-token-usage.md`
- Rust / egui Windows 版：`docs/rust-egui.md`
- Tauri 双平台版：`docs/tauri.md`

## 安全提醒

API Key 只允许保存在本机配置文件中，不允许写入仓库、文档、日志或测试输出。Windows 安装包未做代码签名，首次运行可能出现 SmartScreen 提示；macOS 未签名应用需要右键选择“打开”，或按 `docs/tauri.md` 清理 quarantine 属性。