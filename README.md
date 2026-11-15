# Token 额度面板

一个 Windows Compose Desktop 小组件，用于集中查看多个 token 供应商与中转站的剩余额度、已用额度、费用和接口错误状态。

## 当前状态

项目已完成初始化：

- Compose Desktop 可运行占位窗口。
- Gradle 9.7.0 wrapper，已配置腾讯云镜像。
- Kotlin 2.4.0 与 Compose Multiplatform 1.11.1。
- JDK 21 工具链。
- 正式设计与实施计划已写入 `docs/`。

尚未实现真实供应商查询、配置读写、托盘和无边框窗口。

## 常用命令

```powershell
.\gradlew.bat run
.\gradlew.bat test
.\gradlew.bat build
```

## 文档

- 设计文档：`docs/superpowers/specs/2026-11-15-token-quota-widget-design.md`
- 实施计划：`docs/superpowers/plans/2026-11-15-token-quota-widget.md`

新对话可直接从实施计划 Task 1 开始开发。开始前建议先执行 `.\gradlew.bat build` 确认依赖可用。

## 安全提醒

API Key 不允许写入仓库、文档或测试代码。真实配置文件应放在：

```text
%APPDATA%\TokenQuotaWidget\config.json
```