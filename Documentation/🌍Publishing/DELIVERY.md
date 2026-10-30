# Delivery — PLUGIN.TRENDNET

| | |
|---|---|
| **Source** | this repo, https://github.com/LikeDotAudio/APK.plugin.vendors.TRENDNET.git, submodule at `PODS/POD.THICK/PLUGINS/PLUGIN.TRENDNET`; crate `SRC/apkaudio-trendnet`, a member of the `PODS/POD.THICK/DISCOVERY.Engine/SRC` workspace |
| **Built by** | `PODS/POD.THICK/DISCOVERY.Engine/Docker/Dockerfile`, which copies all of `PODS/POD.THICK/PLUGINS` and builds every workspace bin into the shared image `apk-plugins:local` (`trendnet-agent`, `trendnet-cli` in `/usr/local/bin`) |
| **Container** | `Plugin-TRENDNET`, service `trendnet` in `Docker/docker-compose.yml`, `extends: plugin-bridge` (`DISCOVERY.Engine/Docker/plugin-base.yml`), profile `switches`, command `trendnet-agent --host ${APK_TRENDNET_HOST}` |
| **Started by** | DockTor bringing up project `apk-audio` (`DISCOVERY.Engine/Docker/docker-compose.yml` `include:`s this file) on a node whose roles name `switches` |
| **Lands** | retained topics under `APK.audio/System/Protocols/trendnet/`; no port, no page, no live URL |

## Test

```bash
cd PODS/POD.THICK/DISCOVERY.Engine/SRC
cargo test -p apkaudio-trendnet --all-targets   # lib, bin and loopback tests (47 at last run); no switch, no broker
```

`Documentation/🧩Manual and Artifacts/SMOKE.md` is written by `.apk.scripts/smoke.py`.

## Not automated

- No CI workflow in this repo.
- Nothing tests against the real TEG-240WS; its SNMP is unverified (`SRC/apkaudio-trendnet/TEG-240WS-facts.md`).
- A second switch needs a second compose service by hand; there is no per-switch generator.
- Image rebuild after a change, submodule push and root bump (`.apk.scripts/deploy_all.py`) are run by hand.
