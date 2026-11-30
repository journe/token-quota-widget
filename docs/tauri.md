# Tauri 双平台版

本目录记录 Token 额度面板的 Tauri 2 + Svelte 5 实现。它复用 `rust/crates/core` 的配置、供应商适配、展示模型和编辑逻辑，并与 egui 版共享同一份 `config.json`。

## 当前能力

- Windows 主窗口、深色标题栏与额度卡片列表。
- 系统托盘、关闭窗口隐藏、托盘“显示/隐藏”“刷新”“退出”。
- 单实例：重复启动时恢复并聚焦现有窗口。
- 启动后自动刷新，支持手动刷新与 1–60 分钟自动刷新。
- 编辑、删除供应商；编辑已有供应商时 API Key 留空会保留旧密钥。
- DeepSeek、onetoken、z.ai Coding Plan、CPA 本地用量、自定义五类模板。
- 拖拽排序，以及菜单中的“上移”“下移”；排序失败会重新加载回滚。
- 编辑器支持 Esc 关闭、打开时聚焦名称、Tab 焦点循环和行内错误提示。
- API Key 不进入前端视图、日志或测试输出，只保存在本机配置文件。
- macOS 使用菜单栏模式并隐藏 Dock 图标；当前配置已完成，真机验收待补做。

## 目录结构

```text
rust/
├── crates/
│   ├── core/             配置、供应商适配、展示模型与编辑逻辑
│   └── egui-app/         egui Windows 壳
└── tauri/
    ├── src/              Svelte 组件、状态与样式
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
- Svelte/TypeScript 类型检查为 0 错误、0 警告。
- Vite 前端生产构建成功。

## 配置

Windows：

```text
%APPDATA%\TokenQuotaWidget\config.json
```

macOS：

```text
~/Library/Application Support/TokenQuotaWidget/config.json
```

Tauri 版与 egui 版共用配置。不要同时编辑两套 UI 的同一份配置；后写入者会覆盖先写入者，启动前建议先退出另一版本。当前暂不提供跨进程配置锁。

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
| egui 可执行文件 `token-quota-rust.exe` | 5,515,264 | 5.26 MiB |
| egui 便携 ZIP `token-quota-rust-0.4.0-windows-x64.zip` | 2,946,411 | 2.81 MiB |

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

说明：NSIS 安装包不内置 WebView2 Runtime，而是按需下载安装，因此安装包体积明显小于 Chromium 类桌面应用。Tauri exe 比 egui exe 大约 1 MiB，主要来自 WebView2 宿主、托盘和单实例插件。macOS universal 产物体积待真机构建后补充。

## 安全

- `tauri.conf.json` 已关闭 `withGlobalTauri`。
- CSP 为 `default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'`。
- 前端只接收 `hasApiKey`，不接收真实 API Key。
- 安装包未做代码签名，Windows 首次运行可能出现 SmartScreen 提示，macOS 可能被 Gatekeeper 拦截。

## 已知限制

- macOS 尚未在真机完成 `.app` / `.dmg` 验收。
- 未配置自动更新与代码签名。
- 自动刷新在程序运行期间生效，系统休眠恢复后的补偿刷新尚未单独处理。
- Tauri 与 egui 共用配置，暂不提供跨进程配置锁。