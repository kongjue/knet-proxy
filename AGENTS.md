# AGENTS.md — KNet Proxy 分流代理插件（`kongjue/knet-proxy`）

本文件面向 AI 编程助手（Claude Code、Codex、Cursor、Windsurf、Antigravity 等）。修改转发核心、规则更新或插件页面前，请先确认仓库归属、目录结构与硬性红线。

## 1. 先核对仓库归属（别进错仓库）

KNet 按职责拆分为三个仓库，动手前先核对目标是否在当前仓库：

| 仓库 | 职责范围 | 常见目录 |
| --- | --- | --- |
| `kongjue/knet` | 路由器基座、内置救援页（`/ui/rescue`）、安装工具箱（`KNet-Tool`）、接口契约、新机型适配 | `src/zteplus/`、`src/zteplus/web/rescue/`、`companion/`、`docs/console-contract/` |
| `kongjue/knet-console` | 管理面板 Web 界面（桌面与手机）、机身/网口图、中英文翻译、模拟演示数据 | `src/`、`mock/`、`demo/` |
| **`kongjue/knet-proxy`（当前仓库）** | 可选分流代理插件（透明转发、订阅与规则更新、插件自带页） | `src/`、`geosite/`、`assets/` |

**跨仓库规则：**
- 涉及代理状态接口或能力字段变更时，必须先在 `kongjue/knet` 更新 `docs/console-contract/` 与后端实现，再到 `kongjue/knet-console` 提交配套前端 PR 并互贴链接；插件端不直接改控制台 UI。
- 拿不准归属时，优先建议在 `kongjue/knet` 开 Issue 分流。

## 2. 本仓库目录地图

- `src/`：纯 Rust 透明代理插件宿主与控制面源码：
  - `src/main.rs`：入口、运行时环境与关停落盘；
  - `src/state.rs`：宿主状态、配置原子保存、Fake-IP/流量缓存持久化、可重载 `geoip-cn.mrs` 与订阅调度；
  - `src/ruleset.rs`：规则在线更新、全量校验、原子回退与内置后备；
  - `src/stats.rs`：按天汇总的 30/90 天流量统计；
  - `src/web.rs`：插件内置页接口与面向控制台的精简脱敏状态接口（`?view=console`、`/api/latency`、`/api/stats`、`/api/rules/geo*`）。
- `vendor/rillroute-core/`：内嵌固定版本 `rillroute-core v0.7.2`（`GPL-3.0-only`）纯 Rust 转发/DNS/策略组/多协议出站核心，并包含 KNet 安全与持久化补丁（拒绝局域网直连转发端口、Fake-IP 持久化接口、`GeoCatalog` 外置目录与离线回退、精确流统计回调、出口复测与切换连接保持）。
- `assets/`：插件自带独立管理页静态资源（`index.html`、`app.js`、`style.css`、`icon.svg`）。
- `geosite/`：内置精简分流规则快照，作为规则在线更新失败时的离线后备。
- `package/`：插件包清单（[`package/manifest.json`](package/manifest.json)，声明包 ID、权限、转发网段与内存预算）。
- `scripts/`：交叉编译与 `.kpkg` 打包脚本（`scripts/pack.ps1`）。
- `tests/`：离线集成与回归测试。
- 文档与合规文件：[docs/FEATURES.md](docs/FEATURES.md)、[docs/guide.md](docs/guide.md)、[CONTRIBUTING.md](CONTRIBUTING.md)、[LICENSE](LICENSE)、[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)、[SECURITY.md](SECURITY.md)。

## 3. 硬性红线（不可突破）

- **仅接管 IPv4 TCP**：透明代理只处理 Fake-IP 网段（`198.18.0.0/16`）与清单声明网段的 IPv4 TCP 流量，**严禁拦截 UDP 或 IPv6**。
- **拒绝局域网直连转发端口**：未经路由器重定向、由局域网设备直接连接到透明转发端口的请求必须拒绝，防止形成无认证开放代理或产生连接回环。
- **规则更新安全回退**：规则在线更新须在全部规则集下载并校验通过后再统一切换；**任一步失败必须完整保留旧规则**，且内置 `geosite/` 规则始终作为离线后备。
- **保留 Fake-IP 持久化**：插件重启或升级后必须保留已有 Fake-IP 映射持久化机制，避免客户端既有会话大面积失效。
- **向控制台输出严格脱敏**：面向 KNet Console 的精简状态接口只返回展示所需的脱敏摘要（出口、DNS 标志、策略组、节点名与延迟、订阅摘要等），**严禁包含订阅地址、节点密码/密钥、服务器地址、下载请求头或完整配置**。
- **许可与包标识不变**：
  - 保持 [`LICENSE`](LICENSE) 与 [`Cargo.toml`](Cargo.toml) 的 `GPL-3.0-only` 许可声明；
  - 保持 [`package/manifest.json`](package/manifest.json) 中的包内 ID 为 `knet-proxy`（自 v1.2.0 起从旧 ID `zteclash` 迁移），并通过 `provides` 声明 `{"capability": "proxy", "adapter": "knet-proxy/1"}`。
- **资源预算与零隐私泄露**：遵循 ARM64 嵌入式低内存约束（`memory_mb: 64` 仅作为 cgroup 峰值上限以应对高流量/多组测速与规则解压尖刺，常驻 RSS 约 8–12 MiB，无 GC 与最小 release 体积）；严禁将私钥、真实订阅链接、节点密码/地址、个人域名访问记录或真实设备日志写入代码、测试或文档；测试须完全离线可运行。

## 4. 提交前自检与 PR 要求

提交改动前必须通过以下本地检查：

```sh
cargo test
node --check assets/app.js
```

PR 检查清单：
- **分流与转发验证**：涉及分流、规则、DNS 或转发逻辑改动时，PR 描述须明确说明 **直连、代理、异常回退** 三类场景的验证结果。
- **验证分级**：严格区分**离线/模拟测试**与**真机验证**；真机验证须写明机型、后台型号、固件与基座版本，并同步更新 [docs/FEATURES.md](docs/FEATURES.md)。
- **跨仓库同步**：如调整面向控制台的状态字段或能力语义，同步核对 `kongjue/knet` 的 `docs/console-contract/` 与 `kongjue/knet-console` 前端解析。
- 其余贡献与安全说明见 [CONTRIBUTING.md](CONTRIBUTING.md) 与 [SECURITY.md](SECURITY.md)。
