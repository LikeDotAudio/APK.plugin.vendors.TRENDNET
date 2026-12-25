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
cargo test -p apkaudio-trendnet --all-targets   # lib, bin and loopback tests (54 at last run, 2026-10-31); no switch, no broker
```

`Documentation/🧩Manual and Artifacts/SMOKE.md` is written by `.apk.scripts/smoke.py`.

## Not automated

- CI: `.github/workflows/ci.yml` runs the SDK's `plugin-ci.yml@sdk-v0.9` — red on GitHub until the repository secret `APK_DEPS_TOKEN` is set (the crate links the private LIB.SNMP (`snmp-v0.3.0`); the 2026-10-31 run fails `cargo test` at `could not read Username`) — needs owner. A standalone build is green locally (last bullet); in the monorepo the engine `[patch]` resolves the same names to the checkout.
- Nothing tests against the real TEG-240WS; its SNMP is unverified (`SRC/apkaudio-trendnet/TEG-240WS-facts.md`).
- A second switch needs a second compose service by hand; there is no per-switch generator.
- Image rebuild after a change, submodule push and root bump (`.apk.scripts/deploy_all.py`) are run by hand.

## Delivered from the 2026-10-30 audit

PLUGIN.TRENDNET is one agent of the shared plugin image (`apk-plugins:local`, DISCOVERY.Engine workspace member), running as `Plugin-TRENDNET` (profile `switches`).

- **Identity by MAC, not IP (topic and client id)** — the `Device/{deviceId}` tree was keyed on the switch's MAC (`dot1dBaseBridgeAddress`, else the first real `ifPhysAddress`) by f2eea77 (LOOSE-sdk-plugin-trendnet, RP-12); the host is a field and nothing is published before the first read. Now the client id is no longer derived from the switch at all: both sessions are `apk_plugin_runner::session::Session` (unique per node and process), the per-switch retained will kept. Verified: `cargo test -p apkaudio-trendnet` (54 pass across lib, bins, loopback).
- **One SNMP stack (decision + codec)** — decided and recorded in ARCHITECTURE ("One SNMP stack"): LIB.SNMP is the codec, PLUGIN.SNMP the MIB-driven read+write engine (kept for the MIB-driven switch UI), this crate the read-only fixed-OID publisher. `snmp.rs` has one `read_tlv` and its `read_oid` now decodes every sub-identifier before splitting the first (it mis-split a multi-byte first one, e.g. `2.999`); test `oids_decode_as_lib_snmp_does` holds it to LIB.SNMP's vectors. Adopting `apkaudio_snmp::Oid` itself: waiting on foundation W03 LIB.SNMP push (handoff filed for the engine `[patch]`).
- **Payload version** — the envelope and both `state` documents carry `schemaVersion` (1); test `every_document_carries_the_schema_version`.
- **CI pinned** — `plugin-ci.yml@sdk-v0.5` (since re-pinned to `sdk-v0.7`).
- **Compose** — copied volume block replaced by `include:` of the engine's `plugin-volumes.yml` (`docker compose config` byte-identical). The `extends:` of plugin-base.yml: Kept by design (house plugin pattern, PRINCIPLES).
- **RP-04 unread config keys** (from the SDK/contracts audit) — done in f2eea77: `enabled` and `inventory` removed from `config.ini`; confirmed in source.
- **RP-01 say_unavailable owns no state** (SDK/contracts audit) — done in f2eea77 (detail only, no will); test `the_unavailable_session_owns_no_state_and_backs_off`, now also requiring the runner's `Session`.
- **RP-08 fixed-sleep reconnect** (SDK/contracts audit) — done in f2eea77 (`broker_backoff::drain`); now the runner's `Session` drain, same backoff.
- **RP-12 tree keyed by host/IP** (SDK/contracts audit) — done in f2eea77 (`identity::device_id_for` from the MAC); confirmed by `the_branch_is_the_hardware_address_not_the_ip`.
- **OIDs through LIB.SNMP's `Oid` (#1, was waiting on the LIB.SNMP push)** — `apkaudio-snmp = { git = …APK.plugin.protocol.SNMP, tag = "snmp-v0.2.0" }`; `snmp.rs` `encode_oid`/`read_oid`/`oid_to_dotted`/`oid_from_dotted` are now `Oid::to_ber`/`from_ber`/`Display`/`parse` (the local base-128 codec is gone; an empty OID on argv is still refused). The engine resolves it through `[patch."…APK.plugin.protocol.SNMP"] apkaudio-snmp = { path = "members/LIB.SNMP" }` (W02). Verified: `cargo test -p apkaudio-trendnet` 41 + 2 + 11 pass in the workspace and in a standalone clean copy that fetched the tag from GitHub.
- **Vendor binaries out of git (#2, owner decision 2026-10-31)** — the datasheet, both user's guides, the quick install guide, five firmware zips and the Management Utility (6.2 MB) are `git rm --cached` and moved to `Documentation/archive/` (gitignored, kept on disk); `Documentation/archive/README.md` lists each with size, SHA-256 and the commit to restore it from (`git show 28c3c1e:"Vendor Files/<path>"`, checked), plus the vendor's pages (TRENDnet's TEG-240WS page answers "currently unavailable" — discontinued; no per-file URL is guessed). The MIB zip stayed tracked at that time. It was untracked later (commit 88b6764) and is now git-ignored.
- **SDK pins at `sdk-v0.7`** — runner, contracts and `plugin-ci.yml` (the peer session's re-pin, carried in this commit). Verified 2026-10-31: `git archive HEAD` alone, `cargo test --all-targets` against GitHub — 41 + 2 + 11 pass (lib, bins, loopback); plugin-ci's compose step reproduced (`plugin-base.yml` + `plugin-volumes.yml` from `sdk-v0.7`, `docker compose config -q`) passes. On GitHub the CI is red on GitHub until the repository secret `APK_DEPS_TOKEN` is set (the crate links the private LIB.SNMP (`snmp-v0.2.0`); the 2026-10-31 run fails `cargo test` at `could not read Username`) — needs owner.
- **SDK `sdk-v0.9`** (PLAN-3432.01) — `SRC/apkaudio-trendnet/Cargo.toml` takes the SDK at `tag = "sdk-v0.9"`; `.github/workflows/ci.yml` calls `plugin-ci.yml@sdk-v0.9`; LIB.SNMP at `snmp-v0.3.0` (each released on `sdk-v0.9`). Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch) against GitHub, `cargo test --workspace --locked` in `SRC/apkaudio-trendnet` — 54 pass; one `apkaudio-contracts` in the lock.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 and the providers re-released on it (ROAD-3731: contracts 2.4.0 published) (`de25ce6`)
- ROAD-3731: error/warn prints go through apk_plugin_runner::elog! (7 lines) so they reach System/Log/<token>/<level> (`2be45ac`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.
