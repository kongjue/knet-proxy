<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/mark-dark.svg">
  <img src="docs/assets/mark.svg" width="80" alt="KNet Proxy">
</picture>

<h1>KNet Proxy</h1>

<h3>Manage traffic rules without reflashing your router</h3>

<p>
  <img src="https://img.shields.io/badge/version-1.0.5-2563eb?style=flat-square" alt="Version 1.0.5">
  <a href="https://github.com/kongjue/knet/blob/main/README.en.md"><img src="https://img.shields.io/badge/optional_plugin-KNet_base_%26_console-059669?style=flat-square" alt="Optional plugin for KNet base and console"></a>
  <img src="https://img.shields.io/badge/scope-IPv4_TCP_%C2%B7_ARM64-475569?style=flat-square" alt="IPv4 TCP ARM64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-0f172a?style=flat-square" alt="GPL-3.0-only"></a>
</p>

<p>
  <a href="README.md">简体中文</a> · <strong>English</strong>
</p>

<p>
  <a href="https://github.com/kongjue/knet/blob/main/README.en.md">KNet Base</a> ·
  <a href="https://github.com/kongjue/knet-console/blob/main/README.en.md">KNet Console</a> ·
  <a href="docs/FEATURES.en.md">Features</a> ·
  <a href="https://github.com/kongjue/knet/blob/main/docs/COMPATIBILITY.en.md">Supported models</a> ·
  <a href="https://github.com/kongjue/knet/blob/main/docs/INSTALL.en.md">Installation</a> ·
  <a href="https://github.com/kongjue/knet/blob/main/docs/INSTALL-WITH-AI.en.md">Install with AI</a> ·
  <a href="https://github.com/kongjue/knet/blob/main/docs/ADAPT-WITH-AI.en.md">AI adaptation guide</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<br>

<img src="docs/assets/proxy-groups.png" width="880" alt="Proxy groups, current exit and candidate nodes">
<br>
<sub>Manage proxy groups, active exits and node latency inside KNet Console (demo data)</sub>

</div>

<br>

**Set rules once on the router to send traffic directly or through a proxy by domain or IP address.**

Compare latency across exits, choose one manually or let the router switch, and review daily traffic. Rules refresh every day. If a download or check fails, the previous rules stay in place. Only IPv4 TCP is handled. UDP and IPv6 keep their existing routes.

We’re starting with ZTE routers and have run the plugin on the Nebula MAX (ZXSLC SR1010). Help us test memory use, forwarding performance and recovery after disconnects on more models—see the [AI adaptation guide](https://github.com/kongjue/knet/blob/main/docs/ADAPT-WITH-AI.en.md).

> [!IMPORTANT]
> **Optional plugin:** This repository is an optional rule-based proxy plugin for KNet. It **runs on the [KNet base (kongjue/knet)](https://github.com/kongjue/knet/blob/main/README.en.md) and is managed in the companion [KNet Console (kongjue/knet-console)](https://github.com/kongjue/knet-console/blob/main/README.en.md)**. Install the base and console pair first.
>
> **Released: [v1.0.5](https://github.com/kongjue/knet-proxy/releases/latest) (for KNet 0.8.2).** Hardware testing is currently limited to [one model and firmware version](https://github.com/kongjue/knet/blob/main/docs/COMPATIBILITY.en.md).

---

## What it does

- **Nodes and proxy groups.** Import subscriptions and test node latency. Choose an exit by hand, or use automatic selection, fallback or load balancing.
- **Rule-based routing.** Domain and IP rules decide what goes direct and what goes through the proxy, with Fake-IP and Redir-Host DNS modes.
- **Daily rule updates that never install broken rules.** Three download sources are tried in turn, and new rules are used only after all files download and pass spot checks. Otherwise the current rules stay. You can restore the built-in rules at any time.
- **No exit switching on a single timeout.** A failed latency test is repeated twice first. When another exit is merely faster, connections in use are kept.
- **Devices stay online after updates.** Address mappings (Fake-IP) are kept across plugin restarts and updates.
- **90 days of traffic statistics.** See daily usage and the most visited sites. They survive restarts.
- **Not an open proxy.** LAN devices that connect straight to the forwarding port are refused.
- **X25519MLKEM768 for REALITY.** When a node asks for it, the handshake also sends an ML-KEM hybrid key share.
- **No sensitive details in the console.** The status sent to the console leaves out subscription URLs, server addresses and the full configuration.

See [Features](docs/FEATURES.en.md) for usage and limits.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/assets/proxy-rules.png" alt="Rules, automatic updates and rule hits"><br>
      <sub>Routing rules, daily updates and hit statistics</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/assets/proxy-traffic.png" alt="Proxy traffic, exit regions and usage statistics"><br>
      <sub>Proxy traffic, exit regions and 90-day usage</sub>
    </td>
  </tr>
</table>

<p align="center"><sub>Nodes and figures in the screenshots are demo data</sub></p>

---

## How it fits with the KNet base and console

```text
Router stock firmware (kept intact)
  └── KNet base (core service & rescue page, required)
        ├── KNet Console (companion dashboard, required for daily UI)
        └── KNet Proxy   (this repo: optional rule-based proxy plugin)
```

| Part | Repository | Role & requirement | Depends on & version | License |
| --- | --- | --- | --- | --- |
| **Base** | [kongjue/knet](https://github.com/kongjue/knet/blob/main/README.en.md) | **Required**: core service & rescue page; installed via knet's `companion/` toolbox | Nebula MAX; version **0.8.2** | GPL-3.0 |
| **Console** | [kongjue/knet-console](https://github.com/kongjue/knet-console/blob/main/README.en.md) | **Required for daily UI**: manages the router and this proxy plugin | Pairs with **KNet base 0.8.x**; version **0.8.2** | MITNC-1.0 (source-available) |
| **Proxy plugin** | [kongjue/knet-proxy](https://github.com/kongjue/knet-proxy/blob/main/README.en.md) (**this repository**) | **Optional**: rule-based proxy add-on | Pairs with **KNet base** (ARM64); package ID `knet-proxy` (v1.2.0+) | GPL-3.0-only |

Install and update in the order **base → console → proxy plugin**. Match product versions as a batch: base `0.8.2`, console `0.8.2`, proxy plugin `1.0.5`. (Internal plugin compatibility versions inside package manifests are satisfied automatically by the base.)

---

## Compatibility

The proxy plugin follows the base: the [KNet base](https://github.com/kongjue/knet/blob/main/README.en.md) must be installed and the router must be ARM64. KNet is only developed and tried on the Nebula MAX (ZXSLC SR1010); other models have not been tested. See [knet compatibility](https://github.com/kongjue/knet/blob/main/docs/COMPATIBILITY.en.md).

---

## Install

1. Install the **[KNet base](https://github.com/kongjue/knet/blob/main/README.en.md)** and **[KNet Console](https://github.com/kongjue/knet-console/blob/main/README.en.md)** pair first by following [knet install](https://github.com/kongjue/knet/blob/main/docs/INSTALL.en.md) (or [Install with AI](https://github.com/kongjue/knet/blob/main/docs/INSTALL-WITH-AI.en.md)).
2. In KNet Console open "面板设置 → 更新" (Panel settings → Updates). On the "代理插件" (proxy plugin) row click "选择安装包安装" (install from package) and choose `knet-proxy-<version>-arm64.kpkg` (`.rpkg` is accepted too). Settings are backed up before the install.
3. Open the proxy page, import a subscription and choose an exit. Enable it once everything looks right.

See [knet install, section 6](https://github.com/kongjue/knet/blob/main/docs/INSTALL.en.md#6-optional-add-the-proxy-plugin) for details.

---

## What has been tested

On 2026-12-29 the maintainer confirmed the plugin runs normally on one Nebula MAX (ZXSLC SR1010). The changes above have unit tests but were not tested one by one on hardware.

## Limits to know first

- It only takes over IPv4 TCP. UDP and IPv6 do not go through this transparent proxy, not even in global mode.
- ARM64 routers only.
- If your LAN or VPN uses `198.18.0.0/16`, it will clash with Fake-IP.
- Forwarded connections are opened again by the plugin and may not use the device's original dual WAN exit. With dual WAN, check the exit from one device first.

## Rescue

If you lose internet after installing the plugin, click "停用全部插件" (disable all plugins) on the rescue page. When you are done, click "重新启用插件" (re-enable plugins). The management interface comes back, but the proxy plugin stays stopped until you start it again in the console. If the interface will not open either, change the address path to `/ui/rescue` to reach the rescue page. If nothing works, use the toolbox's "网络与插件救援". See [knet install, section 9](https://github.com/kongjue/knet/blob/main/docs/INSTALL.en.md#9-when-something-goes-wrong).

---

## FAQ

**Why were older packages called zteclash?**　Versions 1.0.x–1.1.x kept the inherited upstream package ID `zteclash` (see [Origins and changes](#origins-and-changes)). Starting from v1.2.0, the package ID migrated to `knet-proxy`.

**Can games and voice calls go through the proxy?**　They mostly use UDP, which does not go through this plugin.

**What happens if a rule update fails?**　The rules in use stay. The built-in rules compiled into the program are always the fallback.

---

## Build from source

Requires Windows PowerShell, Rust stable, Node.js and xz. First run `go build ./cmd/rpkg` in the base's `src/zteplus` and put the resulting Windows tool at `scripts/rpkg.exe`. Supply an existing rpkg development key at `dist/dev-local.key` or with `-KeyPath`. The script never generates private keys. Output goes to `dist/`.

```powershell
rustup target add aarch64-unknown-linux-musl
./scripts/pack.ps1
```

Source layout: `src/` is the Rust service, `assets/` is the plugin web page, `geosite/` is the rule data, `package/` is the package manifest, and `scripts/` holds the pack scripts.

---

## Origins and changes

The comparison is the diff of the plugin source in the KNet branch against ZTEClash commit `2115e41`. KNet added online rule updates (`src/ruleset.rs`) and per-day traffic statistics (`src/stats.rs`). It changed exit retesting, forwarding, Fake-IP persistence, the REALITY handshake and the status API, added the `ml-kem` dependency, and changed the output format from `.rpkg` to `.kpkg`. The plugin's own web page is the same as upstream. See the per-file list in [Features](docs/FEATURES.en.md#compared-with-upstream).

Subscription import, node latency tests, proxy groups, domain and IP rules, and the Fake-IP and Redir-Host DNS modes were already in ZTEClash. Earlier releases (1.0.5–1.1.2) kept the `zteclash` package ID; starting from 1.2.0 it migrated to `knet-proxy`.

## Acknowledgements

- [ZTEClash](https://github.com/longwudf/zteplus-plugin-zteclash), by longwudf, GPL-3.0. KNet Proxy is a modified version of it. The proxy core, protocols and web page come from it.
- Rule data: [MetaCubeX/meta-rules-dat](https://github.com/MetaCubeX/meta-rules-dat). Its domain data is compiled from [v2fly/domain-list-community](https://github.com/v2fly/domain-list-community), [felixonmars/dnsmasq-china-list](https://github.com/felixonmars/dnsmasq-china-list) and other projects. The license of the rule snapshot is to be verified.
- Rust crates: [tokio](https://github.com/tokio-rs/tokio), [rustls](https://github.com/rustls/rustls), [quinn](https://github.com/quinn-rs/quinn), [h2](https://github.com/hyperium/h2), [serde](https://github.com/serde-rs/serde), the [RustCrypto](https://github.com/RustCrypto) crypto crates, [x25519-dalek](https://github.com/dalek-cryptography/curve25519-dalek), [blake3](https://github.com/BLAKE3-team/BLAKE3) and others.
- The plugin platform comes from the KNet base, which is a modified version of ZTEPlus 2.3.7 (MiohalationM and contributors, GPL-3.0). See [knet's acknowledgements](https://github.com/kongjue/knet/blob/main/README.en.md#acknowledgements).

Versions and licenses of dependencies are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## License

Released under [GPL-3.0-only](LICENSE), the same as upstream ZTEClash. Changes are recorded in the [changelog](CHANGELOG.md).

## Disclaimer

Use it only on your own devices. Back up before installing, and expose the management interface only to trusted networks. Configuration mistakes can cut off your internet or lose settings, and you bear that risk. This is an unofficial project. It has no connection with ZTE, Ubiquiti or any of the upstream authors, and is not authorized or endorsed by them.
