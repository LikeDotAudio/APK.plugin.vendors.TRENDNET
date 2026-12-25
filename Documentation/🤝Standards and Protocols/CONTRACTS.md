# PLUGIN.TRENDNET contracts

← [Standards and Protocols](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

Every contract that this code keeps. The paths are under `SRC/apkaudio-trendnet/`.

## MQTT topics

| Topic | Direction | Retained | Payload | Kept by |
|---|---|---|---|---|
| `APK.audio/System/Protocols/trendnet/Device/{deviceId}/{state,device,ports,vlans}` | publish | yes (QoS 1) | one envelope each | `SRC/apkaudio-trendnet/src/publish.rs:66` |
| `…/Device/{deviceId}/state` | last will | yes | `reachable: false` | `SRC/apkaudio-trendnet/src/agent.rs:282` |
| `…/trendnet/incoming/detail` | publish | yes | why there is nothing to poll | `SRC/apkaudio-trendnet/src/agent.rs:119` |

The plugin subscribes to no topic of its own.

## Envelope

`schemaVersion` 1, `deviceId`, `host`, `leaf`, `at`, `atMs`, `source` = `apkaudio-trendnet`, `transport` = `snmp-v2c`. The `device`, `ports` and `vlans` leaves add `data`. The `state` leaf has no `data`: it adds `reachable` and then `published` (leaf names) or `error` (`SRC/apkaudio-trendnet/src/publish.rs:109`, `:126`, `:142`). The `deviceId` comes from the hardware address of the switch, never from its IP (`SRC/apkaudio-trendnet/src/publish.rs:74`).

## Command line

| Program | Arguments | Kept by |
|---|---|---|
| `trendnet-agent` | `--host`, `--broker` 127.0.0.1, `--broker-port`, `--interval` 30, `--timeout` 3, `--once` | `SRC/apkaudio-trendnet/src/agent.rs:67` |
| `trendnet-cli` | `--host`, `--community`, `--timeout`, then `device`, `ports`, `vlans`, `get OID`, `walk OID --limit 256` | `SRC/apkaudio-trendnet/src/main.rs:60` |

The agent exits 0 when the switch is silent, and 1 for a local failure.

## Environment

`APK_TRENDNET_HOST` (compose), `TRENDNET_COMMUNITY`, then `SNMP_COMMUNITY`, else `public` (`SRC/apkaudio-trendnet/src/agent.rs:105`).

## Configuration

`SRC/apkaudio-trendnet/config.ini`: `raise` = `compose` and `topic_publish`. No key sets the host.

## Standards

SNMP v2c over UDP 161 (`SRC/apkaudio-trendnet/src/snmp.rs:70`), MIB-II (RFC 1213), IF-MIB, EtherLike-MIB (RFC 3635) and Q-BRIDGE-MIB. BER is written by hand.

## Shared runner contracts

The binary is built on `apk-plugin-runner` (the `APK.plugin.SDK` repository). The runner keeps these contracts for this module. The file paths are those of the monorepo engine tree.

| Contract | Value | Kept by |
|---|---|---|
| Broker | `MQTT_HOST`, `MQTT_PORT`, `APK_MQTT_USERNAME`, `APK_MQTT_PASSWORD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:338`, `DISCOVERY.Engine/SRC/RUNNER/src/session.rs:27` |
| Config, retained | `APK.audio/System/Protocols/trendnet/config` (`config.ini` as JSON), `/status` = `online`, `/host` on a broker that the bench owns | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:181` |
| Last will, retained | `APK.audio/System/Protocols/trendnet/incoming/state` = `unavailable` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:36` |
| Tick | `APK.audio/System/Protocols/trendnet/incoming/telemetry` with `uptime_s`, `pid`, `last_tick_age_s` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:68` |
| API description, retained | `APK.audio/System/Protocols/trendnet/incoming/api`; `APK.audio/System/Protocols/trendnet/outgoing/api_get` asks for it again | `DISCOVERY.Engine/SRC/RUNNER/src/api.rs:5` |
| Self test | `APK.audio/System/Protocols/trendnet/outgoing/selftest` and `/outgoing/selftest_run`; the result comes back in `incoming/` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:337` |
| Config override | `APK_PLUGIN_CONFIG` = a `config.ini` file that replaces the compiled-in one | `DISCOVERY.Engine/SRC/RUNNER/src/group.rs:34` |
| Watchdog and stop | `APK_PLUGIN_STALL_SECS` (default 120), `APK_PLUGIN_DRAIN_SECS` (default 8), `APK_POD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:370` |
| Command line | no argument runs the agent; `--help` and `--version` print and exit | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:365` |
| Disable | `enabled = false`: the process idles and reports "disabled in config" | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:434` |
| Loopback telemetry | `GET /status` and `GET /telemetry` on `127.0.0.1:8219`; `APK_TELEMETRY_PORT` moves it, `0` turns it off | `agent.toml` `[telemetry]`, `DISCOVERY.Engine/SRC/RUNNER/src/loopback.rs:53` |

## Data payloads

All under `SRC/apkaudio-trendnet/src/`.

| Leaf | Fields | Kept by |
|---|---|---|
| `device` | `sysDescr`, `sysObjectID`, `sysUpTimeTicks`, `sysUpTimeSeconds`, `sysContact`, `sysName`, `sysLocation`, `sysServices`, `ifNumber`, `notImplemented` | `mib.rs:147`, `:299` |
| `ports` | `count`, `up`, `ports[]`, `errors`; a row has `ifIndex`, `descr`, `type`, `typeName`, `speedBps`, `mac`, `admin`, `adminCode`, `oper`, `operCode`, `inOctets`, `inErrors`, `outOctets`, `outErrors`, `alias`, `duplex`, `duplexCode` | `mib.rs:202`, `:353`, `:419` |
| `vlans` | `count`, `vlans[]` (`vlanId`, `name`, `egress`, `untagged`), `bridgePorts[]` (`bridgePort`, `pvid`, `ifIndex`), `errors`; absent when the switch has no table | `mib.rs:483`, `:603`, `:651` |
| Raw values | non-printable bytes become `{hex}`; exceptions `noSuchObject`, `noSuchInstance`, `endOfMibView` | `snmp.rs:119` |

`ports` is the join: `deviceId` is made from BRIDGE-MIB `dot1dBaseBridgeAddress`, else the first non-zero `ifPhysAddress` (`mib.rs:322`). A switch that answers with another address is marked unreachable and learned again (`agent.rs:307`).

## SNMP session

Community string, 3 attempts per request, `--timeout` seconds each, reply of at most 8192 bytes, table walk of at most 512 rows (4094 for VLANs); a host with no port gets 161; IPv6 literals are refused (`snmp.rs:75`, `:83`, `:194`, `mib.rs:99`).

## Command output and exit codes

`trendnet-cli` prints JSON; a failure prints `{"error": ...}` on stderr and exits 1 (`main.rs:156`). The example `stub_snmp_switch` takes `--port N` and `--community S`, listens on 127.0.0.1 only and serves a fake MIB-II table (`examples/stub_snmp_switch.rs:380`).

## Exported API

Crate `apkaudio_trendnet`: modules `mib`, `publish`, `snmp`, `self_test`.

## Container and build

| Item | Contract | Kept by |
|---|---|---|
| Compose | project `apk-audio`, service `trendnet`, container `Plugin-TRENDNET`, profile `switches`, extends `plugin-bridge` | `Docker/docker-compose.yml` |
| From `plugin-bridge` | bridge network with `host.docker.internal`, `MQTT_HOST` from `APK_PLUGIN_BRIDGE_MQTT_HOST` (default `broker`), all capabilities dropped, read-only root, shared log and MAC cache volumes, healthcheck `apk-plugin-health` | `DISCOVERY.Engine/Docker/plugin-base.yml` |
| Other | `command` `trendnet-agent --host ${APK_TRENDNET_HOST}`; environment `TRENDNET_COMMUNITY`; one container for each switch | `Docker/docker-compose.yml` |
| CI | reusable workflow `APK.plugin.SDK/.github/workflows/plugin-ci.yml@sdk-v2.5` | `.github/workflows/ci.yml` |

## Self-test checks

Names in the report, kept by `SRC/src/self_test.rs`: `landing_spots_build`, `config_section_still_names_this_module`, `an_oid_round_trips`, `an_oid_that_is_not_one_is_refused`, `a_port_status_code_has_a_name`. The exported entry is `self_test_json(depth_word)`.

## Log lines and problem records (shared runner)

| Topic | Retained | Content | Kept by (engine tree) |
|---|---|---|---|
| `APK.audio/System/Log/trendnet/{level}` | no | contract `LogLine` | `DISCOVERY.Engine/SRC/RUNNER/src/report.rs:5`, `:273` |
| `APK.audio/System/Problems/trendnet/{key}` | yes, cleared when the fault ends | contract `ProblemRecord` | `DISCOVERY.Engine/SRC/RUNNER/src/report.rs:177`, `:185` |

## Audit coverage

Line-by-line contract audit. Blank lines, punctuation-only lines, comment lines, Rust `use` lines and `#[cfg(test)]` modules were filtered out before reading; their contents are not audited.

Read: `Docker/docker-compose.yml`, `.github/workflows/ci.yml`, in `SRC/apkaudio-trendnet/`: `Cargo.toml`, `agent.toml`, `config.ini`, `examples/stub_snmp_switch.rs`, `src/agent.rs`, `lib.rs`, `main.rs`, `mib.rs`, `publish.rs`, `self_test.rs`, `snmp.rs`, `tests/loopback_agent.rs`.

Not read: `README.md` and other `Documentation/` pages, lock files, pictures, `.gitignore`.

The runner line references under `DISCOVERY.Engine/SRC/RUNNER/` belong to another repository. Only those lines and their neighbours were checked, not that whole source.

*Part of APK.audio. MIT Licence.*
