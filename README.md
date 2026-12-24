# harper-wasi

A tiny WASI wrapper around upstream [Harper](https://github.com/Automattic/harper) (`harper-core`) so the grammar checker can be hosted in-process by smtp4dev using Wasmtime.

This is not a fork of Harper. It depends on upstream `harper-core` at a pinned revision and adds a small `harper-wasi-scan` command that reads plain text from stdin and writes JSON lints to stdout.

## Build

```sh
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
```

Output: `target/wasm32-wasip1/release/harper-wasi-scan.wasm`.

## Usage

```sh
echo "Their going to the store. I could of finished it." | \
  wasmtime run target/wasm32-wasip1/release/harper-wasi-scan.wasm --dialect american
```

Output:

```json
{"lints":[{"message":"Did you mean `they're`?","kind":"Grammar","problem_text":"Their","suggestions":["They're"],"start":0,"end":5}],"count":1}
```

Supported dialects: `american` (default), `british`, `australian`, `canadian`, `indian`.

## Notes

- `vendor/fid-rs` is a patched copy of `fid-rs` 0.2.0 with its default `rayon` feature disabled. Rayon cannot initialise its thread pool on `wasm32-wasip1`, and `fid-rs` is pulled in transitively by `trie-rs` used by `harper-core`.
- The wrapper uses upstream `harper-core` with default features disabled to avoid optional thesaurus/context-ranking dependencies.
- Releases are published as `harper-wasi-runtime.tar.gz` containing `harper-wasi-scan.wasm` and `LICENSE`.
