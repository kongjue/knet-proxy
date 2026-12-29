[简体中文](README.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/mark-dark.svg">
  <img src="docs/assets/mark.svg" width="56" alt="KNet">
</picture>

# KNet Proxy

KNet Proxy optionally routes IPv4 TCP traffic directly or through selected exits. UDP and IPv6 are outside its scope.

**KNet 0.8.0 · unreleased** · Plugin version 1.0.5, package ID `zteclash`.

| Repository | Role |
| --- | --- |
| knet | Required router service and built-in recovery page |
| knet-console | Separately installed management UI requiring the KNet base |
| knet-proxy | Optional proxy for IPv4 TCP only |

## Features

Import subscriptions, test and select exits, update or restore rules, diagnose DNS and review 30- or 90-day usage.

![Proxy policy groups, current exit, and available nodes](docs/assets/proxy-groups.png)

![Proxy traffic, exit regions, and usage statistics](docs/assets/proxy-traffic.png)

Only the Nebula MAX (SR1010) has had substantial hardware testing. Other models remain unconfirmed. Device rate limits and scheduled blocking still need hardware validation.

## Install and update

Back up the router configuration and retain working packages. KNet has no one-click installer yet. For initial access, see the [ZTEPlus](https://github.com/MiohalationM/zteplus) documentation.

1. Manually select the **KNet base package** for your model in the upstream toolbox.
2. Open the base management address, set a password or sign in, then upload `knet-console-0.8.0.kpkg` on the recovery page. Start a trial. The UI confirms automatically after loading or falls back after 120 seconds.
3. For proxy support, import `zteclash-1.0.5-arm64.kpkg` locally in plugin management, configure it and enable it.

Update the base first, then import and try the new UI. Update plugins separately. Both UI and plugin packages use `.kpkg` and also accept `.rpkg`. A KNet update feed and curated plugin list are planned.

## Recovery

Open `/ui/rescue` on the same management host. Sign in to inspect the fallback reason, reinstall or revert the UI, or disable all plugins. Use `/ui/default` to leave recovery in this browser. If recovery also fails, check local connectivity and the base service.

## Build from source

Use PowerShell on Windows, Rust stable, Node.js and xz. Run `go build ./cmd/rpkg` in the base’s `src/zteplus` and place the Windows executable at `scripts/rpkg.exe` in this project. The script uses a local development key by default and writes to `dist/`.

```powershell
rustup target add aarch64-unknown-linux-musl
./scripts/pack.ps1
```

## Source layout

`src/` contains the Rust service, `assets/` the UI, `geosite/` rule data, `package/` the manifest and `scripts/` the packager.

## License and origins

Based on [ZTEClash](https://github.com/longwudf/zteplus-plugin-zteclash) 1.0.5 · longwudf · GPL-3.0-only · [LICENSE](LICENSE)

See the [changelog](CHANGELOG.md) for KNet changes.

## Safety and disclaimer

Use only on your own equipment. Back up first and restrict management access to trusted networks. You assume the risk of outages or lost settings. This unofficial project is unaffiliated with and has no authorization or endorsement from ZTE, Ubiquiti or upstream authors.
