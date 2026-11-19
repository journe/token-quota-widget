# Rust / egui Windows 版

本目录记录 Token 额度面板的 Rust + egui 迁移实现。当前版本仅面向 Windows，目标是保留原 Compose Desktop 版的核心额度查询能力，同时显著降低安装体积。

## 当前能力

- 读取 `%APPDATA%\TokenQuotaWidget\config.json`。
- 支持四类供应商：`onetoken`、`zai-coding-plan`、`cpa-token-usage`、`custom-json`。
- 支持余额、套餐窗口、今日/累计 Token 用量、重置时间与错误状态展示。
- 后台线程并发查询所有供应商，单个失败不影响其他卡片。
- 支持手动刷新和 1–60 分钟自动刷新。
- “目录”按钮打开配置文件所在目录。
- `--demo` 使用内置演示数据，不发起网络请求。
- 中文字体直接使用 Windows 系统字体，不增加安装包体积。

## 运行

```powershell
cd rust
cargo run --release
cargo run --release -- --demo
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

## 构建与打包

```powershell
cd rust
cargo test
cargo fmt --check
cargo build --release
.\package.ps1
```

`package.ps1` 会在 `rust/target/release/` 下生成便携 ZIP，包含 exe 和使用说明。

## 代码结构

```text
rust/src/
├── app.rs         窗口生命周期、异步刷新与自动刷新
├── config.rs      配置解析、归一化与校验
├── main.rs        窗口入口
├── model.rs       UI 卡片展示模型
├── ui.rs          egui 界面
├── domain/        领域模型与展示文本
└── provider/      HTTP 客户端、供应商适配器与仓库
```

约束：

- UI 不解析 JSON、不读写文件、不发网络请求。
- 供应商通过 `HttpClient` trait 注入 HTTP 客户端，测试使用 Fake Client。
- 错误信息不包含 Authorization、API Key 或响应正文。

## 验证

- 单元测试覆盖配置归一化、展示文本、四类供应商响应解析、错误映射和仓库并发顺序。
- 集成测试使用本地 TCP 服务器验证真实 `ureq` 请求、查询参数和认证头。
- GUI 冒烟测试使用临时配置和本地 HTTP 服务，确认请求成功且卡片显示正常。

## 已知限制

- 尚未迁移添加/编辑/删除供应商和拖拽排序。
- 尚未实现托盘、开机启动、应用图标和安装器。
- 自动刷新在程序运行期间生效，没有系统休眠恢复后的补偿刷新。
- 当前只有 Windows 产物；macOS 需要单独适配字体、窗口和打包。