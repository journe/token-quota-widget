# 项目规则

- 与用户交流、编写文档、提交信息均使用简体中文。
- 正式文档放在 `docs/`，讨论稿放在 `discuss/`。
- Rust 源码文件不超过 400 行，Svelte/TypeScript 源码文件不超过 300 行，每层目录尽量不超过 8 个文件。
- UI 不包含网络请求、文件读写和 JSON 解析；这些逻辑放在 `rust/crates/core` 或 Tauri 命令层。
- 网络适配器必须通过构造函数注入 HTTP 客户端，便于测试。
- `m3-svelte` 组件必须遵循 Material 3 标准规范（尺寸、间距、排版、状态与动效），细节见 `docs/tauri.md`。
- 真实 API Key 禁止写入仓库、日志和测试输出。
- 验证命令：`cd rust; cargo test --workspace`、`cd rust/tauri; npm run check`、`npm run build`。
- 实现功能时先阅读 `docs/tauri.md`，保持 TDD 流程。
