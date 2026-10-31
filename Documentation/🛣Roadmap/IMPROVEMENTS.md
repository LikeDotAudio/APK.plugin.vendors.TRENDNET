# 🛣 Improvements — PLUGIN.TRENDNET (from the 2026-10-30 architecture audit)

What this repo should change to meet the standard, most valuable first. Source: [🔍Audits/ARCHITECTURE-AUDIT.md](../%F0%9F%94%8DAudits/ARCHITECTURE-AUDIT.md).
← [Roadmap](INDEX.md)

| # | Improvement | Category | Effort (S/M/L) | Evidence |
|---|---|---|---|---|
| 1 | Replace `snmp.rs`'s OID codec with `apkaudio_snmp::Oid` (git dependency + engine `[patch]`) — **Waiting on foundation W03 LIB.SNMP push** (vectors already pinned by `oids_decode_as_lib_snmp_does`). | Duplication | S | `src/snmp.rs` `encode_oid`/`read_oid`/`oid_to_dotted`/`oid_from_dotted` |
| 2 | Move `Vendor Files/firmware`, `utility` and the PDFs out of git, keep only the MIB — **Needs owner** (where they live: NAS or release asset). | Coupling | S | `Vendor Files/` (6.4 MB) |

Everything else from the audit is delivered — see [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).
