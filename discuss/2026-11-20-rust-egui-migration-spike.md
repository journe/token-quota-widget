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

## 第三轮：配置编辑与排序

本轮已完成：

- 添加、修改、删除供应商，保存后直接写入 `config.json` 并重新查询额度。
- 五类模板：DeepSeek、onetoken、z.ai Coding Plan、CPA 本地用量、自定义；默认值与 Kotlin 版一致。
- 编辑已有供应商时保留 id、位置和自定义 JSON 的额外映射字段。
- 新供应商 id 使用主机名 + API Key 后 4 位生成，冲突时自动追加序号。
- 卡片支持拖拽排序，也可从菜单选择“上移/下移”；排序立即落盘且不触发额度刷新。
- 删除前显示确认窗口。
- 配置不存在时允许直接“添加”创建配置。
- 修复 `package.ps1` 在 exe 被占用时可能继续打包旧文件的问题：现在检查 `cargo build` 退出码。

第三轮界面：

![配置编辑器](./2026-11-20-rust-egui-editor.png)

![双供应商查询结果](./2026-11-20-rust-egui-third-round.png)

GUI 冒烟验证：

- 本地 HTTP 服务收到两次 `GET /quota auth=present`。
- 两张卡片均为绿色成功状态，无红色错误。
- 点击“添加”可打开编辑器，模板与表单正常渲染。
- 通过界面新增供应商后，`config.json` 出现生成的 id `api-example-com-cdef`，随后自动刷新。

## 第三轮实测结果

| 产物 | 大小 |
|---|---:|
| Rust/egui exe | 5,433,856 字节，约 5.18 MiB |
| Rust/egui 便携 ZIP（含说明） | 2,801,106 字节，约 2.67 MiB |

exe SHA256：

```text
B1219B96B0E5486411296691DC26E56810D6B9917D1B1DAB45F7EE0E2CBFB57B
```

ZIP SHA256：

```text
FC515FBBB6E85DB9BA9541007122783C656CDF65B538ABFB80960E4F6494286E
```

相比 Compose Desktop 便携 ZIP（127.97 MB），体积约缩小 97.9%。

## 验证结果（第三轮）

```text
单元测试：66 passed
集成测试：2 passed（真实 HTTP 请求与 401 映射）
cargo fmt：通过
cargo clippy --all-targets -- -D warnings：通过
release 构建：成功
GUI 冒烟：双供应商成功、添加窗口与配置落盘验证通过
```

## 第四轮：应用图标与安装器

本轮已完成：

- 新增深色额度环形应用图标，包含 16、24、32、48、64、128、256 七个 ICO 尺寸和 256 PNG。
- `build.rs` 使用 `winresource` 将图标、文件说明、产品名、文件版本和原始文件名写入 exe。
- 窗口图标通过 `include_bytes!` 嵌入 256 PNG，exe、窗口和安装程序使用一致图标。
- 新增 Inno Setup 中文安装器，默认安装到 `%LOCALAPPDATA%\Programs\TokenQuotaWidget`，无需管理员权限。
- 安装器创建开始菜单快捷方式和卸载入口，桌面快捷方式默认不勾选；静默安装不会自动启动。
- 卸载会删除安装目录，但保留 `%APPDATA%\TokenQuotaWidget\config.json`。
- `package.ps1` 校验 Cargo 版本后同时生成便携 ZIP 和安装包，支持 `-SkipInstaller` 只生成 ZIP。
- 版本统一为 `0.4.0`，界面页脚同步显示 `Rust 0.4 · egui`。

图标预览：

![应用图标](./2026-11-20-rust-egui-icon.png)

## 第四轮实测结果

| 产物 | 大小 |
|---|---:|
| Rust/egui exe | 5,523,456 字节，约 5.27 MiB |
| Rust/egui 便携 ZIP（含说明） | 2,878,286 字节，约 2.74 MiB |
| Windows 安装包 | 4,375,461 字节，约 4.17 MiB |

相比第三轮，exe 增加 89,600 字节，ZIP 增加 77,180 字节，主要来自应用图标与 Windows 版本资源。安装包比便携 ZIP 大约 1.43 MiB，差额主要是 Inno Setup 安装引擎和卸载器。

exe SHA256：

```text
5A010188197C27EE7F565EFF6A5D747AAB7D5927C5381553DEF6141099BE3BAE
```

ZIP SHA256：

```text
62D4D14EA76B41A3411A0F8764B13F015A1F65052209D108A0C992579493C9CD
```

安装包 SHA256：

```text
8D782A6443B9E5D334A19494A4608245CD5109D7745F59FE28F107FCD661BE00
```

## 验证结果（第四轮）

```text
单元测试：66 passed
集成测试：2 passed（真实 HTTP 请求与 401 映射）
cargo fmt：通过
cargo clippy --all-targets -- -D warnings：通过
release 构建：成功
exe 资源：图标 32x32 可提取，FileVersion/ProductVersion 均为 0.4.0
安装器：静默安装、快捷方式、卸载器、卸载清理全部通过
GUI 冒烟：窗口标题“Token 额度面板 · Rust”，进程响应正常，可正常关闭
```
## 剩余工作

- 系统托盘、开机启动和窗口置顶。
- macOS 字体、窗口与打包适配。
- 休眠恢复后的补偿刷新和更细的刷新状态提示。
- 代码签名，减少 Windows SmartScreen 首次运行提示。