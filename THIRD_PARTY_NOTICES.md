# 第三方声明 / Third-party notices

本文件列出 KNet Proxy 用到的上游项目、规则数据和 Rust 依赖。依赖版本取自插件的 `Cargo.lock`，许可取自本地 cargo 缓存中各包 `Cargo.toml` 的 `license` 字段。查不到的标为“待核实”。以各项目自己的许可文件为准。

This file lists the upstream projects, rule data and Rust dependencies used by KNet Proxy. Versions come from the plugin's `Cargo.lock`, and licenses come from the `license` field in each crate's `Cargo.toml` in the local cargo cache. Anything that could not be checked is marked 待核实 (to be verified). Each project's own license file governs.

## 上游项目 / Upstream projects

| 项目 / Project | 作者 / Author | 许可 / License | 用途 / Use |
| --- | --- | --- | --- |
| [ZTEClash](https://github.com/longwudf/zteplus-plugin-zteclash) 1.1.1（rev 15），提交 / commit `92800b4` | longwudf | GPL-3.0-only | KNet Proxy 是它的修改版 / KNet Proxy is a modified version of it |
| [rillroute-core](https://github.com/longwudf/rillroute) 0.7.2（tag `v0.7.2`） | longwudf | GPL-3.0-only | 透明转发、DNS、规则与多协议出站核心，内嵌于 `vendor/rillroute-core/` 并合入 KNet 安全与持久化补丁 / Core proxy/DNS/routing engine vendored in `vendor/rillroute-core/` with KNet safety & persistence patches |
| ZTEPlus 2.3.7 插件平台 / plugin platform | MiohalationM 及贡献者 / and contributors | GPL-3.0 | 插件运行在 KNet 基座上，基座是它的修改版 / The plugin runs on the KNet base, a modified version of it |

## 规则数据 / Rule data

| 来源 / Source | 版本 / Version | 许可 / License |
| --- | --- | --- |
| [MetaCubeX/meta-rules-dat](https://github.com/MetaCubeX/meta-rules-dat) | 提交 / commit `8b7549438a0fcd7d7c925b1d7fc0351402774eb6`，快照 / snapshot 2026-12-24 | 待核实 |
| [v2fly/domain-list-community](https://github.com/v2fly/domain-list-community)（经 meta-rules-dat 汇总 / via meta-rules-dat） | 随上一行 / as above | 待核实 |
| [felixonmars/dnsmasq-china-list](https://github.com/felixonmars/dnsmasq-china-list)（经 meta-rules-dat 汇总 / via meta-rules-dat） | 随上一行 / as above | 待核实 |

规则快照放在源码的 `geosite/`，文件路径、条目数和 SHA-256 记录在 `geosite/lock.json`。在线更新从同一仓库的 `meta` 分支下载。

The rule snapshot lives in `geosite/` in the source, with paths, entry counts and SHA-256 values recorded in `geosite/lock.json`. Online updates download from the `meta` branch of the same repository.

## 直接依赖 / Direct dependencies

根包 `Cargo.toml` 声明了 14 个直接依赖（含本地内嵌的 `rillroute-core`），其余协议与密码学依赖由 `vendor/rillroute-core/Cargo.toml` 引入。 / Root `Cargo.toml` declares 14 direct dependencies (including vendored `rillroute-core`); protocol and crypto crates are pulled in by `vendor/rillroute-core/Cargo.toml`.

| Crate | 版本 / Version | 许可 / License |
| --- | --- | --- |
| rillroute-core | 0.7.2 (`vendor/rillroute-core`) | GPL-3.0-only |
| tokio | 1.55.0 | MIT |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT |
| rustls-rustcrypto | 0.0.2-alpha | MIT OR Apache-2.0 |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 |
| rustls-pemfile | 2.2.0 | Apache-2.0 OR ISC OR MIT |
| webpki-roots | 0.26.11 | CDLA-Permissive-2.0 |
| quinn | 0.11.12 | MIT OR Apache-2.0 |
| quinn-proto | 0.11.19 | MIT OR Apache-2.0 |
| h2 | 0.4.21 | MIT |
| http | 1.6.0 | MIT OR Apache-2.0 |
| bytes | 1.12.2 | MIT |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| serde_yaml_ng | 0.10.0 | MIT |
| ruzstd | 0.7.3 | MIT |
| regex-lite | 0.1.9 | MIT OR Apache-2.0 |
| aes | 0.8.4 | MIT OR Apache-2.0 |
| aes-gcm | 0.10.3 | Apache-2.0 OR MIT |
| chacha20poly1305 | 0.10.1 | Apache-2.0 OR MIT |
| cfb-mode | 0.8.2 | MIT OR Apache-2.0 |
| cipher | 0.4.4 | MIT OR Apache-2.0 |
| md-5 | 0.10.6 | MIT OR Apache-2.0 |
| sha1 | 0.10.7 | MIT OR Apache-2.0 |
| sha2 | 0.10.9 | MIT OR Apache-2.0 |
| hmac | 0.12.1 | MIT OR Apache-2.0 |
| hkdf | 0.12.4 | MIT OR Apache-2.0 |
| blake3 | 1.8.9 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception |
| blake2 | 0.10.6 | MIT OR Apache-2.0 |
| ml-kem | 0.2.3 | Apache-2.0 OR MIT |
| hybrid-array | 0.2.3 | MIT OR Apache-2.0 |
| zeroize | 1.8.x | Apache-2.0 OR MIT |
| x25519-dalek | 2.0.1 | BSD-3-Clause |
| rand | 0.8.8 | MIT OR Apache-2.0 |
| base64 | 0.22.1 | MIT OR Apache-2.0 |
| hex | 0.4.3 | MIT OR Apache-2.0 |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 |
| url | 2.5.9 | MIT OR Apache-2.0 |
| x509-parser | 0.16.0 | MIT OR Apache-2.0 |
| fnv | 1.0.7 | Apache-2.0 / MIT |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 |
| uuid | 1.30.0 | Apache-2.0 OR MIT |
| libc | 0.2.192 (Linux target) | MIT OR Apache-2.0 |
| socket2 | 0.6.7 (Linux target) | MIT OR Apache-2.0 |
| portable-atomic | 1.15.0 (non-64-bit atomic targets) | Apache-2.0 OR MIT |

## 间接依赖 / Transitive dependencies

`Cargo.lock` 共 234 个包（含插件本身与内嵌 `rillroute-core`）。绝大多数第三方包是 MIT 和 Apache-2.0 双许可或其中之一。需要单独留意的：

`Cargo.lock` has 234 packages (including the plugin itself and vendored `rillroute-core`). Most third-party crates are MIT and Apache-2.0 dual-licensed, or one of the two. These need separate attention:

| 许可 / License | Crates |
| --- | --- |
| Unicode-3.0 | icu_collections, icu_locale_core, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, litemap, potential_utf, tinystr, writeable, yoke, yoke-derive, zerofrom, zerofrom-derive, zerotrie, zerovec, zerovec-derive |
| (MIT OR Apache-2.0) AND Unicode-3.0 | unicode-ident |
| CDLA-Permissive-2.0 | webpki-roots 0.26.11, webpki-roots 1.0.12（根证书数据 / root certificate data） |
| BSD-3-Clause | curve25519-dalek, ed25519-dalek, subtle, x25519-dalek |
| ISC | rustls-webpki 0.102.8, rustls-webpki 0.103.17, untrusted |
| Apache-2.0 AND ISC | ring 0.17.14（在锁文件里，是否编进 ARM64 程序待核实 / in the lock file; whether it is compiled into the ARM64 binary is 待核实） |
| Apache-2.0 OR BSL-1.0 | ryu |
| Unlicense OR MIT | memchr |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | constant_time_eq |
| Zlib OR Apache-2.0 OR MIT | tinyvec, lru-slab |
| BSD-2-Clause OR Apache-2.0 OR MIT | zerocopy |

### 本地缓存里没有的包 / Crates not in the local cache

以下 23 个包在 `Cargo.lock` 里，但本地缓存没有，许可待核实。它们大多是 Windows、WebAssembly 等其他平台的依赖，是否编进 ARM64 程序也待核实。

These 23 crates are in `Cargo.lock` but not in the local cache, so their licenses are 待核实. Most are dependencies for other platforms such as Windows and WebAssembly; whether they are compiled into the ARM64 binary is also 待核实.

bumpalo 3.20.4, fiat-crypto 0.2.9, futures-task 0.3.34, futures-util 0.3.34, js-sys 0.3.108, r-efi 7.2.0, wasi 0.11.1+wasi-snapshot-preview1, wasm-bindgen 0.2.131, wasm-bindgen-macro 0.2.131, wasm-bindgen-macro-support 0.2.131, wasm-bindgen-shared 0.2.131, web-time 1.1.0, windows-sys 0.52.0, windows-targets 0.52.6, windows_aarch64_gnullvm 0.52.6, windows_aarch64_msvc 0.52.6, windows_i686_gnu 0.52.6, windows_i686_gnullvm 0.52.6, windows_i686_msvc 0.52.6, windows_x86_64_gnu 0.52.6, windows_x86_64_gnullvm 0.52.6, windows_x86_64_msvc 0.52.6, zerocopy-derive 0.8.66

## 插件网页 / Plugin web page

`assets/` 里的网页和上游 ZTEClash 相同，没有引入新的第三方前端库。是否含有上游自带的第三方前端代码待核实。

The web page in `assets/` is the same as upstream ZTEClash and adds no new third-party front-end libraries. Whether it contains third-party front-end code bundled by upstream is 待核实.
