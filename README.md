# Token 额度面板（egui 版）

一个面向 Windows 的 Rust + egui 桌面小组件，用于集中查看多个 token 供应商与中转站的剩余额度、已用额度、费用和接口错误状态。

## 当前能力

- 读取 `%APPDATA%\TokenQuotaWidget\config.json`，配置不存在时可直接从界面创建。
- 支持 `onetoken`、`zai-coding-plan`、`cpa-token-usage`、`custom-json` 四类供应商。
- 展示余额、套餐窗口、今日/累计 Token 用量、重置时间与错误状态。
- 后台线程并发查询所有供应商，单个失败不影响其他卡片。
- 支持手动刷新和 1–60 分钟自动刷新。
- 支持添加、修改、删除供应商与卡片拖拽排序。
- `--demo` 使用内置演示数据，不发起网络请求。
- API Key 只保存在本机配置文件中，不进入仓库、日志和测试输出。

## 构建与运行

```powershell
cd rust
cargo run --release -p token-quota-egui
cargo run --release -p token-quota-egui -- --demo
cargo build --release -p token-quota-egui
.\package.ps1
```

`package.ps1` 需要 Inno Setup 6，产物位于 `rust/target/release/`：`token-quota-rust-0.4.0-windows-x64.zip` 和 `token-quota-rust-0.4.0-setup.exe`。

## 测试与检查

```powershell
cd rust
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

## 目录结构

```text
rust/
├── crates/core/      公共领域模型、配置、供应商与编辑逻辑
├── crates/egui-app/  egui 界面与 Windows 应用壳
├── assets/           图标资源
├── installer/        Inno Setup 脚本
└── tools/            图标生成工具
```

`rust/crates/core` 是不依赖任何 UI 的公共层；egui 界面只负责展示和交互，不直接处理网络请求、文件读写或 JSON 解析。

## 配置

默认路径为 `%APPDATA%\TokenQuotaWidget\config.json`。调试时可用环境变量覆盖：

```powershell
$env:TOKENQUOTA_CONFIG = "C:\temp\tqw\config.json"
```

## 文档

- egui 版说明：`docs/rust-egui.md`
- onetoken 接口文档：`docs/providers/onetoken.md`
- z.ai Coding Plan 接口文档：`docs/providers/zai-coding-plan.md`
- CPA Token Usage 接口文档：`docs/providers/cpa-token-usage.md`

## 安全提醒

API Key 只允许保存在本机配置文件中，不允许写入仓库、文档、日志或测试输出。Windows 安装包未做代码签名，首次运行可能出现 SmartScreen 提示。