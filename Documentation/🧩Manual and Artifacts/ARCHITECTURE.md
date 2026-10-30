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
run: MqttOptions + Last Will on Device/{host}/state (retained)
     broker_backoff::drain paces reconnects
     every --interval: poll_once
poll_once: snmp::Session::open(host, community, timeout)   fresh UDP socket
     mib::device  → send "device"     (system group)
     mib::ports   → send "ports"      (IF-MIB columns folded by ifIndex, EtherLike duplex)
     mib::vlans   → Some → send "vlans"; None → no leaf
     send "state" = reachable + leaves | unreachable + why
send: publish::device_topic + publish::envelope, retained, QoS 1
```

| File | Owns |
|---|---|
| `src/snmp.rs` | SNMPv2c BER encode/decode, `Session` (GET, GETNEXT, walk, retries, timeout) |
| `src/mib.rs` | OIDs and decoding of the system group, interface table, duplex, Q-BRIDGE VLANs/PVIDs |
| `src/publish.rs` | topic grammar (`APK.audio/System/Protocols/trendnet/Device/{host}/{leaf}`), envelopes |
| `src/agent.rs` | the bus agent |
| `src/main.rs` | `trendnet-cli` |
| `src/self_test.rs` | `Depth::Own` checks run by the runner and `cargo test` |
| `config.ini` | `[trendnet]` section; no key is read by either binary — the runner publishes it as the module's description |
| `examples/stub_snmp_switch.rs` | MIB-II-only fixture agent (second process) |
| `tests/loopback_agent.rs` | in-process SNMP agent driving `Session` over a real socket |
| `TEG-240WS-facts.md` | what the bench unit said, 2026-09-25 |

`Vendor Files/` holds the manuals, datasheets, MIB zip, firmware and utility; no code reads it.
