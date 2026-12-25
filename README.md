# APK:plugin:TRENDNET

**Documentation:** [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) · [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md) · [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md) · [Development ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)

TRENDnet switch tables over SNMP, one container per switch. Reads a web-smart
switch (written against the TEG-240WS) over SNMPv2c — MIB-II, IF-MIB,
EtherLike-MIB duplex and, when present, Q-BRIDGE-MIB VLANs — and publishes what
it heard, retained. It never writes to a switch.

| | |
|---|---|
| **Recipe** | `Docker/docker-compose.yml` — no Dockerfile: the service `trendnet` `extends` `plugin-bridge` in `PODS/POD.THICK/DISCOVERY.Engine/Docker/plugin-base.yml` and runs `trendnet-agent --host ${APK_TRENDNET_HOST}` from the shared plugin image `DISCOVERY.Engine/Docker/Dockerfile` builds |
| **Container** | `Plugin-TRENDNET`, compose project `apk-audio`, profile `switches`; community from `TRENDNET_COMMUNITY` |
| **Source** | `SRC/apkaudio-trendnet/` (this repository — https://github.com/LikeDotAudio/APK.plugin.vendors.TRENDNET.git) — crate `apkaudio-trendnet`, a member of the `DISCOVERY.Engine/SRC` cargo workspace; bins `trendnet-agent` (`src/agent.rs`, on `apk-plugin-runner`) and `trendnet-cli` (`src/main.rs`) |
| **Talks to** | the broker, and one switch on UDP 161 |
| **Bench unit** | `SRC/apkaudio-trendnet/TEG-240WS-facts.md` — what the TEG-240WS on the bench said, measured 2026-09-25. SNMP on it is still unverified |
| **Vendor files** | `Vendor Files/MIB/` — the MIB zip (on disk, git-ignored). Manuals, datasheet, firmware and the Windows utility are also outside git, in `Documentation/archive/` (gitignored; its README lists each file, checksum and how to fetch it again) |

A real binary nothing ran. Moved into its own container by PLAN-3316.01.

## Run, build, test

```bash
APK_TRENDNET_HOST=<switch> TRENDNET_COMMUNITY=<read-only> \
  COMPOSE_PROFILES=switches docker compose -f 'PODS/POD.THICK/PLUGINS/PLUGIN.TRENDNET/Docker/docker-compose.yml' up -d --build

# From PODS/POD.THICK/DISCOVERY.Engine/SRC (the workspace root):
cargo test -p apkaudio-trendnet          # unit tests + tests/loopback_agent.rs (an in-process SNMP fixture)
cargo run -p apkaudio-trendnet --bin trendnet-cli -- --host <switch> -c <community> device
cargo run -p apkaudio-trendnet --example stub_snmp_switch     # a MIB-II-only fixture agent, not a TEG-240WS
```

`trendnet-cli` subcommands: `device`, `ports`, `vlans`, `get <oid>`, `walk <oid>` — JSON on stdout.
`trendnet-agent` flags: `--host` (required), `--interval` (30 s), `--timeout` (3 s), `--once` (poll once and
exit, without the runner; only then are `--broker` / `--broker-port` read). The community comes from
`TRENDNET_COMMUNITY`, else `SNMP_COMMUNITY`, else `public` — never argv.

## On the bus

| Topic | Kept? | What |
|---|---|---|
| `APK.audio/System/Protocols/trendnet/Device/{deviceId}/state` | retained | `reachable` + which leaves were read, or `reachable: false` + why; also the per-switch last will |
| `…/Device/{deviceId}/device` | retained | the system group as one object |
| `…/Device/{deviceId}/ports` | retained | the interface table, decoded rows per `SWITCH_PORTS_ROW.md` (`src/mib.rs` `COLUMNS`) |
| `…/Device/{deviceId}/vlans` | retained | Q-BRIDGE static VLANs — absent, not empty, when the switch does not implement it |
| `APK.audio/System/Protocols/trendnet/config`, `/incoming/…`, `/outgoing/selftest[_run]` | per the runner | `apk-plugin-runner` |

`{deviceId}` is the contract id `identity::device_id_for("trendnet", mac)` through `sanitize_segment`
(`trendnet_00_14_D1_1E_A0_5F` for the bench unit), where the MAC is the switch's `dot1dBaseBridgeAddress`, else its
first real `ifPhysAddress` (`mib::hardware_address`) — never the IP, which is a DHCP lease. Every envelope carries
`deviceId` and `host`. A switch that has never answered has no id and nothing is published for it (stderr says
why); a different MAC at the same address is a different switch, and the old branch's `state` says it left.
`SRC/apkaudio-trendnet/config.ini` holds one key, `topic_publish`, which the shell reads; neither binary reads it.

## When something goes wrong

- A known switch that stops answering is a fact, published: `state` says `reachable: false` and why. The agent
  keeps polling.
- One read failing does not abort the tick: a switch that answers the system group and refuses the interface
  table still has its `device` leaf published, and the failure lands in `state` (`poll_once`).
- No Q-BRIDGE-MIB is silent, not a fault: `vlans` is simply not published.
- The UDP socket is opened per tick, so a moved neighbour entry cannot leave the agent quietly deaf.
- The broker going away is paced by `broker_backoff`; the will on `Device/{deviceId}/state` says the agent is gone.
- The loop calls `apk_plugin_runner::tick()` before each poll, per leaf read and every 15 s between polls, so a
  poll wedged past `APK_PLUGIN_STALL_SECS` (120 s) is a runner exit and a restart.
- `APK_TRENDNET_HOST` unset leaves `--host` empty, which is refused: the agent puts the reason on
  `APK.audio/System/Protocols/trendnet/incoming/detail` (retained) and waits; `incoming/state` and its will stay
  the runner's. `--once` exits 1 (`say_unavailable`, `src/agent.rs`).

## Philosophy

- **Read, never write.** `src/snmp.rs` has no SetRequest and neither binary has a write path; a VLAN or port
  change to real hardware goes through a path a human confirmed (`src/lib.rs`, `src/agent.rs`). Give it a
  read-only community so the switch enforces it too.
- **Standard MIBs only, nothing vendor-private.** Every OID is MIB-II / IF-MIB / EtherLike / Q-BRIDGE; mirroring,
  QoS and ACLs are absent on purpose (`src/mib.rs`).
- **Absent is not empty.** No `vlans` leaf means "never asked to have one"; an empty table means "configured and
  empty"; no `poe` / `neighbors` leaf because guessing would draw "all off" (`src/mib.rs`).
- **No SNMP crate.** SNMPv2c GET/GETNEXT is a hundred lines of BER over `std::net::UdpSocket`, and the workspace
  builds offline from a committed lock (`SRC/apkaudio-trendnet/Cargo.toml`, `src/snmp.rs`).
- **One process, one switch.** An unreachable switch cannot stall another in a shared loop, and every topic and
  the will carry the host (`src/agent.rs`, PLAN-959.02).
- **Secrets off argv.** The daemon's community comes from the environment, because argv sits in
  `/proc/<pid>/cmdline` (`src/agent.rs`).
- **A fixture is not evidence about hardware.** The stub and the loopback test encode BER independently and say
  so; a green run measures the agent, never the switch (`examples/stub_snmp_switch.rs`,
  `tests/loopback_agent.rs`).
- **Two binaries, one library.** The CLI answers one question; the agent is a separate program, not a `--daemon`
  flag, and both use the same `snmp::Session` (`src/lib.rs`, `Cargo.toml`).

## Wiki

The depth — principles, architecture, delivery, smoke results — is in the wiki: [Documentation/README.md](Documentation/README.md).

## Plans

Plans live only in `Documentation/🛣Roadmap/roadmap.htm` at the root of APK.audio.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 2/2 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
