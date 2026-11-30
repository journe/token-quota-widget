# Rust / egui Windows 版

本目录记录 Token 额度面板的 Rust + egui 迁移实现。当前版本为 `0.4.0`，仅面向 Windows，目标是保留原 Compose Desktop 版的核心额度查询与配置编辑能力，同时显著降低安装体积。

## 当前能力

- 读取 `%APPDATA%\TokenQuotaWidget\config.json`，配置不存在时可直接从界面创建。
- 支持四类供应商：`onetoken`、`zai-coding-plan`、`cpa-token-usage`、`custom-json`。
- 支持余额、套餐窗口、今日/累计 Token 用量、重置时间与错误状态展示。
- 后台线程并发查询所有供应商，单个失败不影响其他卡片。
- 支持手动刷新和 1–60 分钟自动刷新。
- 支持添加、修改、删除供应商；支持 DeepSeek、onetoken、z.ai Coding Plan、CPA 本地用量和自定义五类模板。
- 支持卡片拖拽排序，以及菜单中的上移、下移；排序结果立即写回配置。
- 删除操作会弹出确认窗口，添加/修改会在保存后重新加载额度。
- “目录”按钮打开配置文件所在目录。
- `--demo` 使用内置演示数据，不发起网络请求。
- 中文字体直接使用 Windows 系统字体，不增加安装包体积。
- exe、窗口和安装程序使用同一枚额度环形图标。
- 提供中文 Inno Setup 安装包，包含开始菜单快捷方式、可选桌面快捷方式和卸载入口。

## 运行

```powershell
cd rust
cargo run --release -p token-quota-egui
cargo run --release -p token-quota-egui -- --demo
```

release 构建使用 Windows GUI 子系统，双击 exe 不会弹出控制台。

## 配置

配置格式与原 Kotlin 版一致。示例中的密钥仅作占位，请勿提交真实密钥：

```json
{
  "refreshIntervalMinutes": 5,
  "providers": [
    {
      "id": "one",
      "name": "OneToken",
      "type": "onetoken",
      "baseUrl": "https://api.example.com",
      "endpoint": "/v1/quota",
      "apiKey": "your-key",
      "enabled": true
    },
    {
      "id": "custom",
      "name": "自建中转站",
      "type": "custom-json",
      "baseUrl": "https://custom.example.com",
      "endpoint": "/quota",
      "apiKey": "your-key",
      "enabled": true,
      "mapping": {
        "remainingPath": "data.remaining",
        "usedPath": "data.used",
        "totalPath": "data.total",
        "currencyPath": "data.currency",
        "expiresAtPath": "data.expiresAt"
      }
    }
  ]
}
```

调试时可用环境变量覆盖配置路径，避免修改真实配置：

```powershell
$env:TOKENQUOTA_CONFIG = "C:\temp\tqw\config.json"
```

## 配置编辑

- 点击顶部“添加”打开编辑器；默认模板为“自定义”，可切换五类模板。
- 模板会自动填充 Base URL、接口路径与 DeepSeek 的余额/币种映射。
- 编辑已有供应商时保留原 id 与位置；自定义映射中的 `usedPath`、`totalPath`、`currencyPath`、`expiresAtPath` 不会被覆盖。
- 新供应商 id 由主机名与 API Key 后 4 位生成，重复时追加 `-2`、`-3`。
- 保存、删除、排序都直接写入 `config.json`；保存失败时在编辑窗口或顶部提示错误。

## 图标与 Windows 资源

- 图标源文件为 `rust/assets/app.ico`，包含 16、24、32、48、64、128、256 七个尺寸。
- 窗口图标使用 `rust/assets/icon-256.png`，通过 `include_bytes!` 嵌入可执行文件。
- `rust/crates/egui-app/build.rs` 使用 `winresource` 写入 exe 图标，以及 `FileDescription`、`ProductName`、`FileVersion`、`ProductVersion` 和 `OriginalFilename` 资源。
- 安装程序使用同一枚 `app.ico`，安装包和卸载入口显示一致。
- 图标由 `rust/tools/generate_icon.py` 生成，需要 Pillow；已提交生成后的资源，正常构建无需重新生成。

重新生成图标：

```powershell
cd rust
python tools/generate_icon.py
```

## VS Code 开发

用 VS Code 打开 `rust/` 目录（包含 `Cargo.toml`），首次打开会提示安装推荐扩展：

- `rust-lang.rust-analyzer`
- `vadimcn.vscode-lldb`
- `tamasfe.even-better-toml`
- `ms-vscode.powershell`
- `svelte.svelte-vscode`
- `tauri-apps.tauri-vscode`

项目已提供 `rust/.vscode/`：

- `launch.json`：按 F5 选择“Rust: 演示模式 (debug)”或“Rust: 正常启动 (debug)”。
- `tasks.json`：运行 egui 测试、Clippy、格式化、打包，以及 Tauri 开发、Windows 安装包和前端检查。
- `settings.json`：保存 Rust 文件时自动格式化，Clippy 检查所有 target，并排除 `target` 目录。
- `extensions.json`：推荐扩展列表。

调试使用 debug 构建，会显示控制台；release 构建是 Windows GUI 子系统，不显示控制台。

前置条件：`cargo` 和 `rustc` 必须位于 PATH 中。本机已将以下目录加入当前用户的 PATH：

- `%USERPROFILE%\.cargo\bin`
- `%USERPROFILE%\.w64devkit\w64devkit\bin`（主要提供 `dlltool`，放在 PATH 末尾）

同时设置了用户环境变量 `CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER`，指向 rustup 工具链自带的 MinGW gcc。新开的终端和重新启动的 VS Code 会自动继承，可用以下命令确认：

```powershell
cargo --version
rustc --version
where.exe dlltool
```

当前配置是用户级 PATH，只影响当前 Windows 用户；如需机器级 PATH，需要管理员权限。打包安装器还需要 Inno Setup 6。

## 构建与打包

前置条件：

- Rust stable 工具链。
- Inno Setup 6，默认查找用户级或系统级安装目录；也可通过 `installer.ps1 -IsccPath` 指定 `ISCC.exe`。

```powershell
cd rust
cargo test --workspace
cargo fmt --all
cargo build --release -p token-quota-egui
.\package.ps1
```

`package.ps1` 会先校验传入版本与 `Cargo.toml` 一致，然后：

1. 构建 release exe。
2. 在 `rust/target/release/` 下生成包含 exe 和 `使用说明.txt` 的便携 ZIP。
3. 调用 `installer.ps1` 生成中文安装包，并输出 exe、ZIP、安装包的路径、大小与 SHA256。

只生成便携 ZIP、不生成安装包：

```powershell
.\package.ps1 -SkipInstaller
```

单独重新生成安装包（要求 release exe 和使用说明已存在）：

```powershell
.\installer.ps1 -Version 0.4.0
```

## 安装器

- 默认安装到 `%LOCALAPPDATA%\Programs\TokenQuotaWidget`，无需管理员权限。
- 安装界面为简体中文，包含开始菜单快捷方式、卸载入口和默认不勾选的桌面快捷方式。
- 安装完成后可勾选立即启动；静默安装不会自动启动。
- 卸载时删除安装目录，不删除 `%APPDATA%\TokenQuotaWidget\config.json`，避免丢失配置和密钥。

## 代码结构

```text
rust/
├── Cargo.toml            workspace 与 release profile
├── crates/
│   ├── core/             无 UI 依赖的业务核心（crate: token-quota-core）
│   │   ├── src/
│   │   │   ├── config.rs     配置解析、归一化与路径
│   │   │   ├── domain/       展示文本与领域模型
│   │   │   ├── editor/       草稿、模板、配置写入与排序
│   │   │   ├── model.rs      UI 卡片展示模型
│   │   │   └── provider/     HTTP 客户端、供应商适配器与仓库
│   │   └── tests/            真实 HTTP 集成测试
│   └── egui-app/         egui 壳（bin: token-quota-rust）
│       ├── build.rs          Windows 图标与版本资源
│       └── src/
│           ├── main.rs       窗口入口
│           ├── app.rs        窗口生命周期与 eframe 入口
│           ├── app/          配置动作、刷新调度、打开目录
│           ├── ui.rs         egui 主界面与拖拽排序
│           └── ui/           卡片、编辑/删除窗口、主题
├── tauri/                Tauri 2 + Svelte 5 壳
│   ├── src/              前端组件、状态与样式
│   └── src-tauri/        commands、托盘、窗口与平台配置
├── assets/               应用图标（ICO 与窗口 PNG）
├── installer/            Inno Setup 脚本与中文语言文件
├── tools/                图标生成脚本
├── package.ps1           egui 便携 ZIP 与安装包
└── installer.ps1         Inno Setup 编译入口
```

约束：

- UI 不解析 JSON、不读写文件、不发网络请求。
- 供应商通过 `HttpClient` trait 注入 HTTP 客户端，测试使用 Fake Client。
- 添加/修改/删除/排序通过 `editor` 模块的纯函数处理，便于单元测试。
- 错误信息不包含 Authorization、API Key 或响应正文。
- egui 与 Tauri 共用 `token-quota-core`，后写覆盖先写，不应同时编辑同一份配置。

## 验证

- 单元测试 74 项，覆盖配置归一化、展示文本、四类供应商响应解析、错误映射、模板与 id 生成、添加/修改/删除/排序以及配置往返读写。
- 集成测试 2 项，使用本地 TCP 服务器验证真实 `ureq` 请求、查询参数和认证头；Tauri 壳另有 10 项命令与 DTO 测试。
- GUI 冒烟测试使用临时配置和本地 HTTP 服务：双供应商均返回成功，服务器收到带认证的 `GET /quota`，添加窗口可正常打开。
- 安装器冒烟测试使用静默安装到临时目录，检查 exe、使用说明、开始菜单快捷方式和卸载器，再执行卸载并确认目录清理。

## 已知限制

- 尚未实现系统托盘、开机启动和窗口置顶。
- 自动刷新在程序运行期间生效，没有系统休眠恢复后的补偿刷新。
- egui 版目前仅支持 Windows；macOS 请使用 Tauri 双平台版。
- 安装包未做代码签名，首次运行可能出现 Windows SmartScreen 提示。
