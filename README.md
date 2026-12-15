# Collect Kit

Collect Kit 用于组织收集、提交和核对。发起人给出收集规则，参与者按轮次提交。组织有名单时，系统可以列出谁还没交。公开收集没有已知总人数，未交人数也就没有定义。

## 从哪里接入

浏览器和 Node 可安装 [collect-kit 0.2.0](https://github.com/hicancan/collect-kit/releases/download/v0.2.0/collect-kit-0.2.0.tgz)。从 `collect-kit` 引入字段与参与规则，从 `collect-kit/commands` 调用完整流程。两者均内置 WebAssembly。

- 已有表单和存储的应用直接调用 [核心规则](crates/collect-kit-core/src)。期限按请求到达时间判断，拒审与是否交齐分开计算。进度只需要应交名单和已生效的提交凭据。
- 需要管理收集生命周期的应用调用 [框架命令](contracts/v1/README.md)，提供身份、记录、对象存储、时钟和邮件五个端口。框架不会自行访问网络、写入文件或推断身份。
- Rust、WebAssembly 和 UniFFI 共享同一份规则。[绑定说明](bindings/README.md) 包含浏览器、Node、Kotlin 和 C# 接入方法。

[StuDev](https://studev.cn/forms/) 在自己的平台内处理账号、教务组织、表单权限、附件和导出格式。与具体学校有关的接口验收也由该平台维护。

## 测试

`cargo test --locked --workspace` 验证领域规则和命令契约。`tests/interop/run.sh --browser` 复跑跨语言场景，比较每一步效果调用和最终返回值。测试使用独立的内存端口。

许可见 [AGPL-3.0](LICENSE)。
