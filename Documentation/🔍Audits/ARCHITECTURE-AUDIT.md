# 🔍 Architecture audit — PLUGIN.TRENDNET (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
It reads a TRENDnet web-smart switch (written against the TEG-240WS) over SNMPv2c, one container per switch, and publishes the switch's tables retained. Read-only: it never writes to the switch. Rust crate `apkaudio-trendnet`, about 3.4k lines (`src/` + `tests/`), plus 6.4 MB of vendor files.
**What I sampled:** `SRC/apkaudio-trendnet/Cargo.toml`, `src/agent.rs`, `src/publish.rs`, `src/snmp.rs`, `src/mib.rs`, `tests/loopback_agent.rs`, `Docker/docker-compose.yml` and `.github/workflows/ci.yml`.

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| APK.plugin.SDK (`apk-plugin-runner`, `apkaudio-contracts`) | git tag `sdk-v0.5`; `contracts::topics::{sanitize_segment, is_segment, parse, ROOT}`, `broker_auth` | Conformist to Published Language |
| DISCOVERY.Engine | compose `extends:` `plugin-base.yml` (`plugin-bridge`), workspace member, shared image | Customer |
| The switch | UDP 161, SNMPv2c GET/GETNEXT through its own BER codec (`src/snmp.rs`) | Anti-Corruption Layer |
| Bus | `APK.audio/System/Protocols/trendnet/Device/{deviceId}/{ports,vlans,state,…}` retained, `deviceId` from the switch MAC, `schemaVersion` on every document | Published Language |
| PLUGIN.SNMP (`apkaudio-mib`), LIB.SNMP | `apkaudio-snmp` by git `snmp-v0.2.0` (engine `[patch]` → `members/LIB.SNMP`); roles split by decision (ARCHITECTURE "One SNMP stack") | Shared Kernel |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 3 | Clean SDK- and LIB-tag dependencies; the compose `extends`/volume include is the house pattern; only the MIB of the vendor files is in git (the rest in a gitignored archive with a README). |
| Boundary Integrity | 3 | SNMP behind `snmp::Session`; topics contract-built and keyed by the switch MAC; the broker session is the runner's. |
| Duplication Control | 3 | Roles of the three SNMP crates decided; one TLV reader; OIDs through LIB.SNMP's `Oid` (`snmp-v0.2.0`). |
| Testing & Contracts | 3 | 54 tests including an in-process SNMP fixture, OID vectors shared with LIB.SNMP, topic parse-back, schema version, SDK CI at `@sdk-v0.5`. |
| Change management | 2 | SDK pinned by tag, CI pinned, documents carry `schemaVersion`. Never verified on the real switch. |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good: a real anti-corruption layer.** `src/snmp.rs` is the only code that speaks to the switch, using std `UdpSocket` with no extra crate, and both binaries reach the wire through the same `snmp::Session`. The OIDs are MIB-II, IF-MIB and Q-BRIDGE only, with nothing vendor-private.
2. **Good: contracts used for topic grammar and identity.** `src/publish.rs` builds topics with `topics::protocols` and the device id with `identity::device_id_for` from the MAC; its tests parse every built topic back.
