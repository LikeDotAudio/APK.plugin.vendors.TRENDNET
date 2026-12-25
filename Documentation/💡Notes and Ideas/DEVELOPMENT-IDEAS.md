# Development ideas in PLUGIN.TRENDNET

← [Notes and Ideas](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

These are directions that the code and its history show. This page holds no to-do list. Roadmap items live only in the monorepo `roadmap.htm`.

## Read here, write elsewhere

This reader never writes. PLUGIN.SNMP is the MIB-driven read and write engine. Both use one OID grammar from LIB.SNMP.

## Named for a switch, not limited to it

The code asks standard objects only, so another switch with an SNMP agent can answer.

## One switch, one process

A dead switch cannot stall another switch, and a supervisor restarts only the failed one.

*Part of APK.audio. MIT Licence.*
