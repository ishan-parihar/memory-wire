# Contributing to memory-wire

memory-wire is a single-binary agent memory service — bank-isolated SQLite +
FTS5, served over HTTP and MCP. The README's [Contributing](README.md#contributing)
section and [`AGENTS.md`](AGENTS.md) are the binding docs; this file is the
short version for GitHub's sake.

## The gates (all four, every change)

```bash
git config core.hooksPath .githooks   # once per clone — the secret gates
cargo build --release --locked
cargo test --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo doc --no-deps --all-features --locked   # 0 warnings
```

On this workstation prefix cargo with `PATH=/usr/bin:$PATH` — `~/.local/bin/ar`
shadows GNU `ar` and breaks the `libsqlite3-sys` build (AGENTS.md §2).

## Rules that will get a PR bounced

- **The default build stays lean.** No new dependency, no material binary
  growth without saying what stdlib/already-present deps cannot do (AGENTS.md
  §5, §8). Verify `ldd` after touching anything that links.
- **The evaluation set is not a training set** (AGENTS.md §6). Never tune a
  weight, threshold or feature against LongMemEval/LoCoMo/BEAM numbers and
  call the result an improvement — fitted values get marked provisional and
  re-validated on independent data.
- **Retrieval reports are the record.** Do not publish a number you cannot
  trace to a committed artifact under `eval/` or `docs/CONSISTENCY.md`.
- **Honest numbers, losing ones included.** If a change regresses a
  benchmark, the record says so — `docs/CONSISTENCY.md` is append-only.
- **No `unwrap()` outside tests**; `expect()` names the invariant. Blocking
  SQLite stays off tokio workers (`spawn_blocking`).
- **Secrets never land** in files, commits, messages, or memory rows — the
  `.githooks` gates enforce this; see `docs/SECRETS.md`.

## Where things live

`src/` (33 modules — the module table in AGENTS.md §3 is checked by
`scripts/module_table_check.sh`), `tests/`, `examples/` (benchmark harnesses),
`eval/` (the committed measurement record), `docs/` (one owner per question —
AGENTS.md §4 is the routing table).

## License

By contributing you agree your contributions are licensed under the project's
dual license: [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
