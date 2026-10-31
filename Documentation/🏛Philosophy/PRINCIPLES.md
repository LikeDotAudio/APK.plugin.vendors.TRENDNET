# Principles — PLUGIN.TRENDNET

What the TRENDnet SNMP reader keeps, each with the code that keeps it. Ecosystem rules live in the root
([Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Doctrine.md), [A frame may not write to hardware](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.A%20frame%20may%20not%20write%20to%20hardware.md));
cited here, not copied. Paths are under `SRC/apkaudio-trendnet/`.

| Principle | Kept by |
|---|---|
| **Read, never write.** No SetRequest exists; neither binary has a write path. | `src/snmp.rs` — only `PDU_GET`/`PDU_GET_NEXT` (`:64-65`), `Session::get`/`get_next`/`walk` (`:232-250`) |
| **Standard MIBs only.** MIB-II, IF-MIB, EtherLike duplex, Q-BRIDGE VLANs; nothing vendor-private, no guessing from a datasheet. | `src/mib.rs` `SCALARS` (`:137`), `COLUMNS` (`:192`), VLAN OIDs (`:111-129`) |
| **Absent is not empty.** A switch without Q-BRIDGE-MIB gets no `vlans` leaf, not an empty one. | `mib::vlans` returns `Ok(None)` (`src/mib.rs:443`); test `a_switch_without_q_bridge_publishes_three_and_says_so` (`src/publish.rs:191`) |
| **Unreachable is a published fact.** `state` carries `reachable: false` and why; one failed read does not abort the tick. | `poll_once` (`src/agent.rs`), `publish::unreachable` (`src/publish.rs`) |
| **One process, one switch; every topic names it — by its MAC, never its IP.** | `Device/{deviceId}/…` from `publish::device_topic` + `publish::device_id` (`identity::device_id_for`, `src/publish.rs`); `mib::hardware_address`; per-switch Will in `watch` (`src/agent.rs`); tests `the_agent_says_nothing_on_a_topic_that_does_not_name_its_switch`, `the_branch_is_the_hardware_address_not_the_ip` |
| **No third-party SNMP crate; one house OID rule.** BER over `std::net::UdpSocket`, because the workspace builds offline from a committed lock. The OID codec answers LIB.SNMP's vectors and moves onto `apkaudio_snmp::Oid` when LIB.SNMP is published standalone — read-only publisher here, MIB-driven read+write engine in PLUGIN.SNMP (see ARCHITECTURE, "One SNMP stack"). | `Cargo.toml` dependency note; `src/snmp.rs`; test `oids_decode_as_lib_snmp_does` |
| **No socket held between ticks.** A fresh socket per `Session::open`, so a moved neighbour entry cannot leave it deaf. | `Session::open` (`src/snmp.rs:194-213`) |
| **Secrets off argv.** The community comes from `TRENDNET_COMMUNITY`, else `SNMP_COMMUNITY`, else `public`. | `community()` (`src/agent.rs`), `src/main.rs:86-92` |
| **A fixture is not evidence about hardware.** Stub and loopback test write their own BER and say so. | `examples/stub_snmp_switch.rs`, `tests/loopback_agent.rs` headers |
| **Nothing to poll is said, not polled.** An empty `--host` puts the reason on the module's `incoming/detail` once, then waits; `incoming/state` and its will are the runner's. | `say_unavailable` (`src/agent.rs`); test `the_unavailable_session_owns_no_state_and_backs_off` |
| **Silence is checked.** The poll loop calls `apk_plugin_runner::tick()` before each poll, per leaf read and every 15 s of the sleep, arming the runner's 120 s stall exit. | `run`, `poll_once` (`src/agent.rs`) |
| **Every document says its shape.** The envelope and both `state` documents carry `schemaVersion` (`publish::SCHEMA_VERSION`). | `src/publish.rs`; test `every_document_carries_the_schema_version` |
| **The broker session is the runner's.** Both MQTT sessions are `apk_plugin_runner::session::Session` (credentials, unique client id per node and process, house backoff). | `watch`, `say_unavailable` (`src/agent.rs`) |
| **One base service, one volume declaration.** The compose `extends:` of `DISCOVERY.Engine/Docker/plugin-base.yml` is deliberate — the house plugin pattern; the shared volumes come from the engine's `plugin-volumes.yml` by `include:`. | `Docker/docker-compose.yml` |
| **Two binaries, one library.** `trendnet-cli` asks once; `trendnet-agent` is a separate program on the same `snmp::Session`. | `Cargo.toml` `[[bin]]`, `src/lib.rs` |

## Where the code breaks a rule

- **The real switch's SNMP is unverified** (`TEG-240WS-facts.md`, "Still open"): every passing test measures
  the agent against fixtures.
