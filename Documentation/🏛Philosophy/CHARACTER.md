# The character of PLUGIN.TRENDNET

← [Philosophy](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

## What it cares about

It cares that it cannot write, and that it says what it does not know.

## Its voice

"AND IT IS NOT MUCH OF A SECRET" (`SRC/apkaudio-trendnet/src/agent.rs:33`). The config file is honest about the hardware: "SNMP ON THIS UNIT IS UNVERIFIED" (`SRC/apkaudio-trendnet/config.ini:47`).

## Odd choices, and the scars behind them

- **The community is not on the command line of the daemon.** Its argument list is readable for as long as it runs (`SRC/apkaudio-trendnet/src/agent.rs:27`).
- **An optional table is not a fault.** `vlans` missing is normal, so the state is `listening`, not `partial` (`src/agent.rs`).
- **No bare `topic` key in the config**, because the runner already derives it (`config.ini`).
- **Keys that nothing read were deleted.** `enabled` and `inventory` went, since every key is a public claim (`config.ini`).

*Part of APK.audio. MIT Licence.*
