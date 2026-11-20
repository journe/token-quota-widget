# Rust / egui Windows 版

本目录记录 Token 额度面板的 Rust + egui 迁移实现。当前版本为 `0.3.0`，仅面向 Windows，目标是保留原 Compose Desktop 版的核心额度查询与配置编辑能力，同时显著降低安装体积。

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

## 配置编辑

- 点击顶部“添加”打开编辑器；默认模板为“自定义”，可切换五类模板。
- 模板会自动填充 Base URL、接口路径与 DeepSeek 的余额/币种映射。
- 编辑已有供应商时保留原 id 与位置；自定义映射中的 `usedPath`、`totalPath`、`currencyPath`、`expiresAtPath` 不会被覆盖。
- 新供应商 id 由主机名与 API Key 后 4 位生成，重复时追加 `-2`、`-3`。
- 保存、删除、排序都直接写入 `config.json`；保存失败时在编辑窗口或顶部提示错误。

## 构建与打包

```powershell
cd rust
cargo test
cargo fmt --check
cargo build --release
.\package.ps1
```

`package.ps1` 会在 `rust/target/release/` 下生成便携 ZIP，包含 exe 和使用说明；构建失败时会直接报错，避免把旧 exe 打进压缩包。

## 代码结构

```text
rust/src/
├── app.rs          窗口生命周期与 eframe 入口
├── app/            配置动作、刷新调度、打开目录
├── config.rs       配置解析、归一化与校验
├── main.rs         窗口入口
├── model.rs        UI 卡片展示模型
├── ui.rs           egui 主界面与拖拽排序
├── ui/             卡片、编辑/删除窗口、主题
├── editor/         供应商草稿、模板、配置写入与排序
├── domain/         领域模型与展示文本
└── provider/       HTTP 客户端、供应商适配器与仓库
```

约束：

- UI 不解析 JSON、不读写文件、不发网络请求。
- 供应商通过 `HttpClient` trait 注入 HTTP 客户端，测试使用 Fake Client。
- 添加/修改/删除/排序通过 `editor` 模块的纯函数处理，便于单元测试。
- 错误信息不包含 Authorization、API Key 或响应正文。

## 验证

- 单元测试 66 项，覆盖配置归一化、展示文本、四类供应商响应解析、错误映射、模板与 id 生成、添加/修改/删除/排序以及配置往返读写。
- 集成测试 2 项，使用本地 TCP 服务器验证真实 `ureq` 请求、查询参数和认证头。
- GUI 冒烟测试使用临时配置和本地 HTTP 服务：双供应商均返回成功，服务器收到带认证的 `GET /quota`，添加窗口可正常打开。

## 已知限制

- 尚未实现托盘、开机启动、应用图标和安装器。
- 自动刷新在程序运行期间生效，没有系统休眠恢复后的补偿刷新。
- 当前只有 Windows 产物；macOS 需要单独适配字体、窗口和打包。