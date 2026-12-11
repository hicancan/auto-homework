# COLLIGO-001 → Default｜core 交接

**接手点：** `core`；此文档基于已回读的 `ab81a61f23dceb536cc695e09f87f276f78955b1`。
`main` 未合并，旧企业微信追踪器仍在 Git 历史中。旧 Pages 工作流已在
`core` 删除；当时没有新的 CI 工作流，下面的数字是已执行的测试，不是 Actions 绿灯。

## 已交付

- `colligo-core`：纯 Rust 的组织、应交名单、收集、提交、未交差集、稳定导出和生命周期规则；提交保存填写时的结构，时钟和身份是显式输入。
- `colligo-framework`：6 个命令，5 个端口（身份、记录、对象、时钟、邮件）；发布和关闭有作用域及版本检查，并保留已提交但回执丢失的结果。
- `colligo-bindings`：同一契约的浏览器/边缘 WASM、CLI 原生调用及 Kotlin/C# UniFFI 路径。[接入说明](../bindings/README.md)，[版本化命令表](../contracts/v1/commands.json)。命令片段已经交接口，**尚未挂到 StuDev CLI**。
- 验证：Rust 25 项；22 个生命周期用例（62 个效果调用）在 Rust、Node WASM、Chromium 页面与 Worker、Linux UniFFI Python、JVM Kotlin、.NET C# 共 7 条路径一致。Android 与 Windows 做过目标构建检查，**未在设备上运行**。
- [迁移对照与固定参考](studev-migration.md)：14 条共同领域向量对等；21 条旧端领域向量、10 条旧端 HTTP 黄金响应及 39 项旧端测试已测。旧端 HTTP 与 CSV 结果是验收基准，**不是新宿主 HTTP 等价证明**。没有实接生产身份、存储或邮件，没有迁移 StuDev。

## 接手顺序

1. 从远端 `core` 续做。先在 PLATFORM-001 的测试宿主挂载现有命令表，用内存的五端口跑 CLI/契约样例；保持命令名、参数、错误语义和返回版本。不另写领域规则。
2. 做一个内存 StuDev HTTP 适配器，跑 `node tests/compat/check-studev-http.mjs ./adapter.mjs` 对照 10 条黄金响应，再补齐 [迁移清单](studev-migration.md) 中的身份/作用域、并发与重试、附件完成/取消、历史 CSV 字节和错误覆盖。比较 HTTP 状态和错误、字段缺失与 null、数组顺序、历史导出字节，不只比较业务含义。
3. 适配器通过后再测试真实端口的权限、CAS 和失败恢复，补 Android 安装包与 Windows DLL 的实际运行冒烟，再给用户审查迁移选择。需要新的 GitHub secret 或云凭据时，列名字与用途交用户配置。不改 `njupt-api`，不直接换 StuDev 生产路由，不合并 `main`。

从现有入口接着验证，而不是重建已经完成的实现：

```sh
cargo test --locked --workspace
tests/interop/run.sh --browser
```

浏览器需能启动的 Chromium 和 Playwright（可用 `CHROMIUM` 指定实际可执行文件），JVM/.NET 另按 [受管绑定复跑说明](../bindings/README.md#managed-language-conformance) 配环境。
进度与新验收记录继续写在仓库；P14 不再推进 COLLIGO，后续由 Default 接手。
