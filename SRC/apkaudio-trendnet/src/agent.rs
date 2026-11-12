// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! `trendnet-agent` — the half of this crate that talks to the DataBus.
//!
//! WHAT THIS OWNS. One long-lived process for one switch: a broker connection,
//! a poll interval, and the retained topics under
//! `APK.audio/System/Protocols/trendnet/Device/{deviceId}/`, where the id is
//! the contract's, from the switch's own hardware address — never its IP. It is the thing that
//! makes a port going down on the new switch visible to a display that is not
//! standing in front of the front panel counting LEDs.
//!
//! THREE TOPICS OR FOUR, AND BOTH ARE A COMPLETE READ. `state`, `device` and
//! `ports` are MIB-II and a switch answering SNMP at all answers them. `vlans`
//! is Q-BRIDGE-MIB, which is standard but OPTIONAL, so a switch whose agent
//! does not implement it must report `listening` with three topics rather than
//! `partial` forever. That is why the required reads are counted separately
//! from the published ones below: an optional leaf that is legitimately absent
//! is not allowed to put a permanent fault on this agent's own state topic.
//!
//! WHAT IT MUST NOT DO. It must not encode BER itself: every read goes through
//! `snmp::Session`, the same one `trendnet-cli` uses. It must not WRITE to a
//! switch — `snmp.rs` has no SetRequest and this has no path to one; a VLAN, a
//! port description and a mirror session are outward-facing changes to real
//! hardware. And it must not be started by `trendnet-cli` growing a `--daemon`
//! flag: that would be a second program wearing the first one's name.
//!
//! THE COMMUNITY COMES FROM THE ENVIRONMENT, NEVER ARGV, and that is the one
//! place this deliberately disagrees with `trendnet-cli`. The CLI lives for one
//! question; a daemon's argv sits readable in `/proc/<pid>/cmdline` for as long
//! as it runs. `TRENDNET_COMMUNITY` is the spelling, with `SNMP_COMMUNITY` read
//! as the second one for a bench that has already set it.
//!
//! AND IT IS NOT MUCH OF A SECRET. SNMPv2c sends the community in clear text in
//! every datagram, so this hides it from a process listing and from nothing
//! else. It is kept off argv anyway, because the alternative is a habit that
//! costs nothing here and costs everything the next time the credential is a
//! real one. The genuine control is the switch's own SNMP view: give this agent
//! a READ-ONLY community, because a read-only community is the only thing that
//! makes "this crate cannot write" true from the switch's side rather than
//! only from ours.
//!
//! THE EXIT CODE IS ABOUT THE AGENT, NOT THE SWITCH. A switch that does not
//! answer is a fact this process successfully published, so it exits 0 with
//! `reachable: false` on the bus. Only a local failure — a socket that will not
//! open — exits 1, and it does so the way `trendnet-cli` does: `{"error": "…"}`
//! on stderr.
//!
//! ONE PROCESS, ONE SWITCH — compose runs one container per switch
//! (`Docker/docker-compose.yml`, `--host ${APK_TRENDNET_HOST}`), so two of
//! these run side by side the day a second switch is racked. The inventory is not read here: two switches are
//! two processes with two `--host` arguments, so an unreachable one cannot
//! stall the other inside a shared loop and a supervisor can restart exactly
//! the one that died. Everything this process says therefore has to carry the
//! switch it is about — see the will below, and PLAN-959.02.

use apkaudio_contracts::topics::MQTT_DEFAULT_PORT;
use apkaudio_trendnet::{mib, publish, snmp};
use clap::Parser;
use apk_plugin_runner::session::Session;
use rumqttc::{Client, QoS};
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Parser)]
#[command(name = "trendnet-agent")]
#[command(about = "Publish one TRENDnet web-smart switch's system and port tables to the DataBus")]
struct Cli {
    /// The switch. An address, optionally `host:port`.
    #[arg(short = 'H', long)]
    host: String,

    /// Broker host. Loopback, because that is where the bench's broker is.
    #[arg(long, default_value = "127.0.0.1")]
    broker: String,

    #[arg(long, default_value_t = MQTT_DEFAULT_PORT)]
    broker_port: u16,

    /// Seconds between polls. Thirty rather than a display's five: this is a
    /// retained conclusion every subscriber shares, and one poll is a few
    /// hundred UDP round trips at a switch's management CPU — which is the
    /// slowest processor in the rack and the one that also serves the web UI.
    #[arg(long, default_value_t = 30)]
    interval: u64,

    /// Seconds to wait for one datagram.
    #[arg(long, default_value_t = 3)]
    timeout: u64,

    /// Poll once and exit. What a smoke test and a measurement harness want;
    /// the loop is what a bench wants.
    #[arg(long)]
    once: bool,
}

/// The read community, from the environment only. See the header.
///
/// DEFAULTED RATHER THAN REQUIRED, and this is the opposite of what
/// `netgear-agent` does with its password — deliberately. A missing password
/// there means every login fails and the agent blames the switch, so it must
/// stop. `public` here is not a guess at a secret: it is the factory setting on
/// this range, it is what a switch that has never been touched answers to, and
/// an agent that refused to start without it would refuse on the one switch it
/// would certainly have worked against.
fn community() -> String {
    std::env::var("TRENDNET_COMMUNITY")
        .or_else(|_| std::env::var("SNMP_COMMUNITY"))
        .unwrap_or_else(|_| "public".to_string())
}

/// Nothing to poll under the runner: say why on `incoming/detail`, retained,
/// and wait — never return, so the runner does not read a finished agent as a
/// death.
///
/// DETAIL ONLY. `incoming/state` and its last will belong to the runner's own
/// session (RP-01): a second will here would put a second owner on the
/// module's liveness. This session sets no will and is the runner's
/// `Session`, drained on the house broker backoff (RP-08).
fn say_unavailable(broker: &str, broker_port: u16, why: &str) -> ! {
    if let Ok((detail, retain)) = apkaudio_contracts::baremetal_io::module_incoming(publish::PROTO, "detail") {
        // The runner's one constructor: credentials, a client id unique per
        // node and process, and a drain thread on the house backoff.
        let client = Session::new(publish::PROTO, "unavailable").to(broker, broker_port).capacity(8).spawn_drained();
        let text = format!("{why} — set it in the environment the stack is brought up from, then up-stack this plugin");
        apk_plugin_runner::loopback::published(client.publish(&detail, QoS::AtLeastOnce, retain, text).is_ok());
    }
    // It waits rather than exits (no restart loop), but it will never poll:
    // the loopback telemetry reads `failed`, with the reason (ROAD-3478).
    apk_plugin_runner::loopback::fatal(why.to_string());
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}

/// How often the sleep between polls tells the runner it is still alive —
/// well inside the runner's default 120 s stall window.
const TICK_WHILE_IDLE: Duration = Duration::from_secs(15);

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// ON THE PLUGIN RUNNER since PLAN-3316.01 step 7: the runner owns the
/// module-level parts every plugin has — the retained `config`, the
/// `incoming/state` will, the `incoming/api` self-description and the self test
/// (`apkaudio_trendnet::self_test`), which is what let the orchestrator's `REGISTRY` drop
/// `trendnet`. The broker is then the runner's (`MQTT_HOST`/`MQTT_PORT`, as for
/// every plugin); `--broker`/`--broker-port` are read only by `--once`, which
/// stays a plain one-shot for cron lines and measurement and never starts the
/// runner. The per-switch will on `Device/{deviceId}/state` is set in `watch`.
fn main() {
    // This crate's own name and version into `incoming/api` (PLAN-3407.01).
    apk_plugin_runner::stamp!();
    let cli = Cli::parse();
    if cli.once {
        let (broker, port) = (cli.broker.clone(), cli.broker_port);
        run(cli, &broker, port);
        return;
    }
    // The compiled-in agent.toml (ROAD-3478): loopback telemetry on
    // 127.0.0.1:8219 — `running` until the switch answers SNMP, `serving` after.
    apk_plugin_runner::__declare_manifest!("agent.toml");
    apk_plugin_runner::serve(
        apk_plugin_runner::Plugin {
            token: "trendnet",
            config_ini: include_str!("../config.ini"),
            self_test: apkaudio_trendnet::self_test::self_test_json,
        },
        vec![("trendnet-agent", Box::new(move |host: String, port: u16| run(cli, &host, port)))],
    )
}

fn run(cli: Cli, broker: &str, broker_port: u16) {
    // NO SWITCH, NO POLL. Compose passes `--host "${APK_TRENDNET_HOST:-}"`, so a
    // node that took the `switches` role without naming a switch hands us an
    // empty host -- and polling "" published `Device/_/state reachable:false`
    // every 30 s, a switch that does not exist reported as down. Refused the
    // way `netgear-agent` refuses a missing password: said on the module's own
    // detail, retained, and the process waits rather than returning into a
    // restart loop.
    if cli.host.trim().is_empty() {
        let why = "no switch to watch: --host is empty (set APK_TRENDNET_HOST)".to_string();
        apk_plugin_runner::elog!(error, "{}", serde_json::json!({ "error": why }));
        if cli.once {
            std::process::exit(1);
        }
        say_unavailable(broker, broker_port, &why);
    }
    let community = community();
    let timeout = Duration::from_secs(cli.timeout.max(1));

    // WHO IS AT THIS ADDRESS, THEN WATCH IT. The branch on the bus is the
    // switch's hardware address (RP-12), so it has to be read before anything
    // is published — and read again on every poll, because a DHCP lease can
    // hand this address to a different box. A different box is a different
    // branch: the old one is told it is no longer at this address and the
    // watch starts over under the new identity.
    loop {
        let Some(device_id) = learn_identity(&cli, &community, timeout) else {
            return;
        };
        match watch(&cli, &community, timeout, &device_id, broker, broker_port) {
            Watched::Finished => return,
            Watched::Replaced => continue,
        }
    }
}

/// Sleep `--interval`, ticking every [`TICK_WHILE_IDLE`] so a long interval is
/// a slow poll, never a stall.
fn nap(cli: &Cli) {
    let mut left = Duration::from_secs(cli.interval.max(1));
    while !left.is_zero() {
        let step = left.min(TICK_WHILE_IDLE);
        std::thread::sleep(step);
        left -= step;
        apk_plugin_runner::tick();
    }
}

/// Ask the switch for its hardware address until it answers. `None` only under
/// `--once`, where one unanswered question is the whole run.
///
/// A SWITCH THAT HAS NEVER ANSWERED HAS NO BRANCH. Nothing is published for it:
/// the only key it could have is the address it was asked at, and an address is
/// not an identity. What it said goes to stderr, every interval.
fn learn_identity(cli: &Cli, community: &str, timeout: Duration) -> Option<String> {
    loop {
        apk_plugin_runner::tick();
        let why = match snmp::Session::open(&cli.host, community, timeout)
            .and_then(|session| mib::hardware_address(&session))
        {
            Ok(Some(mac)) => {
                let id = publish::device_id(&mac);
                eprintln!("🪪 [TRENDNET] {} is {id}", cli.host);
                return Some(id);
            }
            Ok(None) => "answered SNMP but offered no hardware address (BRIDGE-MIB or ifPhysAddress)".to_string(),
            Err(why) => why,
        };
        apk_plugin_runner::elog!(error, "{}", serde_json::json!({ "host": cli.host, "error": format!("identity unknown: {why}") }));
        if cli.once {
            return None;
        }
        nap(cli);
    }
}

enum Watched {
    /// `--once` ran its poll.
    Finished,
    /// A different switch answers at this address now.
    Replaced,
}

/// One broker session for one identified switch, polled until the run ends or
/// another switch takes its address.
fn watch(cli: &Cli, community: &str, timeout: Duration, device_id: &str, broker: &str, broker_port: u16) -> Watched {
    // The runner's one session constructor. Several of these run side by side
    // (one per switch), and a shared client id makes the broker disconnect all
    // but one in a loop: `Session`'s id is unique per node AND process, so
    // no address or switch name has to be folded into it.
    let mut session = Session::new(publish::PROTO, "agent").to(broker, broker_port).capacity(32);
    // THE WILL NAMES THIS SWITCH. It used to fire on
    // `Protocols/trendnet/Agent/state`, which `agent_topic` builds with no host
    // segment in it — so with two of these running, the first one to die
    // announced the whole TRENDnet fleet `unavailable` while the others kept
    // polling, and each tick's `detail` described whichever switch answered
    // last. PLAN-959.01 measured exactly that race on three `netgear-agent`
    // processes; this is the same move, before it can fire here.
    //
    // `Device/{deviceId}/state` is where a switch that cannot be read already
    // publishes `reachable: false`, so a will there says the same thing in the
    // same shape, on a topic no sibling agent ever writes. The switch's other
    // leaves stay retained: what stopped being true is that anybody is asking,
    // not what the port table last said. The module's own `incoming/state`
    // will is the runner's, not this one.
    if let Ok(topic) = publish::device_topic(device_id, "state") {
        let payload = publish::unreachable(device_id, &cli.host, now_ms(), "last will: agent process exited")
            .to_string();
        // QoS 1, RETAINED — the shape the old hand-set will had.
        session = session.last_will(topic, payload);
    }
    let client = session.spawn_drained();

    eprintln!(
        "🔀 [TRENDNET] {} ({device_id}) -> {}:{} {}",
        cli.host,
        broker,
        broker_port,
        apkaudio_contracts::broker_auth::describe()
    );

    // THE LOOP TICKS THE RUNNER (`apk_plugin_runner::tick`): before and inside
    // every poll, and every TICK_WHILE_IDLE of the sleep between polls. That
    // arms the runner's stall exit (`APK_PLUGIN_STALL_SECS`, 120 s), so a poll
    // wedged on a switch is a restart rather than a process reading "alive"
    // that polls nothing; a long `--interval` is a slow poll, not a stall.
    // Under `--once` there is no runner and a tick is an unread store.
    let outcome = loop {
        apk_plugin_runner::tick();
        let seen = poll_once(&client, device_id, &cli.host, community, timeout);
        apk_plugin_runner::tick();
        if let Some(other) = seen.filter(|other| other != device_id) {
            let why = format!("{} now answers as {other}; this switch is no longer at that address", cli.host);
            apk_plugin_runner::elog!(warn, "🔁 [TRENDNET] {why}");
            send(&client, device_id, "state", publish::unreachable(device_id, &cli.host, now_ms(), &why));
            break Watched::Replaced;
        }
        if cli.once {
            break Watched::Finished;
        }
        nap(cli);
    };

    // A clean disconnect, so the will does not fire: what was true is on the
    // switch's `state` already. After `--once` that is the last poll's answer —
    // nobody is asking this switch anything any more, and the leaves stay
    // retained underneath; after a replacement it is the line just above.
    let _ = client.disconnect();
    std::thread::sleep(Duration::from_millis(500));
    outcome
}

/// One socket, two required reads plus one optional, and three or four retained
/// publishes.
///
/// A READ THAT FAILS DOES NOT ABORT THE TICK. A switch that answers the system
/// group and refuses the interface table is a switch with a restricted SNMP
/// view, not a dead one, and dropping the good leaf because of the other is how
/// a display goes blank for a reason nobody can see. The failures land in
/// `state`.
///
/// Returns the identity the switch at `host` answered with on this poll, so the
/// caller can tell when a different box has taken the address; `None` when that
/// one question went unanswered.
fn poll_once(client: &Client, device_id: &str, host: &str, community: &str, timeout: Duration) -> Option<String> {
    let at = now_ms();

    // Opened per tick rather than held: a `connect`ed UDP socket caches a route
    // and an ARP entry, and a switch that moves ports — which is the whole
    // subject of this agent — is a switch whose neighbour entry goes stale. One
    // socket per thirty seconds costs nothing and cannot go quietly deaf.
    let session = match snmp::Session::open(host, community, timeout) {
        Ok(session) => session,
        Err(why) => {
            apk_plugin_runner::elog!(error, "❌ [TRENDNET] {host}: {why}");
            send(client, device_id, "state", publish::unreachable(device_id, host, at, &why));
            return None;
        }
    };

    // Still the same switch? Asked first, so a box that took the address is
    // never published under the identity of the one that left.
    apk_plugin_runner::tick();
    let seen = mib::hardware_address(&session).ok().flatten().map(|mac| publish::device_id(&mac));
    if seen.as_deref().is_some_and(|other| other != device_id) {
        return seen;
    }

    let required: [(&str, fn(&snmp::Session) -> Result<Value, String>); 2] =
        [("device", mib::device), ("ports", mib::ports)];

    let mut published: Vec<&str> = Vec::new();
    let mut first_failure: Option<String> = None;
    for (leaf, read) in required {
        // Per leaf: the stall window is held against one table walk, not the poll.
        apk_plugin_runner::tick();
        match read(&session) {
            Ok(body) => {
                send(client, device_id, leaf, publish::envelope(device_id, host, leaf, at, body));
                published.push(leaf);
            }
            Err(why) => {
                apk_plugin_runner::elog!(warn, "⚠️  [TRENDNET] {host} {leaf}: {why}");
                first_failure.get_or_insert(format!("{leaf}: {why}"));
            }
        }
    }

    // The optional leaf, and its absence is SILENT ON PURPOSE. `Ok(None)` is a
    // switch whose agent has no Q-BRIDGE-MIB -- a fact about the firmware, not
    // a fault -- so nothing is published and nothing is logged, because a
    // warning every thirty seconds about a table that will never appear is a
    // log nobody reads. Only a read that FAILED is worth a line.
    apk_plugin_runner::tick();
    match mib::vlans(&session) {
        Ok(Some(body)) => {
            send(client, device_id, "vlans", publish::envelope(device_id, host, "vlans", at, body));
            published.push("vlans");
        }
        Ok(None) => {}
        Err(why) => {
            apk_plugin_runner::elog!(warn, "⚠️  [TRENDNET] {host} vlans: {why}");
            first_failure.get_or_insert(format!("vlans: {why}"));
        }
    }

    // A switch that answered NOTHING is not a partial read, it is a switch that
    // is not there — a wrong community, a firewalled 161, or a box that is off.
    // Saying `reachable: true` with an empty `published` list would put the
    // fault on the display rather than on the switch.
    if published.is_empty() {
        let why = first_failure.unwrap_or_else(|| "no leaf could be read".to_string());
        send(client, device_id, "state", publish::unreachable(device_id, host, at, &why));
    } else {
        send(client, device_id, "state", publish::reachable(device_id, host, at, &published));
    }

    // NO `agent_state::AgentReport` HERE, and that is the same ruling as the
    // will above (PLAN-959.02, following PLAN-959.01 on netgear). That shape is
    // for ONE process reporting on its own host; these processes are one per
    // remote switch and every one of them built the same hostless
    // `Protocols/trendnet/Agent/*` topics, so their reports overwrote each
    // other and `detail` described whichever switch polled last. `state` above
    // already is this agent's liveness, host-scoped, for exactly this switch —
    // and it distinguishes the three cases the report did: every required leaf
    // read, some of them, or none.
    //
    // The count that fed that report is gone with it rather than left behind
    // unread: `published` is what `state` carries and it names every leaf by
    // name, so a reader can see which of the two required MIB-II reads answered
    // without a tally beside it. The distinction the tally protected — a switch
    // with no Q-BRIDGE-MIB is fully read, not partly read — survives because
    // `vlans` is simply absent from that list rather than counted against it.

    seen
}

/// Retained, always — see `publish.rs`'s header for why. A topic that cannot be
/// built is a programming error rather than a switch problem, so it is said out
/// loud instead of dropped.
fn send(client: &Client, device_id: &str, leaf: &str, payload: Value) {
    match publish::device_topic(device_id, leaf) {
        Ok(topic) => {
            // Counted (ROAD-3478): a refusal is a publish_failure, not silence.
            apk_plugin_runner::loopback::published(
                client.publish(topic, QoS::AtLeastOnce, true, payload.to_string()).is_ok(),
            );
        }
        Err(e) => apk_plugin_runner::elog!(error, "❌ [TRENDNET] cannot address {device_id}/{leaf}: {e}"),
    }
}

/// THE ONE THING THIS BINARY CAN BE ASKED WITHOUT A BROKER.
///
/// Everything above runs inside `main` against a live `Client`, so what a test
/// can reach is the SOURCE — which is the honest instrument for this particular
/// question anyway, because the defect was never a value, it was which function
/// the will and the tick called. The lane that used to assert this shape
/// (`check_trendnet_bus.py`) was deleted with `.apk.scripts/` on 2026-09-10 and
/// nothing replaced it, so the assertion lives beside the code it holds.
/// PLAN-959.02.
#[cfg(test)]
mod tests {
    const AGENT_RS: &str = include_str!("agent.rs");

    /// The manifest the binary compiles in parses, declares the loopback port
    /// and lists what this process reads of config.ini's [trendnet]
    /// (ROAD-3478). `topic_publish` is listed: the shell reads it.
    #[test]
    fn the_compiled_in_manifest_parses_and_reads_every_config_key() {
        let manifest = apkaudio_contracts::embedded_manifest!().expect("agent.toml parses");
        assert_eq!(manifest.name, "trendnet");
        assert_eq!(manifest.telemetry_port, 8219);
        let config = apk_plugin_runner::ini_to_json(include_str!("../config.ini"));
        let keys: Vec<&str> = config["trendnet"].as_object().unwrap().keys().map(String::as_str).collect();
        // topic_publish: read by the shell (DataBus/ledger/bus-ledger.js), listed as read.
        assert_eq!(manifest.unread_config_keys(keys), Some(0), "every [trendnet] key is read — `enabled` by the runner (module_enabled)");
    }

    /// Every topic this process publishes carries the host it is about.
    ///
    /// `agent_state::agent_topic` builds `Protocols/trendnet/Agent/{leaf}`, with
    /// no host segment anywhere in it. One process per switch, all building that
    /// same string, is three processes overwriting one another's liveness — and
    /// the first to die announcing the fleet `unavailable` while the rest keep
    /// polling. PLAN-959.01 measured it on netgear; this keeps it from coming
    /// back here.
    #[test]
    fn the_agent_says_nothing_on_a_topic_that_does_not_name_its_switch() {
        // Comments stripped first: this file EXPLAINS the shape it removed, and
        // a grep over the raw text would find the defect in the sentence saying
        // it is gone.
        // And the test module is cut off first, for the same reason: the three
        // names it forbids are spelled in the array below, in this very file.
        let (code, _mine) = AGENT_RS
            .split_once("#[cfg(test)]")
            .expect("this file carries exactly one test module");
        let code: String = code
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");

        for hostless in ["agent_topic", "AgentReport", "AGENT_LEAF_STATE"] {
            assert!(
                !code.contains(hostless),
                "{hostless} builds a topic with no host in it — see this test's header",
            );
        }
        assert!(
            code.contains("publish::device_topic(device_id, \"state\")"),
            "the last will must fire on this switch's own state topic",
        );
    }

    /// The module's `incoming/state` and its will are the runner's (RP-01):
    /// the extra session that says why there is nothing to poll publishes
    /// `detail` only, sets no will, and reconnects on the house backoff (RP-08).
    #[test]
    fn the_unavailable_session_owns_no_state_and_backs_off() {
        let (code, _) = AGENT_RS.split_once("#[cfg(test)]").expect("one test module");
        let body = code
            .split_once("fn say_unavailable")
            .and_then(|(_, rest)| rest.split_once("\nfn "))
            .map(|(body, _)| body)
            .expect("say_unavailable is here");
        let body: String = body.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        assert!(!body.contains("set_last_will"), "a second will on the module's state");
        assert!(!body.contains("\"state\""), "the module's state is the runner's to say");
        assert!(body.contains("Session::new"), "a session that is not the runner's (no backoff, no unique id)");
    }
}
