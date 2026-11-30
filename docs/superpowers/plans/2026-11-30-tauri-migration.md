# Tauri 2 双端迁移实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在保留现有 egui Windows 版的前提下，新增 Tauri 2 + Svelte 5 壳，实现 Windows/macOS 双平台、托盘/菜单栏常驻和更完整的配置编辑能力。

**Architecture:** 先把 `rust/` 拆成 Cargo workspace：`crates/core` 承载无 UI 依赖的业务核心，`crates/egui-app` 保留现有 egui 壳。随后新增 `tauri/src-tauri` 依赖 core，提供 commands、事件、托盘与窗口管理；`tauri/src` 用 Svelte 5 复刻界面。

**Tech Stack:** Rust 2021、Tauri 2、Svelte 5、Vite、TypeScript、ureq、serde、chrono。

**Spec:** `docs/superpowers/specs/2026-11-30-tauri-migration-design.md`

## Global Constraints

- 所有交流、文档、提交信息使用简体中文。
- Rust 源文件不超过 400 行；每层目录不超过 8 个文件。
- UI 层不发起网络请求、不读写文件、不解析 JSON。
- 真实 API Key 禁止进入仓库、日志、测试输出和前端。
- 配置格式保持 camelCase，Windows 路径保持 `%APPDATA%\TokenQuotaWidget\config.json`。
- macOS 配置路径为 `~/Library/Application Support/TokenQuotaWidget/config.json`。
- 刷新间隔范围 1–60 分钟。
- 主窗口 420 × 760，最小 360 × 520，保留系统标题栏。
- 关闭窗口只隐藏；托盘菜单“退出”才结束进程。
- macOS 使用 `ActivationPolicy::Accessory` 隐藏 Dock 图标。
- 事件名：`quota://refresh-started`、`quota://refreshed`、`quota://config-changed`、`quota://notice`。
- 命令名：`get_app_view`、`refresh_now`、`add_provider`、`update_provider`、`delete_provider`、`reorder_provider`、`set_refresh_interval`、`open_config_folder`、`get_provider_templates`、`get_app_info`。
- CSP：`default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'`。
- 主题色：BG `#0f1318`、SURFACE `#182029`、CARD `#1c2631`、BORDER `#323e4c`、TRACK `#2c3642`、TEXT `#eef2f6`、MUTED `#919dab`、GREEN `#5cdb95`、AMBER `#ffc45c`、RED `#ff7a7a`。
- 现有测试基线 66 项单元测试 + 2 项集成测试，迁移中必须保持通过。
- 验证命令：`cargo test`、`cargo test --workspace`、`npm run check`、`npm run build`、`npm run tauri build`。

## Review Focus

- 编辑已有供应商且 API Key 留空时，是否保留旧密钥而不是清空。
- 托盘刷新、窗口隐藏时，前端状态是否通过事件保持同步。
- macOS Accessory 模式下，窗口显示、聚焦和单实例恢复是否正常。
- 关闭窗口是否真正隐藏，托盘“退出”是否绕过关闭拦截。
- 双 UI 共用配置时，后写覆盖先写是否有明确提示和可恢复路径。

---

### Task 1: 拆分 Cargo workspace，保留 egui 版基线

**Files:**
- Create: `rust/Cargo.toml`（改为 workspace 根）
- Create: `rust/crates/core/Cargo.toml`
- Create: `rust/crates/egui-app/Cargo.toml`
- Move: `rust/src/{config.rs,domain,editor,model.rs,model_tests.rs,provider,lib.rs}` → `rust/crates/core/src/`
- Move: `rust/src/{main.rs,app.rs,app,ui.rs,ui}` → `rust/crates/egui-app/src/`
- Move: `rust/build.rs` → `rust/crates/egui-app/build.rs`
- Move: `rust/tests/live_http.rs` → `rust/crates/core/tests/live_http.rs`
- Modify: `rust/package.ps1`、`rust/installer.ps1`、`rust/.vscode/tasks.json`、`rust/.vscode/launch.json`、`.gitignore`

**Interfaces:**
- Produces: crate `token-quota-core`（lib `token_quota_core`），crate `token-quota-egui`（bin `token-quota-rust`）。
- Produces: `rust/target/release/token-quota-rust.exe` 路径不变。

- [ ] **Step 1: 用 `git mv` 按上表移动文件，保留历史**

```powershell
cd F:\codeprojects\token-quota-widget
New-Item -ItemType Directory -Force rust\crates\core\src, rust\crates\egui-app\src | Out-Null
git mv rust\src\config.rs rust\crates\core\src\config.rs
git mv rust\src\domain rust\crates\core\src\domain
git mv rust\src\editor rust\crates\core\src\editor
git mv rust\src\model.rs rust\crates\core\src\model.rs
git mv rust\src\model_tests.rs rust\crates\core\src\model_tests.rs
git mv rust\src\provider rust\crates\core\src\provider
git mv rust\src\lib.rs rust\crates\core\src\lib.rs
git mv rust\src\main.rs rust\crates\egui-app\src\main.rs
git mv rust\src\app.rs rust\crates\egui-app\src\app.rs
git mv rust\src\app rust\crates\egui-app\src\app
git mv rust\src\ui.rs rust\crates\egui-app\src\ui.rs
git mv rust\src\ui rust\crates\egui-app\src\ui
git mv rust\build.rs rust\crates\egui-app\build.rs
git mv rust\tests rust\crates\core\tests
```

- [ ] **Step 2: 写三个 Cargo.toml**

`rust/Cargo.toml` 只保留 workspace 与 release profile：

```toml
[workspace]
members = ["crates/core", "crates/egui-app"]
default-members = ["crates/core", "crates/egui-app"]
resolver = "2"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
panic = "abort"
```

`rust/crates/core/Cargo.toml`：package `token-quota-core`，依赖 `chrono`、`serde`、`serde_json`、`ureq`，版本与现有 `rust/Cargo.toml` 一致。

`rust/crates/egui-app/Cargo.toml`：package `token-quota-egui`，显式 `[[bin]] name = "token-quota-rust" path = "src/main.rs"`；依赖 `token-quota-core = { path = "../core" }`、`eframe = { version = "0.31", default-features = false, features = ["glow", "default_fonts"] }`、`egui = "0.31"`；build-dependencies 保留 `winresource = "0.1"`。

- [ ] **Step 3: 修正 crate 引用与资源路径**

- core 内部 `use crate::...` 不变；egui 壳中所有 `token_quota_rust::` 替换为 `token_quota_core::`。
- `crates/core/tests/live_http.rs` 的 `token_quota_rust::` 替换为 `token_quota_core::`。
- `crates/egui-app/src/main.rs` 的 `include_bytes!("../assets/icon-256.png")` 改为 `include_bytes!("../../../assets/icon-256.png")`。
- `crates/egui-app/build.rs` 中图标路径改为 `../../assets/app.ico`。
- `package.ps1`、`installer.ps1` 的 `cargo build --release` 改为 `cargo build --release -p token-quota-egui`；产物仍取 `rust/target/release/token-quota-rust.exe`。
- `.vscode` 中测试/Clippy 任务增加 `-p token-quota-egui` 或改为 workspace 默认成员。
- `.gitignore` 增加 `rust/tauri/node_modules/`、`rust/tauri/dist/`、`rust/tauri/src-tauri/target/`。

- [ ] **Step 4: 运行基线验证**

```powershell
cd F:\codeprojects\token-quota-widget\rust
cargo test
cargo build --release -p token-quota-egui
```

Expected：66 项单元测试 + 2 项集成测试全部通过；release 构建生成 `target/release/token-quota-rust.exe`。

- [ ] **Step 5: 提交**

```powershell
git add -A
git commit -m "refactor: 拆分 core 与 egui workspace" -m "- 将业务核心迁移到 token-quota-core
- 保留 token-quota-egui 与原有 exe 名称
- 现有测试与 Windows release 构建通过"
```

---

### Task 2: core 支持跨平台配置路径

**Files:**
- Modify: `rust/crates/core/src/config.rs`
- Test: `rust/crates/core/src/config.rs` 内 `#[cfg(test)] mod tests`

**Interfaces:**
- Produces: `pub enum Platform { Windows, MacOs, Unix }`
- Produces: `pub fn config_root_from(platform: Platform, env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf>`
- Produces: `pub fn default_config_path_from(platform: Platform, env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf>`
- Produces: `pub fn config_root() -> Option<PathBuf>` 与 `pub fn default_config_path() -> Option<PathBuf>`，行为分别调用上述纯函数。

- [ ] **Step 1: 写失败测试**

在 `config.rs` 测试模块增加：

```rust
fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
    let map = pairs.iter().map(|(k, v)| (k.to_string(), OsString::from(v))).collect::<std::collections::HashMap<_, _>>();
    move |key| map.get(key).cloned()
}

#[test]
fn config_root_uses_appdata_on_windows() {
    let root = config_root_from(Platform::Windows, env(&[("APPDATA", r"C:\Users\me\AppData\Roaming")])).unwrap();
    assert_eq!(root, PathBuf::from(r"C:\Users\me\AppData\Roaming\TokenQuotaWidget"));
}

#[test]
fn config_root_uses_application_support_on_macos() {
    let root = config_root_from(Platform::MacOs, env(&[("HOME", "/Users/me")])).unwrap();
    assert_eq!(root, PathBuf::from("/Users/me/Library/Application Support/TokenQuotaWidget"));
}

#[test]
fn config_root_uses_xdg_on_unix() {
    let root = config_root_from(Platform::Unix, env(&[("XDG_CONFIG_HOME", "/home/me/.config")])).unwrap();
    assert_eq!(root, PathBuf::from("/home/me/.config/token-quota-widget"));
}

#[test]
fn config_root_falls_back_to_home_config_on_unix() {
    let root = config_root_from(Platform::Unix, env(&[("HOME", "/home/me")])).unwrap();
    assert_eq!(root, PathBuf::from("/home/me/.config/token-quota-widget"));
}

#[test]
fn config_path_env_override_wins() {
    let path = default_config_path_from(Platform::Windows, env(&[("TOKENQUOTA_CONFIG", r"C:\temp\c.json"), ("APPDATA", r"C:\Users\me\AppData\Roaming")])).unwrap();
    assert_eq!(path, PathBuf::from(r"C:\temp\c.json"));
}
```

- [ ] **Step 2: 运行确认失败**

```powershell
cargo test -p token-quota-core config_root_
cargo test -p token-quota-core config_path_env_override_wins
```

Expected：编译失败或测试失败，提示函数/枚举不存在。

- [ ] **Step 3: 实现纯函数并替换现有 APPDATA 逻辑**

```rust
pub fn config_root_from(platform: Platform, env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf>
pub fn default_config_path_from(platform: Platform, env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf>
```

规则：`TOKENQUOTA_CONFIG` 优先；Windows 用 `APPDATA`；macOS 用 `HOME/Library/Application Support`；Unix 用 `XDG_CONFIG_HOME`，缺失时 `HOME/.config`。`config_root()` 用 `cfg!(target_os = "windows")` / `cfg!(target_os = "macos")` 选择平台并传 `std::env::var_os`。

- [ ] **Step 4: 运行通过并确认原 Windows 行为不变**

```powershell
cargo test -p token-quota-core
```

Expected：全部通过；Windows 默认路径仍为 `%APPDATA%\TokenQuotaWidget\config.json`。

- [ ] **Step 5: 提交**

```powershell
git add rust/crates/core/src/config.rs
git commit -m "feat: 支持 macOS 与 Unix 配置路径" -m "- 抽出可测试的平台路径解析
- Windows 路径保持兼容
- 新增 macOS Application Support 与 XDG 回退"
```

---

### Task 3: core 暴露模板默认值与 ProviderConfig upsert

**Files:**
- Modify: `rust/crates/core/src/editor/draft.rs`
- Modify: `rust/crates/core/src/editor/apply.rs`
- Modify: `rust/crates/core/src/editor/mod.rs`
- Test: `rust/crates/core/src/editor/draft_tests.rs`、`rust/crates/core/src/editor/apply_tests.rs`

**Interfaces:**
- Produces: `pub struct TemplateDefaults { pub base_url: String, pub endpoint: String, pub mapping: CustomJsonMapping }`
- Produces: `impl ProviderTemplate { pub fn defaults(self) -> TemplateDefaults }`
- Produces: `pub fn upsert_config(providers: &[ProviderConfig], provider: ProviderConfig, editing_id: Option<&str>) -> Result<Vec<ProviderConfig>, &'static str>`
- 保持：`upsert_provider` 行为不变，内部改为调用 `upsert_config`。

- [ ] **Step 1: 写失败测试**

`draft_tests.rs`：

```rust
#[test]
fn template_defaults_match_provider_presets() {
    let deepseek = ProviderTemplate::DeepSeek.defaults();
    assert_eq!(deepseek.base_url, "https://api.deepseek.com");
    assert_eq!(deepseek.endpoint, "/user/balance");
    assert_eq!(deepseek.mapping.remaining_path.as_deref(), Some("balance_infos.0.total_balance"));
    assert_eq!(ProviderTemplate::CpaTokenUsage.defaults().base_url, "http://127.0.0.1:8317");
}
```

`apply_tests.rs`：

```rust
#[test]
fn upsert_config_generates_id_and_keeps_editing_id() {
    let existing = vec![ProviderConfig { id: "old".into(), name: "旧".into(), base_url: "https://a.example.com".into(), api_key: "key-abcd".into(), ..ProviderConfig::default() }];
    let new_provider = ProviderConfig { name: "新".into(), base_url: "https://b.example.com".into(), api_key: "key-wxyz".into(), ..ProviderConfig::default() };
    let added = upsert_config(&existing, new_provider, None).unwrap();
    assert_eq!(added.len(), 2);
    assert_eq!(added[1].id, "b-example-com-wxyz");
    let edited = ProviderConfig { id: "ignored".into(), name: "改名".into(), ..added[0].clone() };
    let updated = upsert_config(&added, edited, Some("old")).unwrap();
    assert_eq!(updated[0].id, "old");
    assert_eq!(updated[0].name, "改名");
}

#[test]
fn upsert_config_rejects_duplicate_id() {
    let existing = vec![ProviderConfig { id: "dup".into(), ..ProviderConfig::default() }];
    let provider = ProviderConfig { id: "dup".into(), ..ProviderConfig::default() };
    assert!(upsert_config(&existing, provider, None).is_err());
}
```

- [ ] **Step 2: 运行确认失败**

```powershell
cargo test -p token-quota-core template_defaults_match_provider_presets
cargo test -p token-quota-core upsert_config_
```

Expected：编译失败，提示 `defaults` / `upsert_config` 不存在。

- [ ] **Step 3: 实现**

- `TemplateDefaults` 与 `ProviderTemplate::defaults()` 复用现有私有 `base_url`、`endpoint`、`default_mapping`。
- `upsert_config` 抽出 `upsert_provider` 中“编辑保留 id / 新增生成 id / 重复校验”的逻辑；不负责 `is_complete` 校验。
- `upsert_provider` 先校验 `draft.is_complete()`，再调用 `upsert_config(providers, draft.to_provider(), editing_id)`。
- `editor/mod.rs` 导出 `TemplateDefaults` 与 `upsert_config`。

- [ ] **Step 4: 运行通过**

```powershell
cargo test -p token-quota-core
```

Expected：全部通过。

- [ ] **Step 5: 提交**

```powershell
git add rust/crates/core/src/editor
git commit -m "feat: 暴露模板默认值与配置级 upsert" -m "- 供 Tauri 编辑器复用五类模板
- 抽出基于 ProviderConfig 的新增/修改逻辑
- 保持现有 ProviderDraft 行为与测试"
```

---

### Task 4: Tauri 2 + Svelte 5 脚手架

**Files:**
- Create: `rust/tauri/package.json`、`vite.config.ts`、`tsconfig.json`、`index.html`
- Create: `rust/tauri/src/main.ts`、`rust/tauri/src/App.svelte`
- Create: `rust/tauri/src-tauri/Cargo.toml`、`build.rs`
- Create: `rust/tauri/src-tauri/tauri.conf.json`
- Create: `rust/tauri/src-tauri/capabilities/default.json`
- Create: `rust/tauri/src-tauri/src/main.rs`、`lib.rs`
- Create: `rust/tauri/src-tauri/icons/`（由 tauri icon 生成）
- Modify: `rust/Cargo.toml`（members 增加 `tauri/src-tauri`）

**Interfaces:**
- Produces: `token_quota_tauri_lib::run()`。
- Produces: 前端开发端口 `http://localhost:1420`。

- [ ] **Step 1: 创建前端工程**

`package.json` scripts：

```json
{
  "dev": "vite",
  "build": "vite build",
  "check": "svelte-check --tsconfig ./tsconfig.json",
  "tauri": "tauri"
}
```

依赖：`@tauri-apps/api ^2`；开发依赖：`svelte ^5`、`@sveltejs/vite-plugin-svelte`、`vite`、`typescript`、`svelte-check`、`@tauri-apps/cli ^2`。以安装时最新稳定版为准并提交 `package-lock.json`。

`vite.config.ts` 固定端口 1420、`strictPort: true`、`clearScreen: false`。

- [ ] **Step 2: 创建 Tauri 壳**

`rust/Cargo.toml` 的 `members` 增加 `"tauri/src-tauri"`，`default-members` 保持不变。

`src-tauri/Cargo.toml`：package `token-quota-tauri`，`[lib] name = "token_quota_tauri_lib"`，`crate-type = ["staticlib", "cdylib", "rlib"]`；依赖 `tauri = { version = "2", features = ["tray-icon"] }`、`serde`、`serde_json`、`token-quota-core = { path = "../../crates/core" }`；build-dependencies `tauri-build = "2"`。

`src-tauri/src/main.rs` 设置 Windows GUI 子系统并调用 `token_quota_tauri_lib::run()`；`lib.rs` 提供最小 builder，加载 `tauri.conf.json`。

`tauri.conf.json` 关键值：identifier `com.tokenquota.widget`、productName `Token 额度面板`、version `0.5.0`、窗口 420×760、min 360×520、CSP 使用全局约束中的值；`build.beforeDevCommand` 为 `npm run dev`、`build.beforeBuildCommand` 为 `npm run build`、`build.devUrl` 为 `http://localhost:1420`、`build.frontendDist` 为 `../dist`；开发阶段 `app.withGlobalTauri` 设为 `true`，Task 12 打包前关闭。

`capabilities/default.json` 只声明 `core:default`。

- [ ] **Step 3: 生成图标并安装依赖**

```powershell
cd F:\codeprojects\token-quota-widget\rust\tauri
npm install
npx tauri icon ..\..\assets\icon-256.png
```

若 tauri icon 提示源图尺寸不足，用 `rust/tools/generate_icon.py` 生成 1024×1024 PNG 后重试，并把新源图纳入 `assets/`。

- [ ] **Step 4: 验证空窗口**

```powershell
cd F:\codeprojects\token-quota-widget\rust
cargo check -p token-quota-tauri
cd tauri
npm run check
npm run build
npm run tauri dev
```

Expected：`cargo check` 与前端构建通过；`tauri dev` 打开空白深色窗口，无控制台报错。

- [ ] **Step 5: 提交**

```powershell
git add rust/Cargo.toml rust/tauri .gitignore
git commit -m "feat: 增加 Tauri 2 与 Svelte 5 脚手架" -m "- 新增 token-quota-tauri crate 与前端工程
- 配置窗口、CSP 与最小 capabilities
- 空窗口可在 Windows 启动"
```

---

### Task 5: DTO 与 API Key 脱敏

**Files:**
- Create: `rust/tauri/src-tauri/src/dto.rs`
- Modify: `rust/tauri/src-tauri/src/lib.rs`（`pub mod dto;`）
- Test: `rust/tauri/src-tauri/src/dto.rs` 内 `#[cfg(test)] mod tests`

**Interfaces:**
- Produces: `AppViewDto`、`CardDto`、`ProviderViewDto`、`ProviderDraftDto`、`TemplateDto`，全部 `serde::Serialize`/`Deserialize`，字段 camelCase。
- Produces: `AppViewDto::from_state(state: &AppState, refresh_interval_minutes: i64) -> AppViewDto`。
- Produces: `ProviderViewDto::from_config(config: &ProviderConfig) -> ProviderViewDto`。
- Produces: `TemplateDto::from_template(template: ProviderTemplate) -> TemplateDto`。

- [ ] **Step 1: 写失败测试**

```rust
#[test]
fn provider_view_never_serializes_api_key() {
    let provider = ProviderConfig { api_key: "super-secret-key".into(), ..ProviderConfig::default() };
    let json = serde_json::to_string(&ProviderViewDto::from_config(&provider)).unwrap();
    assert!(!json.contains("super-secret-key"));
    assert!(!json.contains("apiKey"));
}

#[test]
fn card_status_maps_to_lowercase_string() { /* Success -> "success" */ }

#[test]
fn template_dto_exposes_deepseek_defaults() { /* type/baseUrl/endpoint/mapping 正确 */ }
```

- [ ] **Step 2: 运行确认失败**

```powershell
cargo test -p token-quota-tauri dto::
```

Expected：编译失败，提示 DTO 类型不存在。

- [ ] **Step 3: 实现 DTO**

字段按 Spec 第 7.1 节。`ProviderViewDto` 只包含 `has_api_key: bool`，不包含 `api_key`。`ProviderDraftDto.api_key` 为 `Option<String>`，只用于入参。`CardDto.status` 映射为 `"success" | "loading" | "error"`。

- [ ] **Step 4: 运行通过**

```powershell
cargo test -p token-quota-tauri dto::
```

Expected：全部通过；序列化结果不含密钥字段。

- [ ] **Step 5: 提交**

```powershell
git add rust/tauri/src-tauri/src/dto.rs rust/tauri/src-tauri/src/lib.rs
git commit -m "feat: 增加 Tauri DTO 与密钥脱敏" -m "- 定义前端视图、草稿与模板 DTO
- ProviderViewDto 只暴露 hasApiKey
- 增加序列化不含密钥的测试"
```

---

### Task 6: QuotaService 与密钥保留

**Files:**
- Create: `rust/tauri/src-tauri/src/service/mod.rs`
- Create: `rust/tauri/src-tauri/src/service/draft.rs`
- Create: `rust/tauri/src-tauri/src/service/refresh.rs`
- Create: `rust/tauri/src-tauri/src/service/events.rs`
- Test: 各文件内 `#[cfg(test)] mod tests` 或 `service/tests.rs`
- Modify: `rust/tauri/src-tauri/src/lib.rs`（`pub mod service;`）

**Interfaces:**
- Produces: `pub enum ServiceEvent { RefreshStarted, Refreshed(AppViewDto), ConfigChanged(AppViewDto), Notice(String) }`
- Produces: `pub trait EventSink: Send + Sync { fn emit(&self, event: ServiceEvent); }`
- Produces: `pub type RefreshFn = Arc<dyn Fn(&WidgetConfig) -> Vec<QuotaSnapshot> + Send + Sync>;`
- Produces: `QuotaService::new(config_path: PathBuf) -> Self`（生产刷新函数用 `QuotaRepository` + `UreqClient`）
- Produces: `QuotaService::with_refresh_fn(config_path: PathBuf, refresh: RefreshFn) -> Self`（测试注入）
- Produces: `fn load(&self) -> AppViewDto`、`fn refresh(&self, sink: &dyn EventSink) -> bool`、`fn add_provider(&self, draft: ProviderDraftDto, sink: &dyn EventSink) -> Result<AppViewDto, String>`
- Produces: `fn update_provider(&self, draft: ProviderDraftDto, sink: &dyn EventSink) -> Result<AppViewDto, String>`
- Produces: `fn delete_provider(&self, id: &str, sink: &dyn EventSink) -> Result<AppViewDto, String>`
- Produces: `fn reorder_provider(&self, from: usize, to: usize, sink: &dyn EventSink) -> Result<AppViewDto, String>`
- Produces: `fn set_refresh_interval(&self, minutes: i64, sink: &dyn EventSink) -> Result<AppViewDto, String>`
- Produces: `fn templates(&self) -> Vec<TemplateDto>`
- Produces: `fn config_path(&self) -> &Path`
- Produces: `fn resolve_draft(draft: &ProviderDraftDto, existing: Option<&ProviderConfig>) -> Result<ProviderConfig, String>`（纯函数，可单测）
- Produces: `pub fn validate_interval(minutes: i64) -> Result<(), String>`，错误文案固定为 `刷新间隔需在 1–60 分钟之间`。

- [ ] **Step 1: 写失败测试**

```rust
#[test]
fn empty_key_keeps_existing_secret() {
    let existing = ProviderConfig { id: "one".into(), api_key: "old-secret".into(), ..ProviderConfig::default() };
    let draft = ProviderDraftDto { id: Some("one".into()), name: "One".into(), provider_type: "onetoken".into(), base_url: "https://api.example.com".into(), endpoint: "/q".into(), api_key: Some(String::new()), enabled: Some(true), mapping: Default::default() };
    assert_eq!(resolve_draft(&draft, Some(&existing)).unwrap().api_key, "old-secret");
}

#[test]
fn empty_key_rejects_new_provider() {
    let draft = ProviderDraftDto { id: None, name: "One".into(), provider_type: "onetoken".into(), base_url: "https://api.example.com".into(), endpoint: "/q".into(), api_key: None, enabled: Some(true), mapping: Default::default() };
    assert_eq!(resolve_draft(&draft, None).unwrap_err(), "请填写 API Key");
}

#[test]
fn validate_interval_rejects_out_of_range() {
    assert_eq!(validate_interval(0).unwrap_err(), "刷新间隔需在 1–60 分钟之间");
    assert_eq!(validate_interval(61).unwrap_err(), "刷新间隔需在 1–60 分钟之间");
    assert!(validate_interval(1).is_ok());
    assert!(validate_interval(60).is_ok());
}

#[test]
fn refresh_is_not_reentrant() {
    // 注入阻塞的 RefreshFn；第一次 refresh 返回 true，第二次返回 false；释放阻塞后第一次完成。
}

#[test]
fn load_uses_given_config_path() {
    let path = std::env::temp_dir().join("tqw-service-test").join("config.json");
    let service = QuotaService::with_refresh_fn(path.clone(), Arc::new(|_| Vec::new()));
    assert_eq!(service.config_path(), path);
    assert_eq!(service.load().config_path, path.display().to_string());
}
```

- [ ] **Step 2: 运行确认失败**

```powershell
cargo test -p token-quota-tauri service::
```

Expected：编译失败，提示服务与函数不存在。

- [ ] **Step 3: 实现服务**

- `QuotaService` 持有 `config_path`、`RwLock<WidgetConfig>`、`RwLock<AppState>`、`AtomicBool refreshing`、`Mutex<Instant> last_refresh`、`RefreshFn`。
- 启动时调用 `load_config`；`NotFound` 使用默认配置；其他错误记录到 `AppState::config_error`。
- `resolve_draft` 规则：编辑时 `api_key` 为空则沿用 `existing.api_key`；新增时为空返回 `Err("请填写 API Key")`；编辑时 existing 不存在返回 `Err("供应商不存在，可能已被删除")`。
- 保存统一走 `save_config` + `upsert_config` / `remove_provider` / `move_provider`，成功后更新 `AppState` 并发出 `ConfigChanged`。
- `refresh` 用 `compare_exchange` 防重入；用 `std::thread::spawn` 调用 `RefreshFn`，完成后更新 `AppState::apply_snapshots`、`finish_refresh`，发出 `Refreshed`。
- 测试注入 `RefreshFn` 时不启动 Tauri。

- [ ] **Step 4: 运行通过**

```powershell
cargo test -p token-quota-tauri service::
cargo test -p token-quota-core
```

Expected：全部通过。

- [ ] **Step 5: 提交**

```powershell
git add rust/tauri/src-tauri/src/service rust/tauri/src-tauri/src/lib.rs
git commit -m "feat: 增加 Tauri 额度服务层" -m "- 复用 core 的配置、刷新与编辑逻辑
- 编辑时空 API Key 保留旧密钥
- 增加刷新防重入与事件抽象"
```

---

### Task 7: Commands、事件与自动刷新接线

**Files:**
- Create: `rust/tauri/src-tauri/src/commands/mod.rs`
- Create: `rust/tauri/src-tauri/src/commands/quota.rs`
- Create: `rust/tauri/src-tauri/src/commands/config.rs`
- Create: `rust/tauri/src-tauri/src/commands/app.rs`
- Create: `rust/tauri/src-tauri/src/state.rs`
- Create: `rust/tauri/src-tauri/src/auto_refresh.rs`
- Modify: `rust/tauri/src-tauri/src/lib.rs`
- Modify: `rust/tauri/src-tauri/Cargo.toml`（增加 `tokio = { version = "1", features = ["time"] }`）

**Interfaces:**
- Produces: 全局 `AppStateHandle = tauri::State<'_, Arc<QuotaService>>`。
- Produces: 十个命令，签名与 Spec 第 8.2 节一致。
- Produces: `spawn_auto_refresh(app: AppHandle, service: Arc<QuotaService>)`，每 30 秒检查一次。
- Produces: `TauriEventSink` 实现 `EventSink`，把 `ServiceEvent` 映射为 Spec 中的四个事件名。

- [ ] **Step 1: 实现命令与事件适配**

- `get_app_view` 调 `service.load()`。
- `refresh_now` 调 `service.refresh(&sink)`，返回 `{ "started": bool }`。
- `add_provider` / `update_provider` 分别调用 service；`update_provider` 要求 `draft.id` 存在。
- `delete_provider`、`reorder_provider`、`set_refresh_interval` 直接转发。
- `open_config_folder`：Windows 用 `explorer`，macOS 用 `open`，Linux 用 `xdg-open`；先 `create_dir_all`。
- `get_provider_templates` 调 `service.templates()`。
- `get_app_info` 返回 `{ version, configPath }`，版本取 `env!("CARGO_PKG_VERSION")`。
- `TauriEventSink` 用 `app.emit(event_name, payload)`；错误忽略或转 `Notice`。

- [ ] **Step 2: 接入 builder**

`lib.rs` 的 `run()`：

```rust
let config_path = token_quota_core::config::default_config_path()
    .unwrap_or_else(|| PathBuf::from("config.json"));
let service = Arc::new(QuotaService::new(config_path));
tauri::Builder::default()
    .manage(Arc::clone(&service))
    .setup(move |app| { spawn_auto_refresh(app.handle().clone(), Arc::clone(&service)); Ok(()) })
    .invoke_handler(tauri::generate_handler![/* 十个命令 */])
    .run(tauri::generate_context!())
    .expect("Tauri 应用启动失败");
```

- [ ] **Step 3: 验证编译与命令注册**

```powershell
cd F:\codeprojects\token-quota-widget\rust
cargo check -p token-quota-tauri
```

Expected：编译通过；所有命令在 `generate_handler!` 中注册。

- [ ] **Step 4: 手工验证**

```powershell
cd tauri
npm run tauri dev
```

在 DevTools 控制台依次调用：

```js
await window.__TAURI__.core.invoke('get_app_view')
await window.__TAURI__.core.invoke('refresh_now')
await window.__TAURI__.core.invoke('get_provider_templates')
```

Expected：返回结构字段为 camelCase；`refresh_now` 返回 `{ started: true }` 并在完成后收到 `quota://refreshed` 事件。

- [ ] **Step 5: 提交**

```powershell
git add rust/tauri/src-tauri/src
git commit -m "feat: 接入 Tauri commands 与自动刷新" -m "- 注册十个前后端命令
- 事件适配器映射四个 quota 事件
- 后台每 30 秒检查自动刷新间隔"
```

---

### Task 8: 托盘、窗口与单实例

**Files:**
- Create: `rust/tauri/src-tauri/src/tray.rs`
- Create: `rust/tauri/src-tauri/src/window.rs`
- Modify: `rust/tauri/src-tauri/src/lib.rs`
- Modify: `rust/tauri/src-tauri/Cargo.toml`（增加 `tauri-plugin-single-instance = "2"`）
- Modify: `rust/tauri/src-tauri/tauri.conf.json`（托盘图标与窗口配置）

**Interfaces:**
- Produces: `setup_tray(app: &AppHandle) -> tauri::Result<()>`。
- Produces: `show_main(app: &AppHandle)`、`hide_main(app: &AppHandle)`、`toggle_main(app: &AppHandle)`。
- Produces: 菜单 ID 常量：`tray.show`、`tray.refresh`、`tray.open-config`、`tray.quit`。

- [ ] **Step 1: 实现窗口行为**

- `show_main`：`get_webview_window("main")`，`show()`、`unminimize()`、`set_focus()`。
- `hide_main`：`window.hide()`。
- `toggle_main`：`is_visible()` 为真则隐藏，否则显示。
- `on_window_event` 处理 `CloseRequested { api, .. }`：`api.prevent_close()` 后 `hide()`。
- 托盘“退出”设置退出标记并调用 `app.exit(0)`，避免触发关闭拦截。

- [ ] **Step 2: 实现托盘菜单**

菜单项顺序：显示/隐藏、立即刷新、打开配置目录、分隔线、退出。点击处理：

- 显示/隐藏：`toggle_main`。
- 立即刷新：调 `service.refresh(&sink)`。
- 打开配置目录：复用 Task 7 的打开目录函数。
- 退出：`app.exit(0)`。

Windows 左键单击托盘切换窗口；macOS 左右键都弹出菜单。

- [ ] **Step 3: macOS 菜单栏模式与单实例**

```rust
#[cfg(target_os = "macos")]
app.set_activation_policy(tauri::ActivationPolicy::Accessory);
```

`tauri-plugin-single-instance` 必须第一个注册；回调中调用 `show_main`。

托盘图标：macOS 使用 `icons/tray.png` 并 `set_icon_as_template(true)`；Windows 使用 `icons/icon.ico` 或 32px PNG。

- [ ] **Step 4: 双平台手工验证**

Windows：

- 关闭窗口后进程仍在，托盘可恢复。
- 托盘刷新后窗口内容更新。
- 第二次启动聚焦已有窗口。
- 托盘退出后进程消失。

macOS（需 Mac 构建机）：

- Dock 无图标，菜单栏有单色图标。
- 菜单显示/隐藏、刷新、打开配置目录、退出均可用。
- 深浅模式下图标可见。

- [ ] **Step 5: 提交**

```powershell
git add rust/tauri/src-tauri
git commit -m "feat: 增加托盘、关闭隐藏与单实例" -m "- Windows 托盘常驻并支持刷新/退出
- macOS 使用 Accessory 隐藏 Dock 图标
- 第二次启动聚焦已有窗口"
```

---

### Task 9: 前端类型、API 与状态

**Files:**
- Create: `rust/tauri/src/lib/types.ts`
- Create: `rust/tauri/src/lib/api.ts`
- Create: `rust/tauri/src/lib/events.ts`
- Create: `rust/tauri/src/lib/view.svelte.ts`
- Modify: `rust/tauri/src/App.svelte`

**Interfaces:**
- Produces: `AppView`、`Card`、`ProviderView`、`ProviderDraft`、`Template` 类型，字段与 Task 5 DTO 一致。
- Produces: `api.getAppView()` 等十个函数，返回 Promise。
- Produces: `events.onRefreshed(handler)` 等四个订阅函数，返回 `UnlistenFn`。
- Produces: `createViewState()`，包含 `view`、`loading`、`error`、`load()`、`apply(view)`、`start()`、`dispose()`。

- [ ] **Step 1: 写类型与 API 封装**

`api.ts` 统一 `invoke`，命令名使用全局约束中的十个名称。`events.ts` 统一 `listen`，事件名使用四个 `quota://` 名称。

`view.svelte.ts` 使用 Svelte 5 runes：

```ts
let view = $state<AppView | null>(null);
let loading = $state(true);
let error = $state<string | null>(null);
```

`start()` 先 `load()`，再注册四个事件；`dispose()` 依次调用 unlisten。

- [ ] **Step 2: 临时渲染验证**

`App.svelte` 先渲染标题、刷新中状态和卡片数量，用于确认 IPC 通路。

- [ ] **Step 3: 运行检查**

```powershell
cd F:\codeprojects\token-quota-widget\rust\tauri
npm run check
npm run build
npm run tauri dev
```

Expected：类型检查与构建通过；窗口显示真实配置的卡片数量；无控制台错误。

- [ ] **Step 4: 提交**

```powershell
git add rust/tauri/src
git commit -m "feat: 增加前端 API 与状态层" -m "- 对齐 Tauri DTO 的 TypeScript 类型
- 封装十个命令与四个事件
- Svelte 5 runes 管理视图状态"
```

---

### Task 10: 前端主界面与主题

**Files:**
- Create: `rust/tauri/src/styles/tokens.css`
- Create: `rust/tauri/src/styles/app.css`
- Create: `rust/tauri/src/components/Header.svelte`
- Create: `rust/tauri/src/components/ProviderCard.svelte`
- Create: `rust/tauri/src/components/QuotaRows.svelte`
- Create: `rust/tauri/src/components/EmptyState.svelte`
- Modify: `rust/tauri/src/App.svelte`

**Interfaces:**
- Consumes: `AppView`、`Card` 类型与 `view.svelte.ts`。
- Produces: 与 egui 版一致的深色卡片列表。

- [ ] **Step 1: 建立主题变量**

`tokens.css` 写入全局约束中的十个色值，并定义：

```css
--radius-card: 16px;
--radius-badge: 9px;
--space-card: 16px;
--progress-height: 4px;
--font-ui: system-ui, "Microsoft YaHei", "PingFang SC", "Noto Sans CJK SC", sans-serif;
```

`app.css` 设置 `body` 背景 `--color-bg`、文字 `--color-text`、字体、滚动条样式。

- [ ] **Step 2: 实现 Header 与空状态**

Header：标题“Token 额度面板”23px 粗体；副标题使用 `view.lastUpdated`；右侧按钮“刷新”“目录”“添加”。刷新中禁用并显示“刷新中…”。

EmptyState：标题“还没有供应商配置”或“配置读取失败”；提示“点击“添加”创建 config.json。”；显示配置路径。

- [ ] **Step 3: 实现卡片与表格**

ProviderCard：圆角 16、背景 `--color-card`、边框 1px `--color-border`、内边距 16。状态点 8px 圆点；名称 16px 粗体；副标题 11px；金额 26px 粗体；更新时间 11px；进度条高 4px；徽章圆角 9px、字号 11px。

QuotaRows：额度窗口表格列宽 44%/24%/32%；用量表格列宽 40%/30%/30%；表头使用 `--color-muted`。

- [ ] **Step 4: 视觉验证**

```powershell
cd F:\codeprojects\token-quota-widget\rust\tauri
npm run build
npm run tauri dev
```

与 `discuss/2026-11-20-rust-egui-third-round.png` 对比：配色、字号层级、卡片间距、进度条与徽章一致或更清晰。

- [ ] **Step 5: 提交**

```powershell
git add rust/tauri/src
git commit -m "feat: 复刻深色额度面板界面" -m "- 增加主题变量、头部、空状态与卡片
- 复刻额度与用量表格布局
- 系统字体渲染中文"
```

---

### Task 11: 编辑、删除与拖拽排序

**Files:**
- Create: `rust/tauri/src/components/EditorDialog.svelte`
- Create: `rust/tauri/src/components/DeleteDialog.svelte`
- Modify: `rust/tauri/src/components/ProviderCard.svelte`
- Modify: `rust/tauri/src/App.svelte`
- Modify: `rust/tauri/src/lib/view.svelte.ts`

**Interfaces:**
- Consumes: `api.addProvider`、`api.updateProvider`、`api.deleteProvider`、`api.reorderProvider`、`api.getProviderTemplates`。
- Produces: 编辑器草稿字段：模板、名称、API Key、Base URL、接口路径、剩余额度字段路径。

- [ ] **Step 1: 实现编辑器**

- 模板 chips 使用 `Template` 列表；选择后填充 `type`、`baseUrl`、`endpoint`、`mapping`。
- 编辑已有供应商时 `apiKey` 为空，提示“留空表示保持原密钥”。
- 自定义模板显示 Base URL、接口路径、剩余额度字段路径；其他模板只显示名称与 API Key。
- 保存按钮在必填项缺失时禁用；后端错误显示在对话框内。
- Esc 关闭；打开时聚焦名称输入框；Tab 在对话框内循环。

- [ ] **Step 2: 实现删除确认**

显示“确定删除“{name}”吗？”与“删除后会立即写入配置文件。”；删除按钮红色，取消按钮中性色。

- [ ] **Step 3: 实现拖拽与键盘排序**

- 卡片 `draggable="true"`，`dragstart` 记录索引，`dragover` 阻止默认并高亮目标，`drop` 调用 `reorderProvider(from, to)`。
- 卡片菜单提供“上移”“下移”作为键盘替代。
- 排序失败时重新 `load()` 回滚。

- [ ] **Step 4: 手工验证**

- 新增四类模板各一个供应商，保存后立即刷新。
- 编辑已有供应商且 API Key 留空，检查 `config.json` 中旧密钥仍在。
- 删除弹窗确认与取消。
- 拖拽排序与上移/下移结果写入配置文件。

- [ ] **Step 5: 提交**

```powershell
git add rust/tauri/src
git commit -m "feat: 增加供应商编辑与排序交互" -m "- 复刻模板选择与编辑对话框
- 空密钥保留旧值
- 支持拖拽与键盘排序"
```

---

### Task 12: Windows 打包与体积记录

**Files:**
- Modify: `rust/tauri/src-tauri/tauri.conf.json`
- Modify: `rust/tauri/package.json`（增加 `build:windows` 脚本）
- Create: `docs/tauri.md`（初版构建与安装说明）
- Modify: `README.md`（Tauri 版入口）

**Interfaces:**
- Produces: `rust/tauri/src-tauri/target/release/bundle/nsis/TokenQuotaWidget_0.5.0_x64-setup.exe`。

- [ ] **Step 1: 配置 NSIS**

`tauri.conf.json`：

```json
{
  "bundle": {
    "active": true,
    "targets": ["nsis"],
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/icon.ico"],
    "windows": {
      "webviewInstallMode": { "type": "downloadBootstrapper", "silent": true },
      "nsis": { "installMode": "currentUser", "languages": ["SimpChinese"] }
    }
  }
}
```

`package.json` 增加 `"build:windows": "tauri build"`。

- [ ] **Step 2: 构建安装包**

```powershell
cd F:\codeprojects\token-quota-widget\rust\tauri
npm run build:windows
```

Expected：生成 NSIS 安装包；安装过程无需管理员权限。

- [ ] **Step 3: 安装与卸载验证**

- 双击安装，确认开始菜单快捷方式、桌面快捷方式可选。
- 启动后托盘、刷新、编辑、关闭隐藏均正常。
- 卸载后快捷方式与安装目录清理。

- [ ] **Step 4: 记录体积**

在 `docs/tauri.md` 记录：exe、NSIS 安装包、构建日期、Rust/Tauri 版本。与 egui 版数据并列。

- [ ] **Step 5: 提交**

```powershell
git add rust/tauri docs/tauri.md README.md
git commit -m "build: 增加 Windows NSIS 打包" -m "- 当前用户安装与简体中文界面
- 配置 WebView2 bootstrapper
- 记录安装包与 exe 体积"
```

---

### Task 13: macOS 打包与验收

**Files:**
- Modify: `rust/tauri/src-tauri/tauri.conf.json`（macOS bundle 配置）
- Modify: `docs/tauri.md`（macOS 构建与 Gatekeeper 说明）
- Modify: `rust/tauri/package.json`（增加 `build:macos` 脚本）

**Interfaces:**
- Produces: `Token 额度面板.app` 与 `.dmg`。

> 本任务必须在 macOS 构建机执行；Windows 机器只能完成配置与文档准备。

- [ ] **Step 1: 配置 macOS bundle**

```json
{
  "bundle": {
    "targets": ["app", "dmg"],
    "macOS": { "minimumSystemVersion": "11.0" }
  }
}
```

`package.json` 增加 `"build:macos": "tauri build --target universal-apple-darwin"`。

- [ ] **Step 2: 在 Mac 上构建**

```bash
cd rust/tauri
npm ci
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build:macos
```

Expected：生成 `.app` 与 `.dmg`；无签名、无公证。

- [ ] **Step 3: Gatekeeper 与菜单栏验证**

- 首次打开按右键“打开”，或执行 `xattr -dr com.apple.quarantine "/Applications/Token 额度面板.app"`。
- 确认 Dock 无图标、菜单栏图标在深浅模式下可见。
- 关闭窗口后进程常驻；菜单可恢复窗口。
- 单实例第二次启动聚焦。
- 编辑配置后写入 `~/Library/Application Support/TokenQuotaWidget/config.json`。

- [ ] **Step 4: 记录体积与兼容性**

在 `docs/tauri.md` 记录 `.app`、`.dmg` 体积、构建架构、macOS 版本与 Gatekeeper 步骤。

- [ ] **Step 5: 提交**

```powershell
git add rust/tauri docs/tauri.md
git commit -m "build: 增加 macOS 应用与 dmg 打包" -m "- 配置 universal 构建与最低系统版本
- 记录未签名应用的打开方式
- 补充菜单栏验收结果"
```

---

### Task 14: 文档、最终验证与发布说明

**Files:**
- Modify: `README.md`
- Modify: `docs/tauri.md`
- Modify: `docs/rust-egui.md`（workspace 新路径）
- Modify: `rust/.vscode/*`（Tauri 任务与推荐扩展）

**Interfaces:**
- Consumes: 前序全部任务产物。

- [ ] **Step 1: 更新 README**

增加“Tauri 双平台版”章节：技术栈、开发命令、产物路径、与 egui 版的关系、配置文件共享说明。

- [ ] **Step 2: 更新 docs/tauri.md**

覆盖：环境前置（Rust、Node、Windows 可选 VS Build Tools、macOS Xcode CLT）、开发、测试、打包、体积、Gatekeeper、双 UI 同时运行的注意事项。

- [ ] **Step 3: 更新 docs/rust-egui.md**

把 `rust/src/...` 路径改为 `rust/crates/egui-app/src/...`，补充 core/egui 分层说明与 `-p token-quota-egui` 构建命令。

同时启动 egui 版与 Tauri 版，编辑不同供应商，确认最后写入生效、配置文件仍可被另一版本读取；把“不要同时编辑配置”的限制写入 `docs/tauri.md`。

- [ ] **Step 4: 全量验证**

```powershell
cd F:\codeprojects\token-quota-widget\rust
cargo test --workspace
cargo build --release -p token-quota-egui
cd tauri
npm run check
npm run build
```

Expected：Rust 全部测试通过；egui release 构建成功；前端类型检查与构建通过。

- [ ] **Step 5: 提交**

```powershell
git add README.md docs rust/.vscode
git commit -m "docs: 补充 Tauri 双平台开发与打包说明" -m "- 更新 README 与 rust-egui 路径
- 记录双 UI 共存与配置共享
- 补充 macOS Gatekeeper 与体积数据"
```

---

## 交付完成标准

- Windows 与 macOS 均可启动 Tauri 版，托盘/菜单栏常驻。
- egui 版仍可通过 `cargo build --release -p token-quota-egui` 构建并运行。
- 两套 UI 共用同一份 `config.json`，API Key 不出现在前端。
- `cargo test --workspace`、`npm run check`、`npm run build` 全部通过。
- `docs/tauri.md` 记录双端打包步骤与实测体积。