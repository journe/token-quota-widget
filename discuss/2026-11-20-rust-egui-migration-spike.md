# Rust/egui 迁移记录

## 目标

验证用 Rust + egui 替代 Compose Desktop 后，Windows 安装体积和界面效果是否达到预期，并逐步迁移核心额度查询能力。

分支：`codex/rust-egui-migration`  
工作区：`C:\Users\journ\.codex\worktrees\rust-egui-migration\token-quota-widget`

## 第一轮：可运行原型

- 新建独立 Rust 工程：`rust/`。
- 读取 `%APPDATA%\TokenQuotaWidget\config.json`，只使用供应商显示名，不显示 API Key。
- 配置不存在或传入 `--demo` 时展示演示卡片。
- 使用 egui 实现深色卡片、状态徽标、额度进度条和手动刷新交互。
- 中文字体优先加载 Windows 系统 `Deng.ttf`，不打进可执行文件。
- release 配置启用 LTO、单代码生成单元、strip 和 `panic = "abort"`。
- release 构建使用 Windows GUI 子系统，双击不弹控制台。

第一轮产物：

| 产物 | 大小 |
|---|---:|
| Compose Desktop 便携 ZIP | 127.97 MB |
| Rust/egui exe | 3,675,136 字节，约 3.50 MiB |
| Rust/egui ZIP | 1,942,504 字节，约 1.85 MiB |

第一轮界面：

![Rust/egui 原型界面](./2026-11-20-rust-egui-ui.png)

## 第二轮：核心查询迁移

本轮已完成：

- 配置模型对齐 Kotlin 版：刷新间隔、`baseUrl`、`endpoint`、`apiKey`、启用状态和自定义 JSON 映射路径。
- 配置归一化：1–60 分钟钳制、禁用供应商过滤、缺字段过滤、重复 id 过滤与校验。
- 领域模型与展示文本迁移：额度、金额、Token 数、套餐窗口、重置时间和错误状态。
- 四类供应商适配器：`onetoken`、`zai-coding-plan`、`cpa-token-usage`、`custom-json`。
- HTTP 客户端通过 trait 注入；测试使用 Fake Client，集成测试使用本地 TCP 服务器验证真实 `ureq` 请求。
- 后台线程并发刷新所有供应商，单个失败不影响其他卡片。
- 自动刷新读取配置间隔；刷新中忽略重复请求。
- “目录”按钮打开配置目录。
- 新增 `TOKENQUOTA_CONFIG` 环境变量，便于使用临时配置做冒烟测试。

第二轮界面与端到端测试：

![Rust/egui 真实查询界面](./2026-11-20-rust-egui-e2e.png)

端到端冒烟使用本地 HTTP 服务返回自定义 JSON。服务器收到：

```text
GET /quota auth=present
```

界面显示绿色成功状态，无错误卡片。

## 第二轮实测结果

| 产物 | 大小 |
|---|---:|
| Rust/egui exe | 5,230,592 字节，约 4.99 MiB |
| Rust/egui 便携 ZIP（含说明） | 2,703,574 字节，约 2.58 MiB |

exe SHA256：

```text
5F0A238848E2D7C266B9C5C08BFA4F08990C55AAC81FF7BE81E912D87AA506AA
```

ZIP SHA256：

```text
F84D62F77AB8D00BBBDB73B9E073F3B6883271243DF0802E01C7CA81DC3ACDD1
```

体积相比第一轮增加约 1.5 MiB，主要来自 `ureq`、`rustls` 和根证书；仍比 Compose Desktop 便携包小约 98%。

## 验证结果

```text
单元测试：40 passed
集成测试：2 passed（真实 HTTP 请求与 401 映射）
cargo fmt --check：通过
release 构建：成功
GUI 端到端冒烟：成功，进程响应，服务器收到认证请求
```

## 构建与运行

标准 Windows MSVC 环境：

```powershell
cd rust
cargo test
cargo run --release -- --demo
cargo build --release
.\package.ps1
```

本机验证环境使用临时 Rust GNU 工具链与 w64devkit 链接器，原因是未安装完整 MSVC Build Tools。CI 推荐直接使用 `windows-latest` 的 MSVC 工具链。

## 剩余工作

- 配置编辑：添加、修改、删除供应商。
- 供应商卡片拖拽排序。
- 系统托盘、开机启动和窗口置顶。
- 应用图标、版本资源和安装器。
- macOS 字体、窗口与打包适配。
- 休眠恢复后的补偿刷新和更细的刷新状态提示。