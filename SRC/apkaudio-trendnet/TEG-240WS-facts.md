# TEG-240WS — the switch on the bench, measured

The unit `config.ini` describes. Until 2026-09-25 its `host` was a hole and its
SNMP an open question because nothing here could reach it (PLAN-504.01, blocked
on physical access). Physical access happened: a second NIC was added to the
host (`enp5s0f0`, `a0:36:9f:2a:c7:78`), cabled straight to the switch, and the
web UI answered. This is what it said.

## System Information — read from the web UI 2026-09-25

| Field | Value |
|---|---|
| Product Name | TEG-240WS |
| Firmware Version | **3.02.03** |
| Protocol Version | 2.001.003 |
| MAC Address | **00-14-d1-1e-a0-5f** |
| System Name | *(blank — post factory reset)* |
| Location Name | *(blank — post factory reset)* |
| IP Address | 192.168.0.1 |
| Subnet Mask | 255.255.255.0 |
| Default Gateway | 192.168.0.254 |
| Trap IP | 0.0.0.0 |
| Login Timeout | 5 minutes |
| UI copyright | © 2008 TRENDnet |

## Hardware revision — C1.0R / C2.0R

Firmware `3.02.03` is TRENDnet's **combined C1.0R + C2.0R image**
(`FW_TEG-240WS_C1.0R_C2.0R(3.02.03).zip`). The old-style login page — bare
HTTP/0.9, `cgi_index`, `gform.js` — is the C-generation UI, not the D1. So this
is a **C-revision** unit. The correct vendor set for it is the C2 MIB in
`Vendor Files/MIB/` plus, outside git since 2026-10-31, the datasheet, the five
C-gen firmware images incl. the running 3.02.03, the C1.0R + C2.01 user guides
and the management utility (`Documentation/archive/README.md` lists each with
its checksum and how to get it back) — NOT the TEG-2**04**WS files that were there by mistake.

## Reaching it

- **On the bench now:** DHCP, lease **`44.44.44.155`** (System Name
  `APK-LAB-SWITCH`, Location `APK-LAB`). Web UI `http://44.44.44.155/`, answers
  ICMP and HTTP. **It is a DHCP lease — identity is the MAC, not this address.**
  This is the address written into `switches.json` (switch-4).
- **Login:** password `admin`, **no username**.
- **Point-to-point / recovery:** factory default is `192.168.0.1` (not the
  `192.168.10.200` a D1 would use). To reach a default/static unit on a direct
  cable, give the bench NIC an address on its subnet, e.g. `192.168.0.250/24` on
  `enp5s0f0`, `never-default`, so the host's `44.44.0.0/16` default route is
  untouched.
- Only **TCP/80** answered (no 443/22/23). The page speaks **HTTP/0.9** (no
  status line, no headers) — a normal client rejects it; fetch with
  `curl --http0.9`.
- On a freshly cabled link it can look dead to `ping` until ARP resolves —
  that was the first-contact symptom, not a real ICMP drop. Identity is the MAC.

## What it was before the reset

At first contact it was live but on a foreign subnet: IP `192.168.1.11`, System
Name `RLH-Main-Sw`, Location `LAN Closet`, same MAC. That config was cleared by
a front-panel factory reset (hold Reset ~10 s) to recover the unknown password.
If the previous config mattered, it is gone.

## Still open

- **SNMP is still unverified** — `config.ini` says the crate is MIB-II-only for
  exactly this reason. SNMP ships **disabled** on this line; it and its
  read-only community must be turned on in the web UI first. The one command
  that settles it now has an address to use:
  `trendnet-cli --host 192.168.0.1 --community <ro-string> device`.
- `switches.json` (switch-4) now carries `host: 44.44.44.155`, the live DHCP
  lease, plus the MAC, firmware and `network: 44.44.0.0/16`. Because it is a
  **DHCP** address it can move on a re-lease — the MAC is the durable identity,
  and a re-check is a ping/ARP for `00:14:D1:1E:A0:5F`, not a fixed IP.
