# 更新日志

## 1.1.1-beta.1（候选测试版，包修订号 22）

合入上游 ZTEClash v1.1.0 与 v1.1.1 rev 15（提交 `bdce3b8`..`92800b4`），内嵌 `rillroute-core v0.7.2`（`vendor/rillroute-core`，GPL-3.0-only）并完整保留全部 KNet 定制与安全红线：

- **上游核心升级与修复**：
  - 接入 `rillroute-core v0.7.2`，支持 VLESS REALITY（含 X25519MLKEM768 与 TLS 1.3 HRR 重试）、`xtls-rprx-vision` 双向直通与 XUDP、Hysteria2 Salamander 混淆与 QPACK Huffman `:status: 233` 解码、SS-2022 大帧接收修复、DoT（`tls://`）、WebSocket Early Data 与 HTTPUpgrade。
  - 修复 Linux `REDIRECT` 原始目标地址长度校验（`SO_ORIGINAL_DST`）。
  - 新增订阅来源级 `dns.nameserver-policy` 节点入口解析与 HTTP 规则集离线持久化缓存。
  - 修复含 REALITY 节点的混合订阅开启「允许跳过证书校验」后无法导入的问题，并修复历史验证设置读取。
  - 插件控制面板概览页展示各监听器独立健康状态（`DNS UDP / DNS TCP / 透明代理 / 混合代理`）。
  - 清单内存配额 `memory_mb` 由 `24` 调整为 `64`（仅提高 cgroup 峰值上限以防高并发测速或大流量突发触发 OOM，常驻内存仍约 8–12 MiB）。
- **完整保留 KNet 定制能力与安全红线**：
  - 仅接管 IPv4 TCP（不拦截 UDP/IPv6）；在 `vendor/rillroute-core` 透明转发入口继续拒绝局域网设备直连转发端口（`local == orig`）。
  - 保留 `src/ruleset.rs` 规则在线更新、全量校验原子切换与内置 `geosite/`（含 `geoip-cn.mrs`）离线后备。
  - 保留 Fake-IP 映射持久化（`RPKG_RUNTIME_DIR/cache/fakeip.json`）与 `src/stats.rs` 30/90 天按天流量统计。
  - 保留面向 KNet Console 的严格脱敏接口 `GET /api/status?view=console`、`GET /api/latency`、`GET /api/stats`、`GET/POST /api/rules/geo*`，以及混合代理局域网无认证开放拦截。
  - 保留当前出口失败前二次复测（`CONFIRM_PROBES=2`）与因更低延迟切换时保留已有连接行为。

## 1.0.5（KNet 0.8.0 配套修改，未发布）

基于 ZTEClash 1.0.5（提交 `2115e41`），沿用版本号，包修订号 13 改为 21。

- 输出 `.kpkg` 包，保留 `zteclash` 编号。
- 规则在线更新：每天凌晨检查 MetaCubeX 规则，依次尝试三个下载地址，全部下载并通过检查才启用，失败保留旧规则，可恢复内置规则。
- 按天保存流量汇总到闪存，保留 90 天，支持 30 天和 90 天统计。
- 当前出口单次测速失败先复测两次；只因别的出口更快而切换时保留已有连接。
- 转发写入后立即刷新，任一方向出错时结束整条连接并释放名额；拒绝局域网设备直接连接转发端口。
- 插件重启或更新后保留 Fake-IP 映射。
- REALITY 节点支持 `support-x25519mlkem768`，新增依赖 `ml-kem`。
- 新增给 KNet Console 用的只读精简状态接口，不返回订阅地址、节点服务器和完整配置。

2026-12-29，维护者在单台 SR1010 上确认代理插件运行。各项改动未逐项做真机验证。
