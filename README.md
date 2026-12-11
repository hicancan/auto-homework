# colligo

[StuDev 收集](https://studev.cn/forms/) · **任何组织，任何收集**

*Colligo* 意为「收拢到一起」。组织用一份名单召集成员提交内容，并能随时复核谁已经交、谁还没交。它不是企业微信作业追踪器，也不是一个独立运行的表单网站。旧实现保留在 Git 历史。

## 为什么是框架

纯 Rust 核心只负责可复现的规则：组织与名单、发布轮次及截止时间、提交校验、应交减去已交的差集、稳定导出。时间和身份是明确输入；核心不读系统时间、不访问网络或磁盘。

框架持有命令分发和收集生命周期。宿主只把身份、记录存储、对象存储、时钟和邮件适配到端口，不另写一份规则。一个版本化契约供网页和边缘函数的 WASM、CLI 原生调用，以及 Android 和 Windows 的 UniFFI 接入。任何端口未接入的能力都不能当作已上线。

本仓库不直接迁移 StuDev。兼容验证以固定的 StuDev 参考实现、独立测试向量和逐响应对照为准。

## 从这里开始

- [命令契约与五个宿主端口](contracts/v1/README.md) · [命令表片段](contracts/v1/commands.json)
- [浏览器、边缘函数、CLI、Android 和 Windows 接入](bindings/README.md)
- [StuDev 迁移与差异清单](docs/studev-migration.md)
- [COLLIGO-001 接手状态与下一步](docs/handoff-core.md)

`cargo test --locked --workspace` 验证核心与契约。`tests/interop/run.sh --browser` 在安装绑定生成器后用同一夹具复跑多个宿主。测试不连接真实存储或邮件服务，也不能证明新宿主已替代 StuDev。

许可：[AGPL-3.0](LICENSE)。
