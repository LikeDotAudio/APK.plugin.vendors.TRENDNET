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

`schemaVersion` 1, `deviceId`, `host`, `leaf`, `at`, `atMs`, `source`, `transport` = `snmp-v2c`, `data` (`SRC/apkaudio-trendnet/src/publish.rs:109`). The `deviceId` comes from the hardware address of the switch, never from its IP (`SRC/apkaudio-trendnet/src/publish.rs:74`).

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

*Part of APK.audio. MIT Licence.*
