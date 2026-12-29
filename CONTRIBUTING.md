# 参与开发

> 使用 AI 编程助手参与开发？请先阅读 [AGENTS.md](AGENTS.md)。

感谢你愿意一起改进 KNet Proxy！KNet 由三个仓库组成，提交 Issue 或 PR 前请先核对目标仓库：

## 改哪里，提哪边？（仓库分流速查表）

| 你要做的改动 / 反馈的问题 | 提交到哪个仓库 |
| --- | --- |
| 分流代理核心、协议实现、订阅与节点测速、规则自动更新、90 天统计、代理状态接口 | **[kongjue/knet-proxy](https://github.com/kongjue/knet-proxy)**（当前仓库） |
| 控制台里的代理页面 UI 样式与交互 | **[kongjue/knet-console](https://github.com/kongjue/knet-console)** |
| KNet 基座、插件宿主、安装工具箱、双宽带/DNS/限速或新机型适配 | **[kongjue/knet](https://github.com/kongjue/knet)** |
| **拿不准该提哪边** | 统一先在 **[kongjue/knet](https://github.com/kongjue/knet/issues)** 开 Issue，维护者会协助分流 |

---

## 报告问题与提交自检

- 报告问题时请写明机型、固件版本、KNet 基座版本、插件版本、复现步骤、预期和实际结果。请用模拟数据，移除密码、密钥、订阅、节点地址、网络地址、设备标识和日志里的个人信息。安全问题见 [SECURITY.md](SECURITY.md)。
- 提交代码前，请运行 `cargo test` 和 `node --check assets/app.js`。分流改动请说明直连、代理和异常回退的测试结果。
- 请区分离线/模拟测试和真机验证；真机验证请注明机型和固件，并更新 [功能说明](docs/FEATURES.md) 里的状态。
