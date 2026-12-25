# Vendor archive — TRENDnet TEG-240WS (not in git)

The files below are TRENDnet's own downloads for the TEG-240WS (hardware C1.0R / C2.x):
datasheet, quick installation guide, user's guides, five firmware images and the Windows
Management Utility. No code in this repository reads any of them. They added 6.4 MB to every
clone, so on 2026-10-31 (owner decision) they were taken out of git with `git rm --cached` and
moved here; this folder is gitignored except for this README. History is not rewritten:
every file is still in this repository's history at the commit named in the last column.

The MIB (`Vendor Files/MIB/MIB_TEG-240WS_C2.zip`) stayed in git until commit 88b6764 (it is now on disk only, git-ignored) — it is the one vendor file the
code relates to (`SRC/apkaudio-trendnet/src/mib.rs`, PLUGIN.SNMP's fixture).

## Getting them back

1. **From this repository's history** (always works):
   `git show <commit>:"Vendor Files/<path>" > "Documentation/archive/<path>"`
   with the commit from the table, then check the SHA-256.
2. **From TRENDnet.** The vendor source is the TEG-240WS support/downloads page; the model is
   discontinued and, checked 2026-10-31, `https://www.trendnet.com/support/support-detail.asp?prod=100_TEG-240WS`
   answers "Sorry, this product is currently unavailable". TRENDnet lists retired models at
   `https://www.trendnet.com/support/discontinued-products.asp` (not verified to still carry these
   files). No per-file vendor URL is recorded anywhere in this repository, so none is guessed here.

## Files

| Path (under `Documentation/archive/`, was `Vendor Files/`) | Bytes | SHA-256 | Last commit in git |
|---|---|---|---|
| `datasheets/EN_Spec_TEG-240WS(C1.0R).pdf` | 392610 | `f645ad8d8f4d3feea477056731a7ebb7a7b0a4db00c23133c2ead28ee941c4b1` | 28c3c1e |
| `firmware/FW_TEG-240WS-C1(3.00.12).zip` | 367199 | `81ceaa3b1d8857034bb94cc69688de4619db41ebeb087c27a8b37dd17724f93d` | 28c3c1e |
| `firmware/FW_TEG-240WS-C1-V3.00.06.zip` | 357541 | `6cf6c63d028150c96ec51c89fbcb4976e82cd85abc20a4ac610422f843e21433` | 28c3c1e |
| `firmware/FW_TEG-240WS_C1.0R_C2.0R(3.02.03).zip` | 470854 | `4ad826ea1ef869b5ea35d429ce9a7e8ddcf94a9e9c3c200826553ba8bf324f2d` | 28c3c1e |
| `firmware/TEG-240WS_30200.zip` | 480995 | `f799ee1a9d9e5d74d5b6669c9a1ab6d8aedfd517a72f9dcf5772418cdaa92818` | 28c3c1e |
| `firmware/TEG-240WS_FW030104.zip` | 479479 | `ac208252611766a7b024f04c26b6c097efdf6122f74c9ad55622390c68358649` | 28c3c1e |
| `manuals/EN_QIG_TEG-160WS_240WS(C1.0R).pdf` | 921020 | `f5286a422f9c358118f1734e45e1d98f77a83e3f56243d5a62db39814d3af682` | 28c3c1e |
| `manuals/UG_TEG-240WS(C1.0R).pdf` | 1152724 | `c65b4a3255c1f933d16d0c6c3d2f1eb4d27b20872d27bdb49f347c5a11eb82d6` | 28c3c1e |
| `manuals/UG_TEG-240WS(C2.01).pdf` | 1403943 | `b62efcd74cc7b5ed707bbb50ab7e7b478dc1f093136daac3ad35f02d4dcfeb41` | 28c3c1e |
| `utility/Management_Utility.zip` | 542698 | `13c98c4ccf273659c2f9eae50e6bde4bdbcdb25d5e8c5dfd356a83cd3122ca0e` | 28c3c1e |
