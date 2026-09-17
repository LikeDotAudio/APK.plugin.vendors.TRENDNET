# APK:plugin:TRENDNET

TRENDnet switch tables over SNMP, one container per switch.

| | |
|---|---|
| **Recipe** | `Docker/docker-compose.yml` — no Dockerfile: it runs a binary from the shared plugin image built by `APK:plugins:Build` |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.vendors.TRENDNET.git) — crate `SRC/apkaudio-trendnet`, bin `trendnet-agent`; built by the shared plugin image |
| **Profile** | `switches` |
| **Talks to** | the broker only |

A real binary nothing ran. Moved into its own container by PLAN-3316.01.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*
