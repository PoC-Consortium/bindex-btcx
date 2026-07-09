# bindex-btcx — BTCX fork of bindex

Fork of [romanz/bindex-rs](https://github.com/romanz/bindex-rs) (branch `btcx`, pinned to v0.1.1)
that indexes the **BTCX** (Bitcoin-PoCX) chain: 286-byte Bitcoin PoCX block headers, block hash computed
with the 65-byte signature zeroed. See [PORT-PLAN.md](PORT-PLAN.md) for the change list. Used by
[PoC-Consortium/electrs-btcx](https://github.com/PoC-Consortium/electrs-btcx).
Requires Bitcoin-PoCX Core **v31+** with `-rest` enabled.

Upstream README below.

---

# Bitcoin indexing library in Rust

[![CI](https://github.com/romanz/bindex-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/romanz/bindex-rs/actions)
[![crates.io](https://img.shields.io/crates/v/bindex.svg)](https://crates.io/crates/bindex)

See [slides](https://docs.google.com/presentation/d/1Zez-6DApKRu59kke4i_g9jwxQlaFKKRpOPdYFYsFXfA/) for more details.

Bitcoin Core 31 is required for efficient indexing and querying.

## Usage

[![asciicast](https://asciinema.org/a/yFjcbagORZNMtoOPikw0kUlC9.svg)](https://asciinema.org/a/yFjcbagORZNMtoOPikw0kUlC9)
