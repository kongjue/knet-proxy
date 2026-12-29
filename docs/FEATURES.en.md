[中文](FEATURES.md)

# Features

This page covers the features of KNet Proxy (the proxy plugin). The plugin keeps upstream ZTEClash's version number 1.0.5, and the package ID is `zteclash`. For the base and the console, see [knet](https://github.com/kongjue/knet/blob/main/docs/FEATURES.en.md) and [knet-console](https://github.com/kongjue/knet-console/blob/main/docs/FEATURES.en.md).

| Status | Meaning |
| --- | --- |
| Verified on SR1010 | A document or commit record shows it was tested on an SR1010 |
| Local testing | The source has unit tests; needs hardware verification |
| Planned | Not implemented yet |
| Upstream feature | From ZTEClash, kept by KNet |

On 2026-12-29 the maintainer confirmed the proxy plugin was running on one SR1010. The individual changes have not been tested separately on hardware.

## Limits first

- **It only takes over IPv4 TCP.** Transparent forwarding covers only IPv4 TCP traffic to the Fake-IP range and the ranges listed in the manifest. UDP and IPv6 do not go through this transparent proxy, not even in global mode.
- ARM64 routers only. It needs the KNet base, or the ZTEPlus plugin platform 2.2.0 or later.
- If your LAN or VPN uses `198.18.0.0/16`, it will clash with Fake-IP.
- Forwarded connections are opened again by the plugin and may not use the device's original dual WAN exit. With dual WAN, check the exit from one device first.

## Features from upstream ZTEClash

These come from [ZTEClash](https://github.com/longwudf/zteplus-plugin-zteclash) and are not KNet's work:

- Subscription import, many outbound protocols, node latency tests.
- Proxy groups: manual select, url-test, fallback, load balance.
- Rule-based routing (domain, IP, GEOSITE, GEOIP), with a compact built-in rule snapshot.
- DNS: Fake-IP and Redir-Host modes, custom DoH, UDP and TCP upstreams, domain sniffing.
- The plugin's own web panel.

## What KNet added or changed

**Online rule updates**　Local testing
Solves outdated built-in rules. Once a day, early in the morning (between 4 and 6 a.m. Beijing time), it checks the MetaCubeX rules, and if that time was missed it catches up as soon as possible. It tries three download sources in turn: GitHub, jsDelivr and Fastly. The rule sets are enabled together only after all of them download and pass checks. The checks include spot checks on known domains (for example, the China rules must include Baidu and must not include Google) and the entry count (no less than 60% of the built-in set). If any step fails, the rules in use stay. You can update now, turn automatic updates off, or restore the built-in rules; restoring the built-in rules also turns automatic updates off. The rules compiled into the program are always the fallback, so routing never depends on a download.

**30-day and 90-day traffic statistics**　Local testing
Solves usage being reset by a restart. Traffic for the last 7 days is kept in memory in 10-minute slots, merged into hours after 6 hours, with a copy on the RAM disk. Once a day it is summed and written to flash together with the day's most visited sites, and kept for 90 days, so it survives restarts. Days follow Beijing time.

**Exit retesting, connections kept on switch**　Local testing
Solves switching exits after a single failed test and cutting the connections in use. When the current exit fails one latency test, it is tested twice more before any decision. Old connections are closed only when the original exit is confirmed down. When the switch is only because another exit is faster, existing connections stay on the original exit.

**Steadier forwarding**　Local testing
Data is flushed right after each write, so the TLS layer does not hold back the last bytes. If either direction fails, the whole connection ends at once and its slot is released; a normal end closes only that direction. A LAN device that connects straight to the forwarding port (without the router's redirect) is not treated as an unauthenticated proxy, and the plugin does not connect back to itself.

**Fake-IP mappings kept across restarts**　Local testing
After the plugin restarts or updates, Fake-IP addresses that devices still hold map to the same domains, so connections do not fail for a while after an update.

**X25519MLKEM768 for REALITY**　Local testing
REALITY nodes that set `support-x25519mlkem768` in the subscription link or configuration also send an ML-KEM hybrid key share during the handshake, as browsers do.

**Slim status API for the console**　Local testing
The proxy panel of KNet Console reads a slim read-only status: current exit, DNS flags, rule preset, proxy groups, node names and latency, and a subscription summary. It does not return subscription URLs, node servers, download headers or the full configuration. The original full status API is unchanged.

**`.kpkg` packages**　Local testing
The output is `zteclash-1.0.5-arm64.kpkg`, keeping the `zteclash` ID; the base also accepts `.rpkg`. The KNet base stops packages with the same ID from the plugin market from replacing it.

## Compared with upstream

Basis: the diff of `plugins/zteclash` in the local KNet branch against upstream ZTEClash commit `2115e41` (line endings ignored).

| File | Change |
| --- | --- |
| `src/ruleset.rs` (new) | Online rule updates, checks and restoring built-in rules |
| `src/stats.rs` (new) | Per-day traffic summaries kept for 90 days |
| `src/groups.rs` | Exit retesting, connections kept on switch |
| `src/inbound.rs` | Flush after write, end on error, refuse direct connections to the forwarding port |
| `src/dns.rs`, `src/state.rs` | Fake-IP mappings and the traffic cache kept across restarts |
| `src/reality.rs`, `src/sub.rs` | X25519MLKEM768 for REALITY |
| `src/web.rs` | Slim status API for the console |
| `Cargo.toml` | New dependency `ml-kem` |
| `package/manifest.json` | Package revision 13 → 21 |
| `scripts/pack.ps1` | Outputs `.kpkg` |

The plugin's own web page (`assets/`) is the same as upstream.
