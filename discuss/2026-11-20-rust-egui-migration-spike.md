# Rust/egui 迁移 Spike 记录

## 目标

验证用 Rust + egui 替代 Compose Desktop 后，Windows 安装体积和界面效果是否达到预期。

分支：`codex/rust-egui-migration`  
工作区：`C:\Users\journ\.codex\worktrees\rust-egui-migration\token-quota-widget`

## 本轮实现

- 新建独立 Rust 工程：`rust/`。
- 读取 `%APPDATA%\TokenQuotaWidget\config.json`，只使用供应商显示名，不显示 API Key。
- 配置不存在或传入 `--demo` 时展示 4 张演示卡片。
- 使用 egui 实现深色卡片、状态徽标、额度进度条和手动刷新交互。
- 中文字体优先加载 Windows 系统 `Deng.ttf`，不打进可执行文件。
- release 配置启用 LTO、单代码生成单元、strip 和 `panic = "abort"`。
- release 构建使用 Windows GUI 子系统，双击不弹控制台。

## 实测结果

| 产物 | 大小 |
|---|---:|
| Compose Desktop 便携 ZIP（上一实验） | 127.97 MB |
| Rust/egui exe | 3,675,136 字节，约 3.50 MiB |
| Rust/egui ZIP | 1,942,504 字节，约 1.85 MiB |

exe SHA256：

```text
6578EAF5F97C69E50E655B3E3B7653133206678B9EB7A9568129B5A59D2A3011
```

ZIP SHA256：

```text
9F39F759688C2D8E0CD9D57CBC73518CA93E0F48679929349F34A9C670869501
```

![Rust/egui 界面](./2026-11-20-rust-egui-ui.png)

## 构建与运行

标准 Windows MSVC 环境：

```powershell
cd rust
cargo test
cargo run --release -- --demo
cargo build --release
```

当前验证环境使用临时 Rust GNU 工具链与 w64devkit 链接器，原因是本机未安装完整 MSVC Build Tools。CI 推荐直接使用 `windows-latest` 的 MSVC 工具链。

## 限制

- 目前只验证 UI 和体积，尚未迁移网络适配器、配置编辑、拖拽排序、托盘和开机启动。
- 额度卡片使用演示数据；读取真实配置时显示“等待接入额度适配器”。
- 当前仅面向 Windows，未做 macOS 窗口和打包适配。
- 图标、签名、安装器和自动更新尚未实现。

## 结论

体积目标已经达到：Rust/egui 原型 ZIP 约 1.85 MB，远小于 Compose Desktop 的 127.97 MB。  
如果确认接受 egui 的视觉风格和后续迁移成本，可以进入完整功能迁移。