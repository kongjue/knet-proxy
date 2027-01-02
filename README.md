<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/mark-dark.svg">
  <img src="docs/assets/mark.svg" width="80" alt="KNet Proxy">
</picture>

<h1>KNet Proxy</h1>

<h3>免刷机，在路由器上统一管理分流</h3>

<p>
  <img src="https://img.shields.io/badge/%E7%89%88%E6%9C%AC-1.0.5-2563eb?style=flat-square" alt="版本 1.0.5">
  <a href="https://github.com/kongjue/knet"><img src="https://img.shields.io/badge/%E5%8F%AF%E9%80%89%E6%8F%92%E4%BB%B6-%E9%9C%80%E6%90%AD%E9%85%8D_KNet_%E5%9F%BA%E5%BA%A7_%26_%E9%9D%A2%E6%9D%BF-059669?style=flat-square" alt="需搭配 KNet 基座与面板"></a>
  <img src="https://img.shields.io/badge/%E5%8D%8F%E8%AE%AE%E4%B8%8E%E6%9E%B6%E6%9E%84-IPv4_TCP_%C2%B7_ARM64-475569?style=flat-square" alt="IPv4 TCP ARM64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF-GPL--3.0--only-0f172a?style=flat-square" alt="GPL-3.0-only"></a>
</p>

<p>
  <strong>简体中文</strong> · <a href="README.en.md">English</a>
</p>

<p>
  <a href="https://github.com/kongjue/knet">KNet 基座</a> ·
  <a href="https://github.com/kongjue/knet-console">KNet Console 面板</a> ·
  <a href="docs/FEATURES.md">功能一览</a> ·
  <a href="https://github.com/kongjue/knet/blob/main/docs/COMPATIBILITY.md">适配机型</a> ·
  <a href="https://github.com/kongjue/knet/blob/main/docs/INSTALL.md">安装教程</a> ·
  <a href="https://github.com/kongjue/knet/blob/main/docs/INSTALL-WITH-AI.md">AI 安装</a> ·
  <a href="https://github.com/kongjue/knet/blob/main/docs/ADAPT-WITH-AI.md">AI 适配指引</a> ·
  <a href="CONTRIBUTING.md">参与开发</a>
</p>

<br>

<img src="docs/assets/proxy-groups.png" width="880" alt="策略组、当前出口与候选节点">
<br>
<sub>在 KNet Console 里管理策略组、当前出口与候选节点延迟（演示数据）</sub>

</div>

<br>

**在路由器上设一次规则，家里的设备就能按域名和 IP 选择直连或代理。**

在面板里比较各个出口的延迟，选择自动切换或手动指定，再看每天用了多少流量。规则每天更新，下载或检查失败时沿用上一份。当前只处理 IPv4 TCP，UDP 和 IPv6 保持原来的路径。

我们从中兴路由器开始，目前已在星云 MAX（SR1010）上运行。欢迎开发者一起验证更多机型的内存占用、转发性能和断线恢复，详见 [AI 适配指引](https://github.com/kongjue/knet/blob/main/docs/ADAPT-WITH-AI.md)。

> [!IMPORTANT]
> **可选扩展插件：** 本仓库是 KNet 的可选分流代理插件，**运行在 [KNet 基座（kongjue/knet）](https://github.com/kongjue/knet) 上，并在配套的 [KNet Console（kongjue/knet-console）](https://github.com/kongjue/knet-console) 面板里配置与管理**。使用前请先成套安装基座和面板。
>
> **已公开发布 [v1.0.5](https://github.com/kongjue/knet-proxy/releases/latest)（配套 KNet 0.8.2）。** 安装前请先核对 [机型和固件版本](https://github.com/kongjue/knet/blob/main/docs/COMPATIBILITY.md)。

---

## 能做什么

- **节点和策略组。** 导入订阅，测节点延迟，出口可以手动选，也可以自动优选、故障切换或轮询。
- **按规则分流。** 按域名和 IP 决定直连还是走代理，支持 Fake-IP 和 Redir-Host 两种 DNS 模式。
- **规则每天自动更新，坏了不换。** 三个下载地址轮流试，全部下载并通过抽查才启用。失败就继续用旧规则，也能一键恢复内置规则。
- **出口偶尔超时不乱切。** 测速失败先复测两次。只是因为别的出口更快而切换时，正在用的连接不会断。
- **更新后设备照常上网。** 插件重启或更新后保留地址映射（Fake-IP），设备不会因为地址失效连不上。
- **90 天流量统计。** 看每天用了多少、访问最多的是哪些网站，重启不丢。
- **不会变成开放代理。** 局域网设备直接连转发端口会被拒绝。
- **支持 REALITY 的 X25519MLKEM768。** 节点要求时，握手会同时发送 ML-KEM 混合密钥。
- **控制台看不到敏感信息。** 给控制台的状态里不含订阅地址、服务器地址和完整配置。

每项的用法和限制见 [功能说明](docs/FEATURES.md)。

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/assets/proxy-rules.png" alt="规则、自动更新与规则命中统计"><br>
      <sub>分流规则、自动更新与规则命中统计</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/assets/proxy-traffic.png" alt="代理流量、出口地区与用量统计"><br>
      <sub>代理流量、出口地区与 90 天用量统计</sub>
    </td>
  </tr>
</table>

<p align="center"><sub>截图里的节点和数据均为演示数据</sub></p>

---

## 与 KNet 基座和面板的关系

```text
路由器原厂固件（保留）
  └── KNet 基座（底层服务与救援页，必需）
        ├── KNet Console（配套管理面板，日常管理必需）
        └── KNet Proxy  （本仓库：可选分流代理插件）
```

| 部分 | 仓库 | 定位与必要性 | 依赖与配套版本 | 许可 |
| --- | --- | --- | --- | --- |
| **基座** | [kongjue/knet](https://github.com/kongjue/knet) | **必需**：底层服务与救援页，用 knet 仓库 `companion/` 工具箱安装 | 星云 MAX；版本 **0.8.2** | GPL-3.0 |
| **控制台（面板）** | [kongjue/knet-console](https://github.com/kongjue/knet-console) | **配套必需（日常使用）**：不装只有救援页，用于配置和管理代理 | 搭配 **KNet 基座 0.8.x**；版本 **0.8.2** | MITNC-1.0（源码可见） |
| **代理插件** | [kongjue/knet-proxy](https://github.com/kongjue/knet-proxy)（**当前仓库**） | **可选**：按需安装的分流代理 | 搭配 **KNet 基座**（ARM64）；包内编号 `knet-proxy`（v1.2.0+） | GPL-3.0-only |

按 **基座 → 控制台 → 代理插件** 的顺序安装，更新也按这个顺序。日常只需按产品版本成套搭配：基座 `0.8.2`、控制台 `0.8.2`、代理插件 `1.0.5`。（安装包清单里的内部兼容协议版本由基座自动提供，无需用户关心。）

---

## 适配

代理插件跟着基座走：要先装好 [KNet 基座](https://github.com/kongjue/knet)，且路由器是 ARM64。KNet 只在星云 MAX（ZXSLC SR1010）上开发和试用，其他机型没有测过。完整说明见 [knet 适配说明](https://github.com/kongjue/knet/blob/main/docs/COMPATIBILITY.md)。

---

## 安装

1. 先按 [knet 安装说明](https://github.com/kongjue/knet/blob/main/docs/INSTALL.md) 成套装好 **[KNet 基座](https://github.com/kongjue/knet)** 和 **[KNet Console 面板](https://github.com/kongjue/knet-console)**（想让 AI 助手陪你装，见 [AI 安装](https://github.com/kongjue/knet/blob/main/docs/INSTALL-WITH-AI.md)）。
2. 在 KNet Console 打开“面板设置 → 更新”，在“代理插件”一行点“选择安装包安装”，选 `knet-proxy-<版本>-arm64.kpkg`（也接受 `.rpkg`）。安装前会自动备份设置。
3. 装好后打开代理页面，导入订阅、选出口，确认无误再启用。

详细步骤见 [knet 安装说明第 6 节](https://github.com/kongjue/knet/blob/main/docs/INSTALL.md#6-可选导入代理插件)。

---

## 验证情况

2026-12-29，维护者在一台星云 MAX（SR1010）上确认插件正常运行。上面各项改动有单元测试，没有逐项做真机测试。

## 先知道这些限制

- 只接管 IPv4 TCP。UDP 和 IPv6 不经过这套透明代理，全局模式也一样。
- 只支持 ARM64 路由器。
- 内网或 VPN 如果用了 `198.18.0.0/16`，会和 Fake-IP 冲突。
- 被转发的连接由插件重新发起，不一定沿用设备原来的双宽带出口。用双宽带时，先用一台设备核对出口。

## 救援

装了插件后上不了网，在救援页点“停用全部插件”。排查完点“重新启用插件”，管理界面会恢复，代理插件保持停用，要在控制台里手动再启动。界面也打不开时，把地址路径换成 `/ui/rescue` 进救援页。都不行时用工具箱的“网络与插件救援”。详见 [knet 安装说明第 9 节](https://github.com/kongjue/knet/blob/main/docs/INSTALL.md#9-出问题怎么办)。

---

## 常见问题

**旧版安装包为什么叫 zteclash？**　v1.0.x–v1.1.x 曾沿用上游包内编号 `zteclash`（见 [来源与改动](#来源与改动)）；自 v1.2.0 起包内编号已迁移为 `knet-proxy`。

**游戏和语音能走代理吗？**　大多用 UDP，不经过这个插件。

**规则更新失败会怎样？**　继续用正在用的规则。编进程序的内置规则始终作为后备。

---

## 从源码构建

需要 Windows PowerShell、Rust stable、Node.js 和 xz。先在基座的 `src/zteplus` 下运行 `go build ./cmd/rpkg`，把生成的 Windows 工具放到 `scripts/rpkg.exe`。用已有的 rpkg 开发密钥签名（默认路径 `dist/dev-local.key`，也可传 `-KeyPath`）。脚本不会创建私钥，输出到 `dist/`。

```powershell
rustup target add aarch64-unknown-linux-musl
./scripts/pack.ps1
```

源码目录：`src/` 是 Rust 服务，`assets/` 是插件网页，`geosite/` 是规则数据，`package/` 是包清单，`scripts/` 是打包脚本。

---

## 来源与改动

对比依据是 KNet 分支里的插件源码相对 ZTEClash 提交 `2115e41` 的差异。新增了规则在线更新（`src/ruleset.rs`）和按天流量统计（`src/stats.rs`），改了出口复测、转发、Fake-IP 持久化、REALITY 握手和状态接口，新增依赖 `ml-kem`，输出格式从 `.rpkg` 改为 `.kpkg`。插件自带的网页和上游相同。逐个文件的清单见 [功能说明](docs/FEATURES.md#和上游相比)。

导入订阅、测节点延迟、策略组、按域名和 IP 分流，以及 Fake-IP 和 Redir-Host 两种 DNS 模式，是 ZTEClash 原有的功能。早期版本（1.0.5–1.1.2）沿用了包内编号 `zteclash`，自 1.2.0 起迁移为 `knet-proxy`。

## 致谢

- [ZTEClash](https://github.com/longwudf/zteplus-plugin-zteclash)，longwudf，GPL-3.0。KNet Proxy 是它的修改版，代理核心、协议和网页都来自它。
- 规则数据：[MetaCubeX/meta-rules-dat](https://github.com/MetaCubeX/meta-rules-dat)，它的域名数据汇总自 [v2fly/domain-list-community](https://github.com/v2fly/domain-list-community) 和 [felixonmars/dnsmasq-china-list](https://github.com/felixonmars/dnsmasq-china-list) 等项目。规则快照的许可待核实。
- Rust 库：[tokio](https://github.com/tokio-rs/tokio)、[rustls](https://github.com/rustls/rustls)、[quinn](https://github.com/quinn-rs/quinn)、[h2](https://github.com/hyperium/h2)、[serde](https://github.com/serde-rs/serde)、[RustCrypto](https://github.com/RustCrypto) 的加密库、[x25519-dalek](https://github.com/dalek-cryptography/curve25519-dalek)、[blake3](https://github.com/BLAKE3-team/BLAKE3) 等。
- 插件平台来自 KNet 基座，基座是 ZTEPlus 2.3.7（MiohalationM 及贡献者，GPL-3.0）的修改版，见 [knet 的致谢](https://github.com/kongjue/knet#致谢)。

依赖的版本和许可见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

## 许可

按 [GPL-3.0-only](LICENSE) 发布，和上游 ZTEClash 相同。改动记录见 [更新日志](CHANGELOG.md)。

## 免责

只在自己的设备上使用。安装前备份，管理入口只对可信网络开放。配置错误可能造成断网或设置丢失，风险由使用者承担。本项目是非官方项目，与中兴、Ubiquiti 及各上游作者都没有关联，也没有得到他们的授权或认可。
