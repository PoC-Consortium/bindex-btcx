# bindex-btcx — Bitcoin PoCX port plan (repo formerly bindex-pocx)

## Status (Phase 1 code: COMPLETE — pending live validation)
- [x] `pocx` module (`bindex-lib/src/pocx.rs`): `PoCXBlockHeader` + `PoCXProof`, consensus
      encode/decode, signature-zeroed `block_hash()`, `SIZE = 286`. Unit-tested (3 tests pass).
- [x] Header size 80→286 and type swap across `index/mod.rs`, `index/header.rs`, `client.rs`,
      `chain.rs`, `index/txpos.rs`.
- [x] `visit_pocx_block()` helper replacing all 3 `bsl::Block::visit` sites.
- [x] Upstream tests (need standard bitcoind) gated behind `upstream_tests` feature.
- [x] `bindex-cli` sqlite fixed via rusqlite `bundled` (whole workspace builds on Windows).
- [x] `electrs` builds against the fork with **zero header/genesis changes** (only the dep repoint).
- [ ] **Live validation** against Bitcoin PoCX bitcoind on :8332 (node was not running during the port).
      Verify: sync, `header.block_hash()` matches bitcoind, scripthash history/balance.

Toolchain: Windows works — LLVM 22.1.8 (libclang) installed + on PATH, RocksDB compiles under MSVC.
Build env vars: `LIBCLANG_PATH=C:/Program Files/LLVM/bin` and that dir on `PATH`.

---


Fork of [romanz/bindex-rs](https://github.com/romanz/bindex-rs) pinned to **v0.1.1** (branch `btcx`).
This crate (`bindex-lib`, published as `bindex`) is where latest `romanz/electrs` delegates all chain
indexing. bindex talks to bitcoind **over the REST interface only** (`/rest/headers`, `/rest/block`,
`/rest/spenttxouts`, `/rest/blockpart`) — no `blk*.dat`, no P2P. Bitcoin PoCX fork = Core **v30/v31**,
both required REST endpoints present.

## Why a fork is needed
bindex hardcodes the standard **80-byte** Bitcoin header (`bitcoin::block::Header::SIZE`) and recomputes
block hashes the standard way. The Bitcoin PoCX header is **286 bytes** and its block hash is the double-SHA256
of the header **with the 65-byte signature zeroed** (see `bindex-lib/src/pocx.rs`, kept byte-compatible
with `../../bitcoin/src/primitives/block.h` under `ENABLE_POCX`).

Bitcoin PoCX header layout (286 bytes), see `bindex-lib/src/pocx.rs`:
`version[4] prev[32] merkle[32] time[4] height[4] gen_sig[32] base_target[8]`
`PoCXProof{ seed[32] account_id[20] compression[4] nonce[8] quality[8] }=72` `pubkey[33] signature[65]`

## Change surface (all in `bindex-lib/src/`)

| # | Change | File(s) | Notes |
|---|--------|---------|-------|
| 1 | Add `pocx` module: `PoCXBlockHeader` + `PoCXProof` (Encodable/Decodable + signature-zeroed `block_hash()`) | `bindex-lib/src/pocx.rs` | done; unit-tested |
| 2 | Header size const `80 → 286` | `index/mod.rs` (`BlockBytes::header`, tx offset), `index/header.rs` (`BLOCK_HEADER_LEN`, `SerializedHeaderRow`), `client.rs` (`get_headers` count math) | mechanical |
| 3 | Header type swap `bitcoin::block::Header` → `PoCXHeader` | `client.rs`, `index/header.rs`, `chain.rs`, `headers.rs` | |
| 4 | Fix block-hash recompute (standard hash is WRONG for BTCX) | `chain.rs` (~L258 `header.block_hash()`, ~L383 best-block) | must use signature-zeroed hash |
| 5 | Replace `bsl::Block::visit(&block.0, v)` — bsl assumes 80-byte header | `index/scripthash.rs:93`, `index/txid.rs:27`, `index/txpos.rs:200` | add `visit_pocx_block()` helper: skip 286 bytes, `bsl::scan_len` txcount, loop `bsl::Transaction` into visitor. Pattern already exists in `scripthash.rs::scan_spent`. **No fork of `bitcoin_slices` needed.** |

## NOT needed (vs the old blockstream `electrs-pocx` fork)
- Network magic bytes — bindex never parses P2P/blk files.
- blk*.dat XOR decryption.
- PoW/difficulty stripping — bindex does zero PoW validation; trusts bitcoind.
- Genesis hash hardcoding — bindex self-discovers genesis via `/rest/blockhashbyheight/0`.

## Transactions are unmodified Bitcoin txs
Only the header differs. Once the header is skipped correctly, all tx-level `bsl` indexing
(scripthash / txid / txpos) works untouched.

## Downstream (out of scope for this crate)
- `electrs` (romanz) side: repoint dep (done), BTCX network/genesis config, verify address handling
  (Electrum is scripthash-based — likely a no-op).
- The nodeless BTCX **wallet** client must itself parse 286-byte headers and skip PoW/SPV checks.
