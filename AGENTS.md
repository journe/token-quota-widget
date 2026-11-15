# 项目规则

- 与用户交流、编写文档、提交信息均使用简体中文。
- 正式文档放在 `docs/`，讨论稿放在 `discuss/`。
- Kotlin 源码文件不超过 400 行，每层目录尽量不超过 8 个文件。
- UI 不包含网络请求、文件读写和 JSON 解析。
- 网络适配器必须通过构造函数注入 HTTP 客户端，便于测试。
- 真实 API Key 禁止写入仓库、日志和测试输出。
- Gradle wrapper 必须使用腾讯云镜像。
- 验证命令：`.\gradlew.bat test`、`.\gradlew.bat build`。
- 实现功能时先阅读并按 `docs/superpowers/plans/2026-11-15-token-quota-widget.md` 执行，保持 TDD 流程。