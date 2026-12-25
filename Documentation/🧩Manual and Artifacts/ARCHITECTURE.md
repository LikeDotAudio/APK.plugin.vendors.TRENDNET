# Architecture — PLUGIN.TRENDNET

## Use it

- One container per switch: `APK_TRENDNET_HOST=<switch> TRENDNET_COMMUNITY=<ro> COMPOSE_PROFILES=switches docker compose -f PODS/POD.THICK/PLUGINS/PLUGIN.TRENDNET/Docker/docker-compose.yml up -d --build`.
- Ask a switch once, no broker: `trendnet-cli --host <switch> -c <community> device|ports|vlans|get <oid>|walk <oid>` (JSON on stdout).
- Poll once onto a broker, no runner: `trendnet-agent --host <switch> --once --broker <b> --broker-port <p>`.
- Bench without a switch: `cargo run -p apkaudio-trendnet --example stub_snmp_switch -- --port <high port>`, then point the agent at it.

## Inside

```
trendnet-agent (src/agent.rs::main)
  --once → run(cli, broker)                     one poll, own MQTT session
  else   → apk_plugin_runner::serve(token "trendnet", config.ini, self_test_json)
             └ run(cli, host, port)
run: learn_identity — mib::hardware_address → publish::device_id (contract id from the MAC);
       nothing published until the switch answers
     watch: apk_plugin_runner Session (unique client id) + Last Will on Device/{deviceId}/state (retained)
       the session's drain paces reconnects on the house backoff
       every --interval: poll_once; a different MAC at the host → old state says it left, re-learn
poll_once: snmp::Session::open(host, community, timeout)   fresh UDP socket
     mib::hardware_address → same switch?
     mib::device  → send "device"     (system group)
     mib::ports   → send "ports"      (IF-MIB columns folded by ifIndex, EtherLike duplex)
     mib::vlans   → Some → send "vlans"; None → no leaf
     send "state" = reachable + leaves | unreachable + why
send: publish::device_topic + publish::envelope (schemaVersion 1), retained, QoS 1
```

| File | Owns |
|---|---|
| `src/snmp.rs` | SNMPv2c BER encode/decode (one `read_tlv`; OIDs through LIB.SNMP's `Oid`), `Session` (GET, GETNEXT, walk, retries, timeout) |
| `src/mib.rs` | OIDs and decoding of the system group, interface table, duplex, Q-BRIDGE VLANs/PVIDs, the hardware address |
| `src/publish.rs` | device id (`identity::device_id_for` from the MAC), topic (`APK.audio/System/Protocols/trendnet/Device/{deviceId}/{leaf}` via `topics::protocols`), envelopes |
| `src/agent.rs` | the bus agent |
| `src/main.rs` | `trendnet-cli` |
| `src/self_test.rs` | `Depth::Own` checks run by the runner and `cargo test` |
| `config.ini` | `[trendnet]` section with `topic_publish` only (the shell reads it); the runner publishes it as the module's description |
| `examples/stub_snmp_switch.rs` | MIB-II-only fixture agent (second process) |
| `tests/loopback_agent.rs` | in-process SNMP agent driving `Session` over a real socket |
| `TEG-240WS-facts.md` | what the bench unit said, 2026-09-25 |

`Vendor Files/MIB/` holds the MIB zip (on disk, git-ignored). The manuals, datasheet, firmware and utility
live outside git in `Documentation/archive/` (gitignored, owner decision 2026-10-31); its README
lists each file with its SHA-256 and the commit to restore it from. No code reads any of them.

## One SNMP stack — the decision (audit 2026-10-30)

Three crates speak SNMP: this one, PLUGIN.SNMP (`apkaudio-mib`) and LIB.SNMP (`apkaudio-snmp`).
They are not three answers to one question:

| Crate | Job |
|---|---|
| **LIB.SNMP** | the one OID grammar and BER codec (`Oid::parse`, `to_ber`, `from_ber`, `longest_prefix`) — the shared kernel |
| **PLUGIN.SNMP** | the MIB-driven engine for ANY switch: compiles a MIB to a schema, reads AND writes (the MIB-driven switch UI; the TEG-240WS is its first fixture). Its write path is the reason it exists and is kept. |
| **PLUGIN.TRENDNET** | a read-only, fixed-OID publisher of one switch's standard tables (MIB-II, IF-MIB, EtherLike, Q-BRIDGE) to the bus, keyed by the switch's MAC |

So this crate is NOT retired into PLUGIN.SNMP: a retained, read-only per-switch tree has no write
surface to share, and folding it into the MIB engine would put a write path one flag away from a
publisher that promises never to write. What converges is the CODEC: `snmp.rs`'s OID
encode/decode and dotted forms ARE `apkaudio_snmp::Oid` (`to_ber`, `from_ber`, `parse`,
`Display`), taken by git at `snmp-v0.2.0` and patched to `members/LIB.SNMP` in the engine;
test `oids_decode_as_lib_snmp_does` holds the vectors.

