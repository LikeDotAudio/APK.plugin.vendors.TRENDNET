# PLUGIN.TRENDNET operator manual

← [Manual and Artifacts](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

This manual is in ASD-STE100 Simplified Technical English.

## Purpose

This plugin reads a TRENDnet web-smart switch with SNMP v2c. It shows the system data, the port table and the VLAN table. It cannot write to the switch.

## Before you start

- Turn on SNMP on the switch. SNMP is normally off.
- Make a read-only community on the switch.
- Know the IP address of the switch.
- The broker must run on the node.

CAUTION: SNMP v2c sends the community in clear text. Use a read-only community.

## Start the agent

1. Set `APK_TRENDNET_HOST` to the address of the switch.
2. Set `TRENDNET_COMMUNITY` to the read community.
3. Open a terminal in the APK.audio monorepo.
4. Start the container:

```sh
COMPOSE_PROFILES=switches docker compose -f 'PODS/POD.THICK/PLUGINS/PLUGIN.TRENDNET/Docker/docker-compose.yml' up -d --build
```

5. Subscribe to `APK.audio/System/Protocols/trendnet/Device/+/+`.

## Read the switch by hand

```sh
trendnet-cli --host <address> device
trendnet-cli --host <address> ports
trendnet-cli --host <address> vlans
trendnet-cli --host <address> walk 1.3.6.1.2.1.1
```

## Screen description

The agent has no screen. It gives JSON documents on the bus.

![Port table columns in the source](../%F0%9F%93%B8Shots/columns.png)

The picture shows the output of `sed` on `mib.rs`: the 12 columns of one port row.

## Operate

1. Read `state` first. It tells if the switch answered.
2. Read `device`, `ports` and `vlans`.
3. A switch without Q-BRIDGE-MIB has no `vlans` document.

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| `reachable` is `false` | SNMP is off, or the community is wrong | Check the switch settings |
| No topic at all | The switch never answered, so it has no identity | Check the address |
| `incoming/detail` asks for a host | `APK_TRENDNET_HOST` is empty | Set it and start the stack again |
| The CLI prints `{"error": …}` | The request failed | Read the message |

## Limits

- One agent reads one switch.
- The plugin reads standard MIBs only.
- Tests run against fixtures. SNMP on the real switch is not verified.

*Part of APK.audio. MIT Licence.*
