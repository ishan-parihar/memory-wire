> # ⚠️ TWO RECORDS IN ONE FILE — READ THIS BEFORE QUOTING ANY NUMBER
>
> **§1–§5 are the PRE-CUT `0.1.0`-era sweep. They are kept verbatim as the
> baseline that the final gate was measured against, and they are NOT current
> claims.** Every count, size and version in §1–§5 describes `0.1.0`:
>
> - §1 "Now" column says the CLI has **seven** subcommands. This tree ships
>   **eight** — `sweep` was added at `0.2.0`.
> - §2 records the binary at **8,593,368 B** and idle RSS at **10.3 MB**. Both
>   were superseded; §9 carries the current figures.
> - §2 records 10k storage at **2,375,680 B**. Also superseded — §9.
> - §2's `MW_LOCAL_ASSET` row is a past-tense install record: it really did
>   install `memory-wire 0.1.0`, and it is true of that run.
> - §4's six open items were closed at the cut; §10 says which.
>
> **§6–§10 are the post-cut `0.2.0` state** (final regression gate, 2026-09-27):
> 217 tests, release binary **8,816,120 B**, idle RSS 10,704 KB post-retain,
> 10k store 3,194,880 B settled / 7,442,440 B with the WAL unflushed, and the
> retrieval metrics in `eval/RESULTS.md`. Those are the numbers as they stood at
> the `0.2.0` cut.
>
> **§11–§12 are the current state** (measured 2026-09-27 and 2026-09-28, and
> published in `v0.3.0`). Read those: **237** tests, release binary
> **8,836,032 B**, idle RSS 10,716–11,080 kB post-retain, 10k store 3,022,848 B
> settled / 7,237,496 B with the WAL unflushed, 4-connection WAL read pool, FTS5
> `detail=none`. The earlier "the tree is ahead of the published release" banner
> is retired for the same reason `docs/VERSIONS.md` retired its copy: `v0.3.0`
> is published and `Cargo.toml` says `0.3.0`, so the version string describes the
> tree as well as the release. §12 also carries the honest negatives and the two
> places where an earlier claim in this file or in the README was simply wrong.
>
> **Do not edit a §1–§5 number to make it current.** They are the baseline, and
> §9 is the single place movement is recorded — that is what makes the deltas
> legible. Add a row to §9 instead.
>
> **CI runs no benchmarks and no doc sweeps** (deliberate — Actions quota; see
> `.github/workflows/ci.yml`), so nothing re-verifies any figure here
> automatically. `docs/CONSISTENCY.md` is a record, not a live check.

# Docs consistency audit — 2026-09-27

Phase 4 (H6 + H7) of `.omo/plans/production-readiness.md`. Every command below
was executed against a scratch `serve --db /tmp/canon.db` on this tree, with
`target/release/memory-wire` (`0.1.0`, built after R1–R3 and H4/H5), so the next
release has something to diff against instead of re-deriving it.

**Method.** Start a server on a scratch `--db`, run each documented command
verbatim, and paste what came back into the `Expect:` line. Flags are cross-read
against `src/main.rs:39-110` (the `clap` derive) and the HTTP claims against a
live server; anything that could not be executed on this machine is marked
*out of scope* rather than assumed. Files swept: `README.md`,
`docs/INSTALL_FOR_AGENTS.md`, and `plugin/skills/memory-wire/SKILL.md`.

**Result: 12 wrong claims fixed, 2 doc files left alone, 6 open items.**

## Contents

- [1. Fixed — were wrong, now observed output](#1-fixed--were-wrong-now-observed-output)
- [2. Verified — were right, re-stated from observed output](#2-verified--were-right-re-stated-from-observed-output)
- [3. Added (H7) — not a correction, a new claim](#3-added-h7--not-a-correction-a-new-claim)
- [4. Open — needs a decision this phase is not allowed to make](#4-open--needs-a-decision-this-phase-is-not-allowed-to-make)
- [5. How to re-run this audit](#5-how-to-re-run-this-audit)
- [6. Retrieval did not regress — measured, not assumed](#6-retrieval-did-not-regress--measured-not-assumed)
- [7. Where the code and the brief disagree — kept, deliberately](#7-where-the-code-and-the-brief-disagree--kept-deliberately)
- [8. Removals, and one construction worth keeping](#8-removals-and-one-construction-worth-keeping)
- [9. Footprint, re-measured — including one number that moved the wrong way](#9-footprint-re-measured--including-one-number-that-moved-the-wrong-way)
- [10. Open items from the sweep above, now closed](#10-open-items-from-the-sweep-above-now-closed)
- [11.1 D1 — `PRAGMA synchronous=NORMAL` — the whole win](#111-d1--pragma-synchronousnormal--the-whole-win)
- [11.2 D3 — `prepare_cached` on 6 of 13 sites; 7 left on `prepare`, with reasons](#112-d3--prepare_cached-on-6-of-13-sites-7-left-on-prepare-with-reasons)
- [11.3 D4 — `cache_size` and `mmap_size`: one shipped, one refused](#113-d4--cache_size-and-mmap_size-one-shipped-one-refused)
- [11.4 Gates — verbatim, and one thing the eval run broke](#114-gates--verbatim-and-one-thing-the-eval-run-broke)
- [12.0 What this section is, and the machine it was measured on](#120-what-this-section-is-and-the-machine-it-was-measured-on)
- [12.1 Feature work — the complete list](#121-feature-work--the-complete-list)
- [12.2 The predicted 19.9x that reproduced as 8-10x](#122-the-predicted-199x-that-reproduced-as-8-10x)
- [12.3 The read pool: kept for throughput, paid for in memory](#123-the-read-pool-kept-for-throughput-paid-for-in-memory)
- [12.4 RSS: re-pinned as a range, and the two settings that were refused](#124-rss-re-pinned-as-a-range-and-the-two-settings-that-were-refused)
- [12.5 `detail=none`: a real storage win, and a latency win that cannot exist](#125-detailnone-a-real-storage-win-and-a-latency-win-that-cannot-exist)
- [12.6 Three generators were destroying their own committed output](#126-three-generators-were-destroying-their-own-committed-output)
- [12.7 Two claims that were simply wrong](#127-two-claims-that-were-simply-wrong)
- [12.8 Other stale numbers, and what happened to each](#128-other-stale-numbers-and-what-happened-to-each)
- [12.9 Gates — verbatim, 2026-09-28](#129-gates--verbatim-2026-09-28)
- [§13 — Idle-box re-measurement of the recall curve (2026-09-28)](#13--idle-box-re-measurement-of-the-recall-curve-2026-09-28)
- [§14 — The dev set lands: replication, a null result, and R@1 (2026-09-28)](#14--the-dev-set-lands-replication-a-null-result-and-r1-2026-09-28)
- [15.1 `fastembed` / the `embed` feature — the removal claims are false, and were](#151-fastembed--the-embed-feature--the-removal-claims-are-false-and-were)
- [15.2 The "the tree is ahead of the published release" banner is retired, and it is true again](#152-the-the-tree-is-ahead-of-the-published-release-banner-is-retired-and-it-is-true-again)
- [15.3 The uncommitted wave](#153-the-uncommitted-wave)
- [15.4 `eval/SELECTION.md` is not a regeneration hazard, and `eval/README.md` is wrong about its own list](#154-evalselectionmd-is-not-a-regeneration-hazard-and-evalreadmemd-is-wrong-about-its-own-list)
- [15.5 The consultation count is not recorded anywhere](#155-the-consultation-count-is-not-recorded-anywhere)
- [15.6 The `provisional:` marker — promoted in the docs, still live in a generated artifact](#156-the-provisional-marker--promoted-in-the-docs-still-live-in-a-generated-artifact)
- [15.7 Test counts — a null result, and the reason it is one](#157-test-counts--a-null-result-and-the-reason-it-is-one)
- [15.8 Retracted and load-confounded numbers — nothing re-quotes them](#158-retracted-and-load-confounded-numbers--nothing-re-quotes-them)
- [15.9 Deferred decisions — the register, as of 2026-09-29](#159-deferred-decisions--the-register-as-of-2026-09-29)
- [16.0 The toolchain this was measured on, because two of the findings are toolchain-specific](#160-the-toolchain-this-was-measured-on-because-two-of-the-findings-are-toolchain-specific)
- [16.1 The regression, reproduced before anything was changed](#161-the-regression-reproduced-before-anything-was-changed)
- [16.2 Two options that do not work, kept here so they are not re-proposed](#162-two-options-that-do-not-work-kept-here-so-they-are-not-re-proposed)
- [16.3 What actually works: a static `libstdc++.a`, in position](#163-what-actually-works-a-static-libstdca-in-position)
- [16.4 `crt-static` works, and is still the wrong answer for this repository](#164-crt-static-works-and-is-still-the-wrong-answer-for-this-repository)
- [16.5 The shipped fix: `build.rs`, and what it does and does not touch](#165-the-shipped-fix-buildrs-and-what-it-does-and-does-not-touch)
- [16.6 The minimal-root test, both configurations, and proof the C++ runtime is real](#166-the-minimal-root-test-both-configurations-and-proof-the-c-runtime-is-real)
- [16.7 Gates, verbatim, on this tree](#167-gates-verbatim-on-this-tree)
- [16.8 Feature disposition: **keep-and-working**](#168-feature-disposition-keep-and-working)
- [16.9 Left for a human](#169-left-for-a-human)
- [17.1 The "static binary" assertions: closed, with the measurement](#171-the-static-binary-assertions-closed-with-the-measurement)
- [17.2 The embed build is now reachable from the front door](#172-the-embed-build-is-now-reachable-from-the-front-door)
- [17.3 The consultation count, reconstructed](#173-the-consultation-count-reconstructed)
- [17.4 `eval/SELECTION*.md` are stale, not hazardous](#174-evalselectionmd-are-stale-not-hazardous)
- [17.5 The tree *is* ahead of the published release, and the tag is `v0.3.0`](#175-the-tree-is-ahead-of-the-published-release-and-the-tag-is-v030)
- [17.6 §16.9 item 5: both claims resolved, one by an addendum](#176-169-item-5-both-claims-resolved-one-by-an-addendum)
- [17.7 What was not fixed, and why](#177-what-was-not-fixed-and-why)
- [18. The answer loop, the arm we did not ship, and the v0.4.0 cut](#18-the-answer-loop-the-arm-we-did-not-ship-and-the-v040-cut)
- [19. Integration gaps G1–G4: a daemon, two hook events, and a real bank identity](#19-integration-gaps-g1g4-a-daemon-two-hook-events-and-a-real-bank-identity)
- [20. Hermes, one port literal, and three claims this section supersedes](#20-hermes-one-port-literal-and-three-claims-this-section-supersedes)
- [21. G5: MCP over HTTP, and what it cost](#21-g5-mcp-over-http-and-what-it-cost)
- [22. Rust best-practices audit, and the two real defects it found](#22-rust-best-practices-audit-and-the-two-real-defects-it-found)
- [23. v0.5.0, and a quota mistake I made while cutting it](#23-v050-and-a-quota-mistake-i-made-while-cutting-it)
- [24. omp added as a seventh host; two integration defects found by running things](#24-omp-added-as-a-seventh-host-two-integration-defects-found-by-running-things)
- [25. The published Linux asset has a glibc floor, and the VPS install found it](#25-the-published-linux-asset-has-a-glibc-floor-and-the-vps-install-found-it)
- [26. v0.5.1: `doctor` was asserting a history that had not happened](#26-v051-doctor-was-asserting-a-history-that-had-not-happened)
- [27. A harness sweep, and the two gaps only running it could find](#27-a-harness-sweep-and-the-two-gaps-only-running-it-could-find)
- [28. omp and pi are two harnesses, and the injection API is not MCP](#28-omp-and-pi-are-two-harnesses-and-the-injection-api-is-not-mcp)
- [29. The musl asset shipped but the installer could never reach it](#29-the-musl-asset-shipped-but-the-installer-could-never-reach-it)
- [30. v0.6.3 deploy: the musl fallback re-verified end-to-end on a live box](#30-v063-deploy-the-musl-fallback-re-verified-end-to-end-on-a-live-box)
- [31. 2026-10-08 live-bank retrieval efficacy audit — pointer](#31-2026-10-08-live-bank-retrieval-efficacy-audit--pointer)
- [32. 2026-10-08: v0.7.0 ships the uniform injection contract — measured before/after](#32-2026-10-08-v070-ships-the-uniform-injection-contract--measured-beforeafter)
- [33. 2026-10-13: the external benchmark landscape mapped, and PrecisionMemBench measured once](#33-2026-10-13-the-external-benchmark-landscape-mapped-and-precisionmembench-measured-once)
- [34. 2026-10-13: the full-scale baseline, `eval/baseline/2026-10-13-v0.7.0/`](#34-2026-10-13-the-full-scale-baseline-evalbaseline2026-10-13-v070)
- [35. 2026-10-14: R&D after the baseline — occurrence time, dated reader, `recall_all@10`, turn granularity](#35-2026-10-14-rd-after-the-baseline--occurrence-time-dated-reader-recall_all10-turn-granularity)
- [36. 2026-10-14: H1.0 — where the missed gold sessions sit (dev set, rank distribution, no LLM)](#36-2026-10-14-h10--where-the-missed-gold-sessions-sit-dev-set-rank-distribution-no-llm)
- [37. 2026-10-14: H1a/H1b/H1c/H2/H3 on the LoCoMo dev set — all levers fail their pre-registered gates; H6 measured](#37-2026-10-14-h1ah1bh1ch2h3-on-the-locomo-dev-set--all-levers-fail-their-pre-registered-gates-h6-measured)
- [38. 2026-10-14: H4 — "reader drowns in context" fails to reproduce on the LoCoMo dev subset](#38-2026-10-14-h4--reader-drowns-in-context-fails-to-reproduce-on-the-locomo-dev-subset)
- [39. 2026-10-14: H5 — dated `answer_quality` re-measure (test consultation #3)](#39-2026-10-14-h5--dated-answer_quality-re-measure-test-consultation-3)
- [40. 2026-10-14: H7 — `bench_concurrency` on a quiet box: PASS, the 2026-10-13 failure was load noise](#40-2026-10-14-h7--bench_concurrency-on-a-quiet-box-pass-the-2026-10-13-failure-was-load-noise)
- [41. 2026-10-15: H1d — the dense arm measured on `recall_all@10` (dev set, gate FAILED; no test consultation)](#41-2026-10-15-h1d--the-dense-arm-measured-on-recall_all10-dev-set-gate-failed-no-test-consultation)
- [42. 2026-10-15: v0.8.0 release acceptance — LongMemEval retrieval, test consultation #4](#42-2026-10-15-v080-release-acceptance--longmemeval-retrieval-test-consultation-4)
- [43. 2026-10-15: H8 — summary-first serve mode (`format: "summary"`) — gate PASSED on the relevance battery](#43-2026-10-15-h8--summary-first-serve-mode-format-summary--gate-passed-on-the-relevance-battery)
- [44. 2026-10-16: H10 — OmniMemEval HaluMem-Medium, memory-wire's first run on a hallucination-resistance corpus (measure-only)](#44-2026-10-16-h10--omnimemeval-halumem-medium-memory-wires-first-run-on-a-hallucination-resistance-corpus-measure-only)
- [45. 2026-10-16: v0.8.1 and v0.8.2 — capsule release, acceptance #5, and an `update` hop that was dead on arrival (fixed same day)](#45-2026-10-16-v081-and-v082--capsule-release-acceptance-5-and-an-update-hop-that-was-dead-on-arrival-fixed-same-day)
- [§47 — H9: the pool-scale overlap re-test answers (BEAM-100k, 2026-10-16)](#47--h9-the-pool-scale-overlap-re-test-answers-beam-100k-2026-10-16)
- [§48 — The relevance battery freezes: 21 labelled cases on a pinned bank (2026-10-16)](#48--the-relevance-battery-freezes-21-labelled-cases-on-a-pinned-bank-2026-10-16)
- [§46 — H12: the dated HaluMem instrument (Dynamic Update answers differently, 2026-10-17)](#46--h12-the-dated-halumem-instrument-dynamic-update-answers-differently-2026-10-17)
- [§49 — Battery artifact regenerated after a credential leak; the renderer now redacts (2026-10-18)](#49--battery-artifact-regenerated-after-a-credential-leak-the-renderer-now-redacts-2026-10-18)
- [§50 — Correction to §49: the leaked token is removed from history (2026-10-18)](#50--correction-to-49-the-leaked-token-is-removed-from-history-2026-10-18)

## 1. Fixed — were wrong, now observed output

| # | Where | Was | Now | Evidence |
|---|---|---|---|---|
| 1 | `README.md` CLI | "Six subcommands" + a table of six; `seed` "is **not built**" | Seven, with `seed` and its four flags | `memory-wire --help` lists `info serve connect hook doctor mcp seed` (+ clap's `help`); `seed --help` shows `--commits/--transcripts/--bank/--db` |
| 2 | `README.md` roadmap | "Not built yet: a `seed` subcommand" | moved to **Shipped** with the other subcommands | `memory-wire info` prints a `seed` line; `seed --db /tmp/mw-seed.db` runs and exits 0 |
| 3 | `docs/INSTALL_FOR_AGENTS.md` step 9 | "the binary ships six subcommands" + a six-line `--help` transcript | seven + the verbatim transcript above | same |
| 4 | `docs/INSTALL_FOR_AGENTS.md` "Not in this build" | row asserting `seed` → `error: unrecognized subcommand 'seed'` | row deleted; replaced by a `backup`-subcommand row saying there is deliberately none | `seed` runs |
| 5 | `README.md` "How it works" | a repeated `append` under a `document_id` "fails the uniqueness constraint and comes back `500 storage error`" | `409 document already exists; use update_mode=replace`, first row unchanged | observed `200` then `409`; the `plan` row still held `plan v1` |
| 6 | `README.md` bounds, `INSTALL` step 4 | "a budget of 1–3 tokens returns `[]`" | the top hit cut to the cap, unlabelled: `budget: 1` → `["auth"]`, `2` → `["auth use"]`, `3` → `["auth uses jo"]`; the marker lands at 4 | `src/recall.rs:135-140` gates the marker on `room > 12`; observed all four budgets |
| 7 | `README.md` connect | "`connect claude-code` → `wired  SessionStart, UserPromptSubmit, Stop`" | `claude-code  wired         SessionStart, UserPromptSubmit, Stop` (host column is real), plus `already-wired -`, the `left alone:` case and the `FAILED … left untouched` case | run against a clean `HOME`, then against this machine's real `~/.claude/settings.json` (restored afterwards) |
| 8 | `README.md`, `INSTALL` step 9 | "`connect` installs the three lifecycle hooks into every agent host" | three hooks into claude-code / codex / copilot-cli; an MCP entry into cursor (`mcpServers`) and opencode (`mcp`) | `HOME=/tmp/… memory-wire connect` on an empty home, all five hosts |
| 9 | `README.md`, `INSTALL` step 9 | "Put `{"background": "..."}` in the config" (implying step 6's `demo`) | the bank the hook resolves from its **own cwd** (git worktree name, else `memory-wire`); `MEMORY_WIRE_BANK` does not override it | `hooks.rs:182-193`; `hook session-start` printed `Project P: keep the rail thin.` only after the *resolved* bank's config carried the key |
| 10 | `README.md`, `INSTALL` step 7 | lifecycle row described as `{"id":…,"content":…,"created_at":…}` | `{"content":…,"created_at":…,"id":…}` — the serialised key order | observed response bytes |
| 11 | `README.md` tests line | `tests/{e2e,scale}.rs` | `tests/{e2e,scale,backup}.rs` (H7.2 added one) | `ls tests/` |
| 12 | `INSTALL` error contract | "`?limit=` that is not a number → axum's own deserialize message"; "unknown path → axum default" | the two literal bodies, so a reader can match them | `?limit=abc` → `400 Failed to deserialize query string: invalid digit found in string`; `/nope` → `404` empty body |

## 2. Verified — were right, re-stated from observed output

| Claim | Observed |
|---|---|
| `/health` body is exactly `ok`, plain text, `200` | `ok` / `200` |
| Retain returns `{"id":"<uuid>"}`; `sed` extracts it | `{"id":"3b3a923f-b3ce-48ed-8829-cf071d6accb3"}` |
| Redaction on write, both fields | `auth uses jose middleware; key [REDACTED:api_key]; mail me at [REDACTED:email]` |
| Recall default is a bare array of strings | `["auth uses jose middleware; key [REDACTED:api_key]; mail me at [REDACTED:email]"]` |
| `budget: 0` → `[]`; `budget: 5` → a 20-char string | `[]`; `["auth use…[truncated]"]` (8 + 12 chars) |
| `MAX_RESULTS` is 100 | 150-memory bank, `budget: 1000000` → exactly 100 |
| `memories` paging: 50 default, 500 cap, `offset` honoured | 50 / 150 (`?limit=99999`) / 5 (`?limit=10&offset=145`) |
| Reflect is top-hit citation, no LLM | `"based on [3b3a923f-…]: auth uses jose middleware; …"` |
| Config: `{}` before, echo on PUT, byte-for-byte on GET, `404 unknown bank` for a bank never created (GET **and** PUT), PUT does not create | all four observed |
| `retainTags` applies to a later retain; `tags` filter finds it | `["jose inherits the bank default tag"]` |
| Delete is idempotent | `{"deleted":true}` then `{"deleted":false}`, both `200` |
| `document_id` + `replace` leaves one row with the last content | `[{"content": "spec v2", …}]` |
| `format:"full"` → `{content,id,score}`; default stays strings | `[{"content":"spec v2","id":"272de770-…","score":1}]` |
| **Unknown-bank rule** (R2): single-resource → 404, collection/aggregate → 200 + empty | `config` GET/PUT `404 unknown bank`; `memories` → `[]`; `stats` → `{"memories":0,"tags":0,"oldest":null,"newest":null}`; `recall` → `[]`; `reflect` → `"no relevant memories"`; `memories/:mid` → `404 unknown memory`; `DELETE memories/:mid` → `200 {"deleted":false}` |
| **Append → 409** (R1), first row byte-unchanged | `409 document already exists; use update_mode=replace`; `plan` row still `plan v1` |
| Other 400s: `invalid bank id`, `invalid content`, `invalid bank config` | observed verbatim |
| `serve` seeds a `default` bank at boot | `select id,name from banks` → `default\|default` on a fresh db |
| `--db` optional; default `$XDG_DATA_HOME/memory-wire/memory.db`, relative `XDG_DATA_HOME` ignored per spec, parent dirs created | `XDG_DATA_HOME=relative/path` + fake `HOME` → `$HOME/.local/share/memory-wire/memory.db` created |
| `hook --help` lists `session-start`, `prompt`, `stop` | yes |
| All three hooks: exit 0, best-effort against a down server | `session-start` against `http://127.0.0.1:1` printed the local framing, exit 0; `prompt` printed the recall section for a bank with content; `stop` retained `session s1 ended; transcript /tmp/nope.jsonl (0 B)` |
| `connect --uninstall --guidelines` refused; unknown host is a clap error | exit 1 / exit 2, both messages observed |
| MCP: 4 tools, JSON-RPC 2.0, stdout protocol-only, stderr logs; unknown tool `-32601` | `tools/list` + `tools/call` over a pipe; stderr empty; `{"code":-32601,"message":"unknown tool: nope"}` |
| MCP annotations: every tool `destructiveHint:false`, only `memory_retain` lacks `readOnlyHint:true` | `{"readOnlyHint":false,"destructiveHint":false,"idempotentHint":false,"openWorldHint":false}` for retain, `readOnlyHint:true` for the other three |
| Installer: `MW_REPO`/`MW_VERSION`/`MW_INSTALL_DIR`/`MW_LOCAL_ASSET`; `--db` echoed in the serve line; `--uninstall` removes the binary only *(superseded: unwires the hosts first, and keeps the binary when unwiring fails — `tests/installer.rs`)* | `MW_LOCAL_ASSET` end-to-end installed `memory-wire 0.1.0` to a temp dir and printed `… serve --addr 127.0.0.1:8888 --db /tmp/mw-inst.db`; uninstall left the db alone |
| Installer: "No GitHub release is published yet", so `MW_REPO` has no working default | default `memory-wire-rs/memory-wire` → `memory-wire: no published release for memory-wire-rs/memory-wire.` exit 1 |
| Installer refusals | unknown flag / `--db` with no value / uninstall-when-absent / asset without the binary → all exit 1 with a named reason |
| Footprint: binary 8,593,368 B (**8.2 MB** MiB) | `stat -c %s target/release/memory-wire` → `8593368` |
| Footprint: idle RSS **10.3 MB** after 1 retain | `ps -o rss` 3 runs → 10368 / 10320 / 10500 KB (mean 10396 = 10.2 MiB) |
| Footprint: 10k storage 2,375,680 B (**2.3 MB**) | `eval/SCALE_SWEEP.md` 10000 row → `2375680` |
| Benchmark retrieval metrics unchanged | `eval/RESULTS.md` overall row: R@5 93.0 / R@10 97.4 / R@20 99.6 / NDCG@10 83.5 / MRR 83.9; `eval/CODING_LIFE.md` hit-rate 100%, R@5 100% |

## 3. Added (H7) — not a correction, a new claim

| Claim | Where | Evidence |
|---|---|---|
| Back up online with `sqlite3 "$MW_DB" ".backup '$MW_DB.bak'"`; restore with `rm -f` of the sidecars then `cp` | `INSTALL` "Back up and restore" | `tests/backup.rs` runs exactly these commands: `.backup` → delete a row → restore → 3 rows back, the row findable again by FTS, the post-backup config gone |
| A naive `cp` of a live WAL store is **not** a backup, and a naive restore is worse than none | same section | same test: the `cp` yields a file with no `memories` table at all; `cp bak db` with the stale `-wal` beside it replays the WAL and returns the live rows, while the documented restore returns the backup's |
| `doctor` runs `PRAGMA integrity_check` and `--strict` fails on a damaged page | `README`, `INSTALL`, `src/doctor.rs` | `doctor::tests::a_store_with_a_damaged_page_should_fail_strict` overwrites a page past the header and asserts `store unreadable: integrity_check` + nonzero strict |
| `doctor` folds an existing store's WAL on the way past (`PASSIVE`, never blocking) | same | `src/doctor.rs::fold_wal`; the missing-store test still asserts nothing is created |
| There is deliberately no `backup` subcommand (H7.4) | `README` CLI + roadmap, `INSTALL` "Not in this build" | `Cmd` in `src/main.rs:47-110` has no `Backup` variant |

## 4. Open — needs a decision this phase is not allowed to make

1. **`plugin/skills/memory-wire/SKILL.md` still carries three claims this sweep
   disproved, and `plugin/` is out of the write scope for Phase 4.** All three
   are one-line fixes: "A *second* `append` under an existing `document_id`
   returns `500 storage error`" (it is `409`); "budgets of 1–3 tokens return
   `[]` rather than a stub" (same defect as #6 — it returns the top hit cut to
   the cap, unlabelled); and "Note the asymmetry: `memories` and `stats` answer
   `200` with `[]` or zeros for a bank that was never created, while `config`
   still `404`s" (replace with the unknown-bank rule, the way README and INSTALL
   now phrase it). Everything else in that file was verified and is correct,
   including both MCP annotation claims and the eight-route list.
2. **`eval/SCALE_SWEEP.md` and `eval/CODING_LIFE.md` disagree with the README's
   Benchmarks table on latency, not on retrieval.** README says scale p50
   "2.6→90ms" and coding-life "p50 1.2ms"; the artifacts say search p50
   2863 µs → 115949 µs (2.9→116 ms) and 1311 µs (1.3 ms). Retrieval metrics are
   identical everywhere, which is what Phase 2 gated on, and this sweep was told
   not to alter benchmark metrics — so the two latency figures need whoever owns
   H2 to say which artifact is authoritative before either number moves.
3. **The pre-retain idle RSS figure.** README explains the 8.7 → 10.3 MB move as
   "8.7 MB *before* the first retain"; three fresh measurements here read 8416 /
   8368 / 8544 KB (8.2 MiB) before the first retain. The post-retain number Phase
   3 pinned is unaffected.
4. **The under-load RSS figure is harness-shaped.** Phase 3's 21.6 MB
   (22,116 KB) is the pinned number and the README states the method as "5,000
   retains + 200 recalls". Re-running exactly that with 8-way concurrent
   `curl` (`xargs -P 8`) read 36,900 KB, because the store serialises on one
   `Mutex<Connection>` and eight in-flight requests hold more per-request state.
   Sequential and concurrent loads are not the same measurement; the doc should
   say which one it means.
5. **`install/get-memory-wire.sh:56-57` prints the *default* data directory in
   its uninstall message**, not the `--db` path the user actually passed. The
   docs now say so explicitly, but the script is the thing that is misleading,
   and `install/` is outside this phase's write scope.
6. **`docs/BENCHMARK.md` predates the MCP server, the `connect`/`hook`/`doctor`
   subcommands and FTS5** — its tool matrix still reports `MCP (rmcp)` and
   `CLI bank/memory/mental-model/fs/explore` as *NOT IMPLEMENTED*, and its
   footprint section says "no release-binary size". None of that is true of this
   tree, but the file is a dated audit record (2026-09-27, debug build) rather
   than a current claim, and it is outside this phase's write scope. It should
   either be re-run or banner-stamped as historical so the next reader does not
   take its matrix as current.

## 5. How to re-run this audit

```bash
cargo build --release
nohup ./target/release/memory-wire serve --addr 127.0.0.1:18899 --db /tmp/canon.db &
export MW=http://127.0.0.1:18899
# …walk INSTALL_FOR_AGENTS.md top to bottom, then:
memory-wire --help && for c in serve connect hook doctor mcp seed; do memory-wire $c --help; done
cargo test --locked && cargo clippy --all-targets --locked -- -D warnings
```

Note two things that will bite a re-run: `doctor` probes `127.0.0.1:8888` unless
`MEMORY_WIRE_URL` is set, and `connect` writes to the real `~/.claude` — point
`HOME` at a scratch directory to sweep it safely.

---

# Final regression gate — 2026-09-27, `0.2.0`

The pre-cut sweep above is the **baseline this round is measured against**; its
numbers are left exactly as recorded, including §2's 8,593,368 B / 10.3 MB /
2,375,680 B rows and the `MW_LOCAL_ASSET` install record. What follows is the
post-cut state: what changed, what it cost, and the two places where the code and
the brief disagree on purpose.

## 6. Retrieval did not regress — measured, not assumed

Two changes could have moved ranking: the `recall.rs` overlap scorer (one
reusable scratch buffer per candidate pool instead of a `String` per token per
document) and `RECALL_POOL_LIMIT` bounding the overlap candidate pool to the
newest 200 rows ∪ the BM25 top-50. Corpus size decides whether the second could
have mattered, so it is stated per suite:

| Suite | Corpus | Over the 200-row bound? | Verdict |
|---|---|---|---|
| longmemeval | 38–62 sessions/question (mean 47.7), 500 questions | **no** — max 62 | pool bound cannot apply |
| coding-life | 15 sessions, 15 queries | **no** | pool bound cannot apply |
| `tests/scale.rs` | 5,000 memories, 100 signals inserted *first* | **yes**, and adversarially | this is the probe |
| `eval/SCALE_SWEEP.md` | 240 / 1k / 5k / 10k | **yes** from 240 up | latency + storage |

So the two quality suites **cannot** detect a pool-bound regression, and this file
says so rather than letting a green longmemeval run stand in for the bound. The
bound is covered by `tests/scale.rs`, whose 100 signals are inserted before 4,900
distractors and therefore sit *outside* the newest-200 window at query time — they
can only enter the pool through the BM25 union clause. It held at 20/20.

| Metric | Baseline | Measured (release) | Delta |
|---|---|---|---|
| longmemeval R@5 | 93.0% | 93.0% | **0.0** |
| longmemeval R@10 | 97.4% | 97.4% | **0.0** |
| longmemeval R@20 | 99.6% | 99.6% | **0.0** |
| longmemeval NDCG@10 | 83.5% | 83.5% | **0.0** |
| longmemeval MRR | 83.9% | 83.9% | **0.0** |
| coding-life P@5 / R@5 / hit-rate | 24.0% / 100% / 100% | 24.0% / 100% / 100% | **0.0** |
| `tests/scale.rs` R@1 / R@5 @5k | 20/20 · 20/20 | 20/20 · 20/20 | **0.0** |

The longmemeval match is not an aggregate coincidence: all **2,500** per-question
values (`eval/results.json`, five metrics × 500 questions) are identical to the
committed artifact, and all six question-type slices match. The rewritten scorer
is bit-identical in aggregate and per-question.

Latency improved everywhere it was measured, which is the point of both changes:

| Latency | Baseline | Measured (release) | Delta |
|---|---|---|---|
| longmemeval p50 | 44 ms (debug) | 6 ms | −86% |
| coding-life p50 | 1311 µs (debug) | 266–616 µs over 5 runs | profile-dominated |
| scale 240 / 1k / 5k / 10k p50 | 2863 / 11828 / 51358 / 115949 µs (debug) | 588 / 893 / 2578 / 4903 µs | −79% / −92% / −95% / −96% |
| `tests/scale.rs` p50 / p95 @5k | 45 / 48 ms (debug) | 13–17 / 16–23 ms | −65% |
| under-load recall p50 / p95 | 45 / 132 ms | 6 / 10 ms | −87% / −92% |
| under-load RSS | 22,116 KB | 12,964 KB | **−9,152 KB (−41.4%)** |

Debug-profile latency is **not** a usable gate: five identical runs of the same
binary span 1.96–2.46 ms on coding-life, against the 1311 µs the old artifact
recorded. The eval artifacts are now generated from `--release` and say so in
their headers; a debug run reports the same retrieval metrics at 2–5× the
latency. `eval/CODING_LIFE.md`'s **1.3 ms was the measured figure and README's
1.2 ms was simply wrong** — no run produced 1.2 ms.

## 7. Where the code and the brief disagree — kept, deliberately

1. **A malformed `update_mode` returns `400 invalid content`.** The frozen error
   table has no field-specific message, so an unknown mode string rides the
   content error even though the content was fine. Observed:
   `{"content":"spec v1","document_id":"plan","update_mode":"upsert"}` →
   `400 invalid content`. A wrong *type* is different and better: axum's
   deserializer answers first, `422 Failed to deserialize the JSON body …
   update_mode: invalid type: boolean`, before any of our code runs. Kept as-is:
   the error table is frozen and adding a field-specific code is a contract
   change, not a doc fix. A repeated `append` under an existing `document_id` is
   still the documented `409`.
2. **The recall `contents` map is one pass, not zero maps.** Eliminating it would
   mean changing `trim_to_budget`'s signature (`src/recall.rs:177`, still
   `pub fn … contents: &HashMap<&str, &str>`), and that signature is frozen. The
   overlap scorer itself is now buffer-reusing — one owned scratch buffer for the
   whole candidate pool, hoisted query index and dedup flags, no per-document
   `HashSet` — and it carries a differential A/B against the previous
   per-document implementation. The map survives as the one remaining allocation,
   and eliminating it is a follow-up that needs the unfreeze.

## 8. Removals, and one construction worth keeping

- **`fastembed` and its ONNX runtime are gone**, not deferred: no `embed`
  feature, and no `fastembed` / `ort` / `tokenizers` entry in `Cargo.lock`. The
  vector arm was formally DECLINED, so PLAN.md §2/§4 still naming `fastembed`
  describe the goal architecture, not this build. `src/embed.rs` survives as the
  dependency-free cosine/rank kernel with no embedder behind it.
- **`consolidate.rs`, `Observation`, `MentalModel` and `DedupWindow` are
  deleted** — the ladder had no scheduler and no caller, the types had no
  constructor, and `DedupWindow` no longer appears anywhere in the tree. Deleted
  rather than left as a model of behaviour that does not run. PLAN.md §1 and the
  README roadmap say so.
- **The shutdown test builds its `Expect: 100-continue` request by hand**
  (`src/main.rs:1626`, `:1674`) instead of sleeping. The ordering is a round-trip,
  not a duration, so the test is deterministic rather than timing-dependent.

## 9. Footprint, re-measured — including one number that moved the wrong way

| Figure | Pinned | Measured | Delta |
|---|---|---|---|
| release binary | 8,593,368 B (8.20 MiB) | **8,816,120 B** (8.41 MiB) | **+222,752 B (+2.59%)** |
| idle RSS, post-retain | 10,396 KB mean | 10,704 KB mean (10.45 MiB) | +308 KB (+3.0%) |
| idle RSS, pre-retain | 8,443 KB mean | 9,123 KB mean (8.91 MiB) | +680 KB (+8.1%) |
| 10k storage, settled | 2,375,680 B | **3,194,880 B** (3.05 MiB) | +819,200 B (+34.5%) |
| 10k storage, WAL unflushed | *not previously measured* | 7,442,440 B (7.10 MiB) | new figure |
| tests | 20 (phase-4 record) / stale 205, 222 | **217** | — |

**The binary grew, and the brief expected it to shrink.** The `fastembed`
removal is real, but it is more than offset by the MCP SDK landing between the
`0.1.0` and `0.2.0` measurements — `rmcp` + `schemars` cost more than `fastembed`
ever did. Recorded as measured; no baseline was moved to hide it.

The 10k store grew for a legible reason. A drop-index-and-`VACUUM` ladder on a
real 10k store attributes it to the two indexes the `document_id` upsert and
content-hash dedup introduced — `idx_memories_bank_hash` 565,248 B (17.7%) and
`idx_memories_bank_doc` 106,496 B (3.3%) — plus the `content_hash` and
`document_id` columns themselves. The pre-existing `idx_memories_bank_time` is
344,064 B, 10.8% (README previously said 10.4%, measured on a 5k store).

**And the storage figure was understating the store all along.** The store runs in
WAL mode and `eval/SCALE_SWEEP.md` reports the *main file* only. At 10,000
memories the real on-disk footprint while the process holds it open is
7,442,440 B (main 3,194,880 + `-wal` 4,214,792 + `-shm` 32,768), collapsing to
3,194,880 B at a clean `wal_checkpoint(TRUNCATE)`. The README now publishes the
settled figure and names the transient one, so neither reader is misled.

## 10. Open items from the sweep above, now closed

- §4.2 (the 1.2 vs 1.3 ms latency contradiction) — **closed**: the artifact was
  right, README was wrong, both now carry a `--release` figure and a profile note.
- §4.3 (pre-retain idle RSS) — **closed**: re-measured at 9,123 KB mean and
  re-pinned, with the pre/post distinction kept explicit.
- §4.4 (under-load RSS is harness-shaped) — **closed by stating the harness**:
  the README now says one process, sequential, over HTTP. The 8-way-concurrent
  reading (36,900 KB) remains true of a concurrent load and is left as a known
  difference rather than a contradiction.
- §4.6 (`docs/BENCHMARK.md` predates MCP) — **closed**: the 0.1.0 matrix is kept
  verbatim as a dated record and banner-marked historical, with a current `0.2.0`
  matrix added below it.
- §4.1 (`plugin/skills/memory-wire/SKILL.md`) — **closed**: the three disproved
  claims are fixed (the `500` is a `409`; budgets 1–3 return the top hit cut to
  the cap, not `[]`; the unknown-bank rule replaces the `memories`/`stats` vs
  `config` asymmetry note).
- §4.5 (`install/get-memory-wire.sh:56-57` prints the default data dir in its
  uninstall message) — **still open**; `install/` was out of this phase's write
  scope and the script is still the misleading thing.


---

# SQLite layer: `synchronous`, statement cache, page cache — 2026-09-28

Three changes at the pragma/statement level in `src/store.rs`, appended rather
than folded into §9 so the pre-cut baseline and the `0.2.0` gate above stay
exactly as recorded. Nothing else moved: no schema object, index, column, API
signature, or ranking behaviour was touched, and `eval/results.json` is
byte-identical to the committed artifact (see §11.4).

**Method, and the caveat that governs every number below.** This box is shared
and was under sustained external load the whole session — `loadavg` between 42
and 98 on 24 cores, and per-round means for the *same binary* varied by up to 3x.
Absolute ops/s is therefore not a usable statistic on this machine; **p50 is**,
because it is a median over 3,000–45,000 samples. Before/after runs were
interleaved (base, change, base, change, …) so drift in that load lands on both
arms, and each configuration was also A/B'd **within one binary** where the
choice allowed it. The `3x` mean swings in the raw logs are the load, not the
change; the p50s do not move that way.

## 11.1 D1 — `PRAGMA synchronous=NORMAL` — the whole win

`configure()` set three pragmas and let SQLite default `synchronous` to `FULL`,
which fsyncs the WAL on every commit. Adding `NORMAL` is the one durability trade
in the diff, and it is documented on the function: at `NORMAL` in WAL mode a
**power loss or OS crash can lose transactions committed in the last few
seconds**; a process crash cannot (the WAL is in the page cache and the next
opener replays it), and the database is never corrupt either way.

| Write path, 9,000 samples per arm | ops/s base | ops/s after | p50 base | p50 after | p50 gain |
|---|---|---|---|---|---|
| `put` @1k corpus | 207.3 | 988.9 | 2,681.7 us | **266.5 us** | **10.1x** |
| `put_tagged` @1k (1 tag) | 141.6 | 1,322.4 | 2,953.6 us | **321.3 us** | **9.2x** |
| `put` @10k corpus | 195.7 | 697.1 | 2,355.3 us | **283.3 us** | **8.3x** |
| `put_tagged` @10k | 241.1 | 756.1 | 2,450.0 us | **339.1 us** | **7.2x** |
| 1,000-row bulk load (the `seed` path) | 140–174 rows/s | 1,145–2,029 rows/s | — | — | **8–11x** |

The brief's raw-SQL figure was 1.98 ms -> 0.099 ms per commit (19.9x). The store's
`put` does more than the bare insert — SHA-256 of the content, the FTS5 insert
trigger, three index updates, and a `find_duplicate` seek — so the *ratio* is
smaller and the *absolute* p50 lands at ~270 us rather than ~99 us. Same
direction, same mechanism.

**Batched write, as a control rather than a claim.** `Store` has no batch-insert
API, so a multi-row transaction was priced through raw `rusqlite` against the
same schema and the same three original pragmas: one commit per 1,000 rows was
already 16.0 tx/s (~60 us/row) before and 16.7 tx/s after, i.e. **unchanged**,
because a per-commit fsync amortized over 1,000 rows was never the cost. That is
the point of D1: it moves exactly the per-commit cost and nothing else.

RSS: 10,720 KB -> 10,729 KB idle (3 runs each). No change.

## 11.2 D3 — `prepare_cached` on 6 of 13 sites; 7 left on `prepare`, with reasons

`Rows::drop` calls `sqlite3_reset` (rusqlite `src/row.rs:109`), so a row iterator
that goes out of scope always returns a *reset* statement to the cache. That
makes the `get()`/`get_bank_config()` "read one row and return" shape safe to
cache — verified directly rather than assumed, since an un-reset cached
statement would continue the previous cursor and answer with a stale row.

| Read path, 45,000 samples per arm | ops/s base | ops/s after | p50 base | p50 after |
|---|---|---|---|---|
| `get` @1k | 72,241 | 193,824 | 12.8 us | **4.2 us** (3.0x) |
| `get` @10k | 54,692 | 197,449 | 10.7 us | **4.7 us** (2.3x) |
| `list_page` @1k | 8,056 | 11,013 | 86.7 us | 71.6 us (1.21x) |
| `list_page` @10k | 2,350 | 2,924 | 321.1 us | 287.0 us (1.12x) |

Converted: `list_conn`, `list_page_conn`, `get`, `get_bank_config` (on both the
retain and recall path), `bank_ttls`, and the per-tag `memory_tags` insert inside
`put_doc`. Six static SQL strings against rusqlite's 16-slot LRU, so nothing
evicts anything.

Left on `prepare`, each with the reason now in a code comment:

| Site | Why not |
|---|---|
| `recall_pool_conn` | SQL text carries one `?` per hit id and per tag: up to ~1,000 distinct strings against 16 LRU slots. Caching it thrashes and pins 16 prepared statements alive. |
| `keyword_search_conn` | Same shape, narrower: 21 keys (0–20 tags) against 16 slots. The common tag-free shape is one key, but a tag-filtered recall would evict it. |
| backfill `SELECT … content_hash IS NULL` | Marker-gated: runs at most once per database, ever. Nothing to amortize against. |
| `has_column` (`PRAGMA table_info`) | ~5 calls per process *open*, never on a request path, and the text interpolates the table name. |
| 3 test helpers (`tags_of`, `bank_columns`, `has_background_column`) | Test-only. Editing test source for zero production benefit is diff noise. |

On the write path D3 is small and honestly so: `put_tagged` p50 321.3 -> 322.7 us
@1k and 339.1 -> 321.9 us @10k, because after D1 a single commit costs ~270 us and
one saved parse is a small fraction of it. **D3's real win is the `get` route
(2.3–3.0x), not the retain.** `recall` p50 was 11,365.6 -> 9,966.9 us @1k and
25,079.4 -> 22,572.5 us @10k — flat, as it must be, since that code is unchanged;
it is the control that says the arm was not simply quieter.

**Not done, and it is the bigger fish:** `conn.execute(...)` and `conn.query_row(...)`
prepare internally on every call and are on the retain path (`put_bank`,
`find_duplicate`, the tag delete, `set_bank_config`, the sweep). Roughly six
uncached parses per retain survive this change. Converting them is the same
one-word edit at ~8 more sites, and it is a separate change from this one.

## 11.3 D4 — `cache_size` and `mmap_size`: one shipped, one refused

RSS by `ps -o rss` against a `serve` on a scratch `--db`, read after `/health` +
1 retain (the README's own idle definition), mean of 3 runs per setting:

| `cache_size` / `mmap_size` | idle RSS | vs unset | RSS under load | vs unset |
|---|---|---|---|---|
| unset / 0 (shipped) | **10,639 KB** | — | **13,540 KB** | — |
| -8192 (8 MB) / 0 | 10,728 KB | +89 KB | 13,664 KB | +124 KB |
| -32768 (32 MB) / 0 | 10,744 KB | +105 KB | 13,720 KB | +180 KB |
| unset / 64 MB | 10,716 KB | +77 KB | **15,472 KB** | **+1,932 KB** |
| unset / 256 MB | 10,679 KB | +40 KB | **15,876 KB** | **+2,336 KB** |
| -8192 (8 MB) / 64 MB | 10,819 KB | +180 KB | 15,556 KB | +2,016 KB |
| -32768 (32 MB) / 256 MB | 10,689 KB | +51 KB | 15,868 KB | +2,328 KB |

**`mmap_size=0` is a refusal, and a large one.** Mapped database pages count
toward RSS. 64 MB and 256 MB cost **+1.9 MB and +2.3 MB under load — +15% / +17%**
— for no throughput gain at any setting measured: with a 32 MB cache, `put` p50
271.0 -> 275.8 us, `put_tagged` 314.5 -> 320.4 us, and a 1,000-row batched
transaction 19.2 -> 15.2/s. Unlike a cache ceiling, an mmap region is paid in
resident pages whether or not it earns its keep.

**`cache_size` stays at the default (-2000), and the reason is structural.**
Same binary both arms, 9,600 samples per arm, 4 alternating rounds, 10k corpus:

| | default | 32 MB |
|---|---|---|
| `put` p50 | 287.7 us | 286.1 us (**-0.6%**) |
| `put_tagged` p50 | 330.7 us | 320.6 us (-3.1%, better in 3 of 4 rounds) |
| idle RSS | 10,639 KB | 10,744 KB (**+105 KB**) |

An earlier 2-round sweep read this as -5.0% / -8.4%; the 4-round same-binary
A/B does not reproduce it, and the 4-round reading is the one to believe. So the
honest summary is: **at most a 3% median gain on one metric, and a reproducible
+105 KB of RSS.** A bigger page cache would pay off if recall read the whole
bank; it does not. The candidate pool is the newest 200 rows plus the BM25 hits,
so the read working set is bounded however large the bank grows and 2 MB already
holds it. 8 MB was measured too (-1.8% / -3.9%) for +89 KB — the same RSS within
noise, for less than half an already-unresolvable gain. A knob that costs RSS
and buys nothing measurable is a knob to leave alone; it is stated explicitly so
the choice is pinned rather than inherited.

**Shipped config, RSS re-measured (4 runs):** idle 10,760 / 10,652 / 10,580 /
10,748 KB, **mean 10,685 KB (10.43 MiB)**; under load 13,316 KB. Against
§9's pinned 10,704 KB post-retain, and against the 10,720 KB this same harness
measured on the **unmodified** `0.2.0` binary on this box, that is **-19 KB** —
inside the run-to-run band (10,512–10,884 KB across every configuration
measured today). **The README's headline 10.5 MB idle-RSS claim is not
invalidated and was left untouched.**

> **SUPERSEDED — see §12.4.** "Left untouched" was true when this section was
> written. The read pool has since added four more connections' worth of page
> cache, and the claim no longer holds: measured 2026-09-28 over 7 rounds, idle
> post-retain is **10,716–11,080 kB, mean 10,911 kB (10.65 MiB)**, and the
> README now publishes that range instead of a point value. This section is left
> exactly as recorded so the page-cache deltas below stay legible.

## 11.4 Gates — verbatim, and one thing the eval run broke

| Gate | Result |
|---|---|
| `cargo test --locked` x3 | **217 passed, 0 failed**, 3/3 runs: 117 lib + 94 bin + 2 backup + 2 e2e + 1 scale + 1 doc-test |
| `cargo clippy --all-targets --all-features --locked -- -D warnings` | clean, exit 0 |
| `cargo doc --no-deps --all-features --locked` | 0 warnings |
| longmemeval R@5 / R@10 / R@20 / NDCG@10 / MRR | **93.0 / 97.4 / 99.6 / 83.5 / 83.9 — all unchanged** |

The retrieval match is not an aggregate coincidence: `eval/results.json` is
**byte-identical** to the committed artifact after the run (`git diff` empty;
500 records, 5 metrics each = 2,500 values), and all six question-type slices
match. Nothing about ranking can have moved, because nothing that feeds it did.

**`cargo run --release --example longmemeval` has a side effect worth flagging.**
Running the documented reproduce command **overwrote `eval/RESULTS.md`**:
it deleted the hand-written methodology note (the one stating that the 200-row
candidate pool never binds on this suite, 38–62 sessions per question, which
§6 above depends on) and replaced the pinned 5–7 ms p50 column with this run's
11–14 ms — a load artifact of a box at `loadavg` 84. It was reverted
(`git checkout eval/RESULTS.md`); the retrieval metrics it produced were
identical, so nothing was lost but the note. **The generator should not be
rewriting a curated note, and it should not overwrite a latency column from a
single run.** Left alone here: `examples/longmemeval.rs` was outside this
change's write scope and another task owns `examples/`.

**Binary:** 8,816,120 B -> **8,824,696 B**, +8,576 B (+0.097%). Still "8.4 MB".
The README's exact byte count was updated to match; its RSS row was not, because
§11.3 shows the claim still holds.

---

# §12 — the current published state (`v0.3.0`) — measured 2026-09-27 and 2026-09-28

§11 recorded the SQLite pragma/statement work. §12 records everything else that
landed on top of it, every number that moved, and — deliberately, at length —
every measurement that **did not** work out. Nothing here is a new claim about
the product's shape; it is the re-pin and the honest negatives.

## 12.0 What this section is, and the machine it was measured on

**Everything in §12 is in the published `v0.3.0` tag and release.**
`Cargo.toml` says `0.3.0` and `v0.3.0` is cut, so the version string describes
the tree and the release alike. The earlier framing here — "the tree on `main` is
substantially ahead of the published `v0.2.0` tag and release, and `Cargo.toml`
still says `0.2.0`" — was true when written and is now false on both counts; the
3db88b4 removal of the E3/E4 levers and 3e902ff's version bump are both inside
the tag. `main` is one oracle-rerank harness ahead of the tag, which touches no
number below.

**The machine, because it governs every latency number in this section.** The
box is shared and was under sustained load from unrelated work for the whole
period — a fleet of `ultra_granular_001_regional_hpo.py` processes at ~91% CPU
each plus an API service at ~470%. Observed `loadavg` across this work ranged
**20.9 to 48.1 on 24 cores**, and per-round means for the *same binary* varied by
up to 3x. Therefore:

- **Structural measurements are trustworthy and are pinned exactly**: byte
  counts, page counts, row counts, test counts, recall metrics, index sizes.
- **Wall-clock latency is not.** It is reported here as a measured **range with
  its load window**, never as a point value. Where a before/after exists it is
  interleaved across >=3 alternating rounds.
- The battery's per-harness load is recorded in `/tmp/mw-battery.log` for this
  session; the committed artifacts each carry their own date/profile/machine
  provenance line, and the four latency-heavy ones now carry an explicit
  "do not pin this" note in their own text.

## 12.1 Feature work — the complete list

Everything here is code that already existed before this record was written; this
section is the index, not the changelog.

| # | Change | What it is | Where it is recorded |
|---|---|---|---|
| 1 | TTL sweep | per-bank `ttl_days` plus the explicit `memory-wire sweep` that enforces it. Off by default, no scheduler, one transaction per bank, FTS entry retired by the `memories_ad` trigger. A value this build cannot use reads as *no policy* rather than failing the write | README "Forgetting"; `src/sweep.rs` |
| 2 | Graceful shutdown | SIGINT/SIGTERM stop accepting and drain in-flight requests. The shutdown test builds its `Expect: 100-continue` request by hand rather than sleeping, so the ordering assertion is a round-trip, not a duration | §8; README CLI |
| 3 | Loopback-default bind | `serve --addr` defaults to `127.0.0.1:8899` because there is no authentication. A non-loopback address still binds and says so once on stderr first | README CLI |
| 4 | Dead-code removal | `consolidate.rs`, `Observation`, `MentalModel`, `DedupWindow` deleted; the `fastembed` dependency, the `ort`/`tokenizers` transitive entries and the `embed` cargo feature removed. Only the dependency-free `cosine`/`rank_by_cosine` kernel survives, with no embedder and no producer behind it | §8; `docs/VERSIONS.md` §3 |
| 5 | Poisoned-lock fix | a poisoned writer lock used to panic on the next `lock()`, so one panic in any writer took the store down permanently. Fixed so a poisoned lock is recovered and reported | `src/store.rs` |
| 6 | Swallowed-error fix | storage errors that were being dropped rather than propagated; every one now surfaces as the same opaque `500 storage error` the HTTP contract promises, so a failure cannot read as an empty success | README error contract |
| 7 | `UpdateMode` enum | `document_id` upsert made explicit: `replace` (the default, works repeatedly) and `append` (single-use per document id — a second one is a `409` and the first row survives). Replaces stringly-typed mode dispatch | README "How it works" |
| 8 | `created_at: Option<String>` | the insert path stamps RFC 3339 UTC or does not; the type now says so, and a memory stored without capture context no longer claims an empty one | README lifecycle routes |
| 9 | Recall scorer rewrite | token-overlap ranking rewritten so the candidate pool is newest-200-rows ∪ BM25 top-50, fused by RRF k=60 with a 100-result cap. Recall cost stopped growing with the bank | `eval/BENCH_RECALL_CURVE.md` |
| 10 | `synchronous=NORMAL` | §11.1. No fsync per commit. **8-10x on the write path, not the predicted 19.9x** | §11.1, §12.2 |
| 11 | `prepare_cached` | 6 of 13 static-SQL read sites; the other 7 stay on `prepare` with a recorded reason. `get` p50 12.8 → 4.2 us @1k | §11.2 |
| 12 | 4-connection WAL read pool | writer-first with spill-on-contention. **Kept because the no-pool control collapses; the cost is RSS** | §12.3 |
| 13 | FTS5 `detail=none` | no positional data in the index. **Index 434,176 → 262,144 B, −39.6%. No latency win is possible or claimed** | §12.5 |
| 14 | `doctor` store integrity | `PRAGMA integrity_check`; a damaged page is reported `unreadable` and fails `--strict` rather than being counted | §3 |
| 15 | Five benchmark harnesses + tracked fixture | `bench_footprint`, `bench_write`, `bench_recall_curve`, `bench_concurrency`, `bench_coldstart`, plus a working soak artifact; the 8 KB coding-life fixture is tracked so a clean clone can run the suite | `eval/`; `eval/README.md` |
| 16 | Generator owns its own artifacts | three harnesses were destroying curated prose in their own committed output. Fixed — see §12.6 | §12.6 |

## 12.2 The predicted 19.9x that reproduced as 8-10x

`docs/audit/2026-09-27-PLAN.md` quoted a raw-SQL measurement of 1.980 ms/commit at
`synchronous=FULL` against 0.099 ms/commit at `NORMAL` and called it "a 19.9x
headroom from one pragma". **19.9x is not a number this store produces, and it
was never going to be.** The raw figure is a bare single-row `INSERT`; the
store's `put` additionally does SHA-256 of the content, the FTS5 insert trigger,
three index updates and a `find_duplicate` seek, so the per-commit *fraction* that
a pragma can remove is smaller and the absolute p50 lands ~270 us rather than
~99 us.

Measured, interleaved, 9,000 samples per arm (full table in §11.1):
`put` p50 2,681.7 → 266.5 us @1k, 2,355.3 → 283.3 us @10k; `put_tagged`
2,953.6 → 321.3 us @1k, 2,450.0 → 339.1 us @10k; 1,000-row bulk load
140–174 → 1,145–2,029 rows/s. That is **7.2x-10.1x**, and it is what the docs now
say. The direction and the mechanism are the same; the number is smaller, and the
19.9x figure has been struck from `docs/audit/2026-09-27-PLAN.md` rather than left as a prediction.

## 12.3 The read pool: kept for throughput, paid for in memory

`READ_POOL_SIZE = 4`, chosen by measurement rather than taste:

| Pool size | 1.5x scaling floor at 64 clients | Soak RSS |
|---|---|---|
| 2 (writer only) | **1.23x — FAILS** | — |
| **4 (shipped)** | 1.89x — passes | within ceiling |
| 8 | nothing further to gain | **23.7–24.2 MB against a 23.8 MB ceiling** |

**The measurement that justifies keeping it** is the no-pool control. With the
pool, aggregate in-process recall throughput at 64 clients is **772.0 ops/s
(760.9–791.8)** against **408.7 ops/s (351.3–464.9)** for 1 client — a **1.89x**
gain, clearing the 1.5x floor. The no-pool control collapses to **243–496 ops/s
at 64 clients**, i.e. *below* its own 1-client figure, and fails the gate at
0.87x. That control is the whole argument: without it a 1.89x number means
nothing.

**The measurement that justifies the "writer-first" policy is a memory one, and
it points the other way.** Under a 16-client mixed soak, total RSS is
**19.0–20.9 MB writer-first against 25.3–27.4 MB pool-first** against a 23.8 MB
ceiling. So the shipped design is deliberately *not* the one that maximises
parallel recall: a reader takes the writer's connection when it can, and spills
to a pool neighbour only under contention. Idle RSS is unaffected either way.
Today's committed soak run (`eval/SOAK.md`, loadavg 47.6) shows RSS 7.6 → 27.2 MB
against the 23.8 MB ceiling and **PASS** — the gate is on RSS *growth* against
the page-cache ceiling, not on the total.

**A 4-5x single-client read regression was predicted and did not reproduce.** A
second connection ought to mean a second, cold page cache: the 2,000-memory store
is **729,088 B**, which fits inside *any* connection's default 2 MB page cache, so
there is no cold-cache penalty to pay and no regression to observe. The mechanism
was real; its precondition was not met by a corpus this small. Recorded as a
prediction that did not reproduce, not as a finding.

## 12.4 RSS: re-pinned as a range, and the two settings that were refused

| Figure | Previously pinned | Measured 2026-09-28 | Load | Rounds |
|---|---|---|---|---|
| idle RSS, pre-retain | 9,123 kB (8.91 MiB) | **9,196–9,536 kB, mean 9,351 kB (9.13 MiB)** | loadavg 25.0 | 7 |
| idle RSS, post-retain | 10,704 kB (10.45 MiB) | **10,716–11,080 kB** (7-round mean 10,911 kB / 10.65 MiB, plus the committed harness's own 11,080 kB read) | loadavg 21.0–25.0 | 8 |
| RSS under load (5k retains + 200 recalls, HTTP, sequential) | 12,964 kB (README) / 13,316 kB (§11.3) | **13,084–13,360 kB, mean 13,249 kB (12.94 MiB)** | loadavg 20.9–29.9 | 3 |
| release binary | 8,824,696 B | **8,836,032 B** (8.43 MiB) | — | exact |
| 10k storage, settled main | 3,194,880 B | **3,022,848 B** (2.88 MiB) | — | exact |
| 10k storage, settled total | 3,227,648 B | **3,055,616 B** (2.91 MiB) | — | exact |
| 10k storage, WAL unflushed | 7,442,440 B | **7,237,496 B** (6.90 MiB) | — | exact |
| index bytes per 1k memories | 322,764 B | **305,561 B** | — | exact |
| tests | 217 (117 lib) | **237** (137 lib + 94 bin + 2 backup + 2 e2e + 1 scale + 1 doc-test) | — | exact |

**"Idle RSS is flat" is no longer a true sentence, and the README now says so.**
The old pin sits at the very bottom of today's band, so the claim moved up by
roughly 200 kB; the plausible cause is the read pool's extra page caches. This was
*not* an interleaved pre-pool/post-pool A/B — the pre-pool binary was not rebuilt
for this measurement — so the honest claim is "the range moved up by about
200 kB", not an attributed delta.

**The structural numbers were bit-stable across two independent runs, which is
the check that the wall-clock split is real.** `eval/BENCH_FOOTPRINT.md` was run
twice today at `loadavg` 34.4 and 21.1 and returned *identical* byte counts both
times — 7,237,496 unflushed, 3,055,616 settled total, 3,022,848 settled main,
305,561 per 1k — while its RSS rows moved (11,020 → 11,080 kB) and
`eval/BENCH_RECALL_CURVE.md`'s p50 column moved 2-3x against a fixed set of
quality metrics. Byte counts and recall metrics are pinnable; latency is not.

**The page-cache tuning was tried and rejected, and the rejection is the result.**
Same binary both arms, 9,600 samples per arm, 4 alternating rounds, 10k corpus:
`cache_size=32MB` moved `put` p50 287.7 → 286.1 us (**−0.6%**) and cost a
reproducible **+105 KB** of idle RSS. `mmap_size=64MB` and `256MB` cost
**+1,932 KB and +2,336 KB under load — +15% and +17% RSS — for no throughput gain
at any setting measured**, because mapped database pages count toward RSS whether
or not they earn their keep. An earlier 2-round sweep read `cache_size` as
−5.0%/−8.4%; the 4-round same-binary A/B does not reproduce it, and the 4-round
reading is the one to believe. Both knobs therefore stay at the SQLite defaults.
A bigger page cache would pay off if recall read the whole bank; it does not —
the read working set is bounded however large the bank grows, and 2 MB already
holds it.

## 12.5 `detail=none`: a real storage win, and a latency win that cannot exist

`memories_fts` is now created with `detail=none`, gated by a one-shot
`fts_detail_none` marker in the existing `schema_markers` table so the migration
runs once per database and never re-runs. Byte-deterministic on every measurement.

| Object | Before | After | Delta |
|---|---|---|---|
| whole FTS index | 434,176 B | **262,144 B** | **−172,032 B (−39.6%)** |
| `memories_fts_data` | 331,776 B | **159,744 B** | −172,032 B |
| `memories_fts_docsize` | 94,208 B | 94,208 B | unchanged |

`docsize` is unchanged **because `bm25()` needs it** — that is the reason this
trade is possible at all, and the reason it stops there.

**There is no latency win here and none is claimed.** The tempting story is that
a smaller index is a faster index. It cannot be, for this store: recall's
candidate pool is bounded by construction — the newest 200 rows ∪ at most 50 BM25
hits — so there is **no full index scan for `detail=none` to accelerate**. The
`eval/BENCH_RECALL_CURVE.md` artifact is the proof, and it is the same shape
before and after: the scan behind the pool *is* the FTS5 `MATCH` walk, and that
walk still grows with the bank (see the curve's "bounded fusion, unbounded scan"
paragraph). The correct statement is: **−172,032 B of resident and on-disk index
at 10k memories, and no latency change, because the index is not the bottleneck
and never was.**

## 12.6 Three generators were destroying their own committed output

This is the defect class that motivated the work, and it had **three** instances,
not one.

1. **`examples/longmemeval.rs` deleted the methodology paragraph** in
   `eval/RESULTS.md`. The generator emitted a heading, a one-line methodology
   note and a table; everything between the note and the table was hand-written
   and was silently lost on every run. §11.4 recorded the incident and left it
   unfixed as out-of-scope. **Fixed**: the paragraph is now part of the
   generator's template, and the two figures inside it that could go stale — the
   per-question haystack range and mean, and the count of per-question values —
   are **computed from the run** rather than hand-pinned, so they cannot
   contradict the run that wrote them. Verified: a fresh run reproduces the
   committed file with exactly three differences, all of them intended — the run
   date, the newly added "do not pin the p50 column" caveat, and the p50 column
   itself. The computed session range reproduces the hand-written one exactly:
   **38-62 sessions, mean 47.7**.
2. **`examples/scale_sweep.rs` had the same defect.** Its committed
   `eval/SCALE_SWEEP.md` carried a hand-written paragraph explaining that the
   `DB bytes` column is the main file only, with three hard-coded byte counts in
   it. A bare run deleted the paragraph, and when re-run the byte counts would
   have been a month stale. **Fixed**: the paragraph is in the template, and the
   three stale numbers are **gone from it entirely** — the WAL and
   post-checkpoint figures are delegated to `eval/BENCH_FOOTPRINT.md`, which
   measures both on every run. A second copy of a byte count is a second thing to
   go stale.
3. **`examples/coding_life.rs` had it too**, and this one had already fired: its
   committed artifact carried a run-date line and a "p50 moves ±40% run to run"
   caveat that the generator did not emit. Regenerating it during this work
   deleted them, which is how the third instance was found. **Fixed** the same
   way, with the caveat text in the template.

**The `--out-md` default, and the approach taken.** Every harness defaulted
`--out-md` to a path under `eval/`, so a bare `cargo run --release --example
soak` silently replaced a reviewed artifact. The fix is **one shared rule**:
`bench_common::out_md(args, name)` returns the caller's `--out-md` when given, and
otherwise writes to a scratch file under `$TMPDIR` and prints where. Updating a
committed artifact now requires naming it (`--out-md eval/SOAK.md`).

*Why this approach and not the alternative.* The other option — keep the
`eval/` default and require an explicit `--out-md` to write at all — was rejected
because it makes the *common* case a failure and the *destructive* case easy: a
caller who wants a quick look at the numbers would have to learn a flag before
their first run, and the flag's absence would then be the thing that stops a
silent overwrite. Writing to a temp path by default means a bare run is always
harmless and always tells you where it put the file; the cost of being wrong is
one extra flag on the run you actually meant to keep. One definition, shared by
all eleven harnesses, because five separate copies of this rule is how the rule
drifted.

**Also fixed while in the examples**, both cases of a generated artifact asserting
something false about the build it was generated from: `bench_write`'s header
claimed the store "never sets `synchronous`", which stopped being true when
`synchronous=NORMAL` shipped (it now says what the store *does* set, and that the
artifact's numbers are the *after* side of §11.1); and the `soak` and
`bench_concurrency` headers described the store as "a single `Mutex<Connection>`",
which stopped being true when the read pool landed.

## 12.7 Two claims that were simply wrong

**"Recall throughput measured flat at ~60 rec/s whether 1 or 64 concurrent clients
hit the server."** This was quoted in `docs/audit/2026-09-27-PLAN.md` as the motivating measurement for
the whole of Phase B, and it is an **artifact of how it was measured**: over HTTP,
with Python clients, on a box at `loadavg` 105. In-process, on this tree, a single
client does **408.7 ops/s (351.3–464.9)** — not 60. The 60 is the Python client
and the scheduler. The *latency* growth in that same measurement (17.2 ms → 55.4 →
220.6 → 1012.3 ms) was real, and it is why the pool exists; the *throughput*
claim was not. `docs/audit/2026-09-27-PLAN.md` now quotes the original and retracts it in place.

**`docs/BENCHMARK.md`'s "MCP tools (rmcp) — NOT IMPLEMENTED" row.** This is a
true record of the `0.1.0` audit and a false statement about the current tree,
and it was sitting in a table a reader could take at face value. **It has been
labelled in place, not deleted**: the row reads `NOT IMPLEMENTED *(true at 0.1.0
only; shipped at 0.2.0 — §5)*`, the section heading now carries the version and
the date, and §1's banner says so too. A historical number that gets deleted is a
number nobody can check; one that gets labelled is a number nobody can
misread.

## 12.8 Other stale numbers, and what happened to each

| Where | Was | Now | Why |
|---|---|---|---|
| `docs/audit/2026-09-27-PLAN.md` status | "217 tests green ... release binary 8,816,120 B" | kept as the *reference point* the plan was measured against, with a pointer forward | it is the pre-plan baseline; moving it would destroy the delta |
| `docs/audit/2026-09-27-PLAN.md` Phase A | "13 `.prepare(` call sites, zero `prepare_cached`" | 6 of 13, 7 with recorded reasons | §11.2 |
| `docs/audit/2026-09-27-PLAN.md` Phase B | "flat ~60 rec/s" | retracted in place with the in-process number | §12.7 |
| `docs/audit/2026-09-27-PLAN.md` Phase B | "19.9x headroom" | struck, replaced with 8-10x | §12.2 |
| `docs/audit/2026-09-27-PLAN.md` Phase B | the Porter-stemmer morphology probe | **not done**; the probe was not re-run, so 1-of-3 / 6-of-7 is the only evidence and is unversioned | the storage win on the same axis shipped instead |
| `docs/BENCHMARK.md` §5 | 217 tests, binary 8,816,120 B | 237 tests, binary 8,836,032 B | re-measured |
| `docs/VERSIONS.md` §3 | "INCOMPLETE — omits `rmcp`" | **complete**, regenerated; `fastembed`/`ort`/`tokenizers` confirmed absent | §12.4 |
| `docs/BENCHMARK_SCALE.md` | the 13-17 ms / 16-23 ms p50 pair, profile unverified | **left exactly as recorded**, with its own standing note that the profile is unverified | not re-measured here; inventing a replacement would be worse than the ambiguity |
| `docs/CONSISTENCY.md` §2 | 8,593,368 B, 10.3 MB, 2,375,680 B, 20 tests | left verbatim | §1-§5 is the baseline §9's deltas are computed from |
| `eval/CODING_LIFE.md` | p50 "266 us" in a table whose own prose said 364-616 us | regenerated, self-consistent, with the range caveat in the template | the two halves of that file disagreed with each other |
| `eval/SCALE_SWEEP.md` | 3,194,880 B and 7,442,440 B hand-written in prose | regenerated; the stale copies removed from the template | §12.6 |
| `eval/BENCH_RECALL_CURVE.md` | p50 1,366 → 97,986 us | p50 2,443 → 131,642 us at loadavg 36 | **quality rows are bit-identical** (R@1 78.1/75.0/81.2/75.0, R@5 100% at every size, 32 gold in BM25 at every size — these are the **pre-E1** figures; the shipped weights read R@1 71.9/75.0/75.0/71.9, R@5 96.9/84.4/90.6/90.6%, see §13); only wall-clock moved. This is the clearest single demonstration of the structural/wall-clock split |
| `README.md` "RSS under load" | "recall p50 6 ms / p95 10 ms" | **not re-pinned**; the equivalent HTTP round trip measures 13.8-32.2 ms per `curl`, which is the client, not recall. The store's own recall figures are cited instead | §12.4 |

## 12.9 Gates — verbatim, 2026-09-28

| Gate | Result |
|---|---|
| `cargo test --locked` | **237 passed, 0 failed**: 137 lib + 94 bin + 2 backup + 2 e2e + 1 scale + 1 doc-test |
| `cargo clippy --all-targets --all-features --locked -- -D warnings` | clean, exit 0 |
| `cargo doc --no-deps --all-features --locked` | 0 warnings |
| `cargo run --release --example longmemeval -- --data eval/data/longmemeval_s_cleaned.json --n 500` | R@5 93.0 / R@10 97.4 / R@20 99.6 / NDCG@10 83.5 / MRR 83.9 — **the pre-E1 control row.** This run was taken while the overlap stream still voted at 1.00; the shipped `overlap: 0.25` reads 97.2 / 98.6 / 99.6 / 88.2 / 89.2, which is what `eval/RESULTS.md` publishes |

**The retrieval match is not an aggregate coincidence.** All 500 per-question
values for `recall_any_at_5`, `recall_any_at_10`, `recall_any_at_20`, `mrr` and
`ndcg_at_10` — 2,500 numbers, plus `question_id` and `question_type` — were
compared field by field against the pre-change `eval/results.json` and are
**identical, 0 differences out of 3,500 compared values**. All six question-type
slices match too.

`eval/results.json` itself is deliberately **not** claimed byte-identical: it
embeds a per-question `latency_ms` recorded from the wall clock, which is
load-dependent by construction and differs between runs. The per-question
*metric* fields are the invariant, and those are what is asserted. Quoting the
byte-identity of a file that carries a timestamp would be quoting a coincidence
as a guarantee.

> **Correction, 2026-09-28.** This paragraph used to give that field's median as
> "6 ms in the committed artifact's run, 8 ms today, 14 ms at loadavg 44". **None
> of the three is a committed number.** `eval/results.json` is gitignored
> (`.gitignore:13`) — it is a local byproduct, not an artifact of record — and the
> copy in this working tree now reads a median of 9 ms, so the "8 ms" was stale
> as well as unciteable. The committed latency for this suite is the `p50 ms`
> column of `eval/RESULTS.md`, which reads **11 ms** for the same run, and that
> is a different quantity from the median of a per-question field: one is the
> harness's own p50 over the whole run, the other is the median of 500
> per-question observations. The figures are deleted rather than re-pinned
> because there is no committed artifact to re-pin them from.

---

## §13 — Idle-box re-measurement of the recall curve (2026-09-28)

Every latency figure in §12 was measured on a box this record elsewhere bounds at
**loadavg 20.9–48.1 on 24 cores** (§12.0), under unrelated
`ultra_granular_001_regional_hpo.py` processes and `hindsight-api`, and was
published as a range for that reason. The machine later rebooted and came back
quiet, so the recall curve was re-measured properly.

> **Correction, 2026-09-28.** This paragraph used to say §12 was measured at
> "26–112 on 24 cores". That window belongs to no §12 figure: §12.0 records
> 20.9–48.1, §12.4's per-figure windows are 20.9–29.9, 21.0–25.0 and 25.0, and
> the two heaviest `eval/` runs it cites are `eval/BENCH_FOOTPRINT.md` at
> loadavg 34.4 and 21.1 and `eval/SOAK.md` at 47.6. **The 26–112 window is
> unaccounted for and has been dropped rather than re-attributed.** The two load
> windows that *are* recorded — §11's own session at 42–98 and §12's at 20.9–48.1
> — are left exactly as recorded in their own sections; both are per-session
> observations whose raw log (`/tmp/mw-battery.log`) is not in the repository, so
> neither can be re-derived from here.

Three `bench_recall_curve` rounds at load **8.36–8.61**, p50 in µs. The
`§12 loaded range` column is the only one of the two ranges here whose source run
is not in the repository — it appears in no other file and no longer matches
`eval/BENCH_RECALL_CURVE.md` at any generation. It is left exactly as recorded and
flagged rather than reconciled, because the run that produced it cannot be
re-derived from this tree.

| Memories | r1 | r2 | r3 | idle median | §12 loaded range | inflation |
|---|---|---|---|---|---|---|
| 1,000 | 1,015 | 1,010 | 1,132 | **1,015** | 1,137–2,519 | 1.1–2.5× |
| 10,000 | 6,129 | 5,918 | 6,454 | **6,129** | 6,394–17,197 | 1.0–2.8× |
| 50,000 | 35,959 | 33,412 | 34,999 | **34,999** | 36,142–87,910 | 1.0–2.5× |
| 100,000 | 70,489 | 71,331 | 73,839 | **71,331** | 80,169–172,403 | 1.1–2.4× |

**The measurement noise, not just the level, was load.** Within-arm spread at
100k collapsed from 2.9× (58,444–172,403) to **1.05×** (70,489–73,839). At
1k–50k the idle spread is ±4–6%. Any §12 comparison that rested on a difference
smaller than ~2.5× was not resolvable and should be read as "no difference".

Retrieval quality was invariant across all nine runs: R@1 78.1 / 75.0 / 81.2 /
75.0 and R@5 100.0% at every size, all 32 gold rows in BM25's top-50. Latency
grows **70× for a 100× larger bank** — sublinear, and consistent with §12's
shape claim once the load is removed.

> **These nine runs were all pre-E1**, taken while the overlap stream still voted
> at weight 1.00. The figures above are a correct record of *that* configuration on
> that date and are kept for that reason — but they are **not** the shipped
> numbers, and Phase E1 moved them. The shipped configuration scores R@1
> **71.9 / 75.0 / 75.0 / 71.9** and R@5 **96.9 / 84.4 / 90.6 / 90.6%** at
> 1k/10k/50k/100k, which is what the committed
> `eval/BENCH_RECALL_CURVE.md` reads. The invariance claim was always scoped to a
> fixed configuration; E1 is what made the configuration move, not a counterexample
> to the invariance.

**The table above is the only record of the idle-box runs, and it is not a
committed artifact.** Those three rounds were not written to `eval/`, so nothing
under version control carries them. The committed
`eval/BENCH_RECALL_CURVE.md` as it now stands was generated at load
**24.64 33.47 31.95** and reads p50 **2,164 / 15,172 / 54,500 / 102,450 µs** at
1k/10k/50k/100k, with R@1 71.9/75.0/75.0/71.9 and R@5
96.9/84.4/90.6/90.6% on its `shipped` rows. That artifact says of itself that "the
absolute microseconds still need an idle box", which is what the table above is
the missing half of.

> **Correction, 2026-09-28.** This paragraph used to read: "`eval/BENCH_RECALL_CURVE.md`
> was regenerated at load 14.23 and reads 1,090 / 7,019 / 38,366 / 79,205 µs. It
> sits inside the idle band and above its median, which is the expected direction
> for a busier box." **None of that describes the committed file.** The artifact in
> the tree is a later generation, from a run at load 24.64/33.47/31.95 with the
> shipped 0.25 overlap weight, and it reads the p50 column quoted above. The
> 14.23 generation and its figures are gone from the repository, so the
> sentence was describing a file that does not exist rather than a stale number
> in one that does.

**This does not reopen §12's conclusions.** Every §12 finding that was structural
— FTS index 434,176 → 262,144 B, the pool's soak-RSS effect, the no-pool control
collapsing at 64 clients, the write-path commit shape — was measured in bytes or
ops and is unaffected. What the load *did* corrupt was the latency layer, and the
honest statement is that the latency layer was under-powered and is now better,
not that any earlier latency conclusion was wrong.

## §14 — The dev set lands: replication, a null result, and R@1 (2026-09-28)

Tree `90c5510`, `loadavg` 55.92 on 24 cores. **No latency or RSS figure in this
section is a measurement** — the box was not quiet, and nothing here needs one.

### 14.1 `overlap: 0.25` replicated on independent data, at a third of the size

`eval/LOCOMO.md`, from `examples/locomo.rs`, on 1,531 LoCoMo queries that never
chose the value (9 of 1,540 excluded, empty `gold_ids`; `gold_answers` is not used
— the harness never generates an answer). One bank per `user_id`, 19–32 documents
each.

| overlap | R@1 | R@5 | R@10 | R@20 | NDCG@10 | MRR | R@pool | R@5 up/down/same | n |
|---|---|---|---|---|---|---|---|---|---|
| 1.00 (unfitted) | 54.8% | 84.5% | 93.3% | 98.0% | 70.7% | 68.0% | 100.0% | 0/0/1531 | 1531 |
| 0.75 | 57.0% | 85.8% | 94.0% | 98.0% | 72.0% | 69.5% | 100.0% | 22/3/1506 | 1531 |
| 0.50 | 59.0% | 86.2% | 93.8% | 98.0% | 72.9% | 70.7% | 100.0% | 39/13/1479 | 1531 |
| 0.25 (shipped) | 60.4% | 86.0% | 94.2% | 98.0% | 73.6% | 71.8% | 100.0% | 57/35/1439 | 1531 |
| 0.00 (stream dropped) | 60.4% | 86.3% | 94.1% | 98.2% | 73.6% | 71.6% | 100.0% | 69/41/1421 | 1531 |

**Direction replicates; magnitude does not.** On LongMemEval the move from 1.00 to
0.25 was worth +4.2pp R@5 and +4.8pp NDCG@10. Here it is worth +1.4pp and +2.9pp.
That is the shape a real-but-modest effect takes after the maximum of 46 noisy
draws, and it is the first evidence that the E1 sweep's headline was inflated.

**The `provisional:` marker on `overlap: 0.25` is discharged — as a replication,
not as an endorsement.** `docs/EVALUATION_HYGIENE.md` §2.2 asked for independent
confirmation; this is it, and it confirms the direction. It does not re-open the
weight for tuning: a weight that wins on LoCoMo is a replication, and picking a
new value off that table is a selection that would have to be counted here.

**Revised out-of-sample estimate.** The clean measurement is the equal-weight
93.0% R@5 on LongMemEval. The independently-measured value of the shipped delta
is +1.4pp, not +4.2pp. So the best current estimate of out-of-sample R@5 is
**≈94.4%**, not 97.2% — which puts memory-wire ≈0.8pp *behind* agentmemory's
committed 95.2% hybrid rather than 2.0pp ahead of it. Both numbers are recorded
and neither replaces the other: 97.2% is what this build measures on these 500
questions, 93.0% is what the unfitted configuration measures, and 94.4% is an
estimate built from a delta measured elsewhere.

### 14.2 The token-overlap stream does not earn its weight

`overlap: 0.00` ties `0.25` on R@1 (60.4% both) and NDCG@10 (73.6% both), edges it
on R@5 by 0.3pp, and loses MRR by 0.2pp — while churning **69 queries up and 41
down**. A tie with that much movement is noise, not signal. The E1 sweep found a
**plateau, not a peak**, and `FusionWeights::overlap` may be a dead parameter.

This is recorded as a null result, and **not acted on**, for a reason the artifact
states itself: LoCoMo banks hold 19–32 documents against LongMemEval's ~50 and
`tests/scale.rs`'s 5,000. A second lexical voter has far more room to break ties
in a large pool than in a 25-document one, so the dev set under-measures exactly
the regime where the stream might still pay. Re-test at pool scale before deleting
it. `0.00` is a diagnostic bound and was never a candidate.

### 14.3 R@1 is measured, and it is the number that matters

`eval/RESULTS.md` now carries R@1 — the gap P0 was opened for.

| slice | R@1 | R@5 | R@20 | n |
|---|---|---|---|---|
| knowledge-update | 94.9% | 100.0% | 100.0% | 78 |
| multi-session | 87.2% | 97.0% | 99.2% | 133 |
| single-session-assistant | 85.7% | 100.0% | 100.0% | 56 |
| **single-session-preference** | **43.3%** | 86.7% | 100.0% | 30 |
| single-session-user | 87.1% | 98.6% | 100.0% | 70 |
| temporal-reasoning | 80.5% | 96.2% | 99.2% | 133 |
| **overall** | **83.8%** | 97.2% | 99.6% | 500 |

Overall R@1 83.8% re-derives `eval/ORACLE_RERANK.md`'s independent 419/500 — two
harnesses, same number. `single-session-preference` is the target: gold in the
pool 100% of the time, ranked first 43.3% of the time. That is an ordering
collapse, not a coverage gap, and it is invisible in every K≥5 column.

### 14.4 The recency stream was unmeasurable on LongMemEval, and why

`memories.created_at` existed, was indexed, and was referenced nowhere in
`src/recall.rs` — which is what made a recency stream look free. It was not
measurable: `examples/longmemeval.rs` passed `created_at: None` and
deserialised neither `haystack_dates` nor `question_date`, so SQLite stamped every
row with the wall clock at insert and all ~50 sessions in a bank landed
microseconds apart in `haystack_session_ids` order. A recency stream over that
ranks by insertion order.

Fixed by indexing sessions at the dataset's own `haystack_dates`
(`2023/05/20 (Sat) 02:21` → `2023-05-20T02:21:00.000Z`, millisecond width to match
what `store.rs` writes, since `expire_before` compares `created_at` as bytes and
assumes a fixed width). **Verified behaviour-neutral: 0 per-question differences
across all 500 rows and all 6 metrics** between the committed table and a fresh
run. `eval/RESULTS.md` was not regenerated, because the only column that moved was
p50 wall-clock and that file says not to pin it.

**The empirical basis for the recency lead does not check out.** It was cited from
agentmemory's reported "f2–f5 at 27% with token recency vs 14% without". A search
of `_audit/agentmemory` — `benchmark/`, `docs/`, every markdown file — did not find
that claim. The `R@1 43.3%` evidence that ordering is broken on
`single-session-preference` stands on its own; the claim that recency is the fix
does not, and is no longer cited as if it were.

### 14.5 First end-to-end answer-quality number — and the assembly bug it exposed

`examples/answer_quality.rs` exists to measure the thing the whole project has
optimised a proxy for. LongMemEval's actual metric is LLM-judged answer accuracy;
every number until this point was `recall_any@K`.

The first attempt at **n=20** gave conditioned 35% / closed-book 10%, then hung: the
process sat blocked with 1.7s of CPU across 28 minutes. Cause identified — the
endpoint it used (`gemini-web2api` on `:8081`) is not slow, it **times out**, and
at 180s per request and 4 calls per question a 25-question run will spend two hours
waiting on nothing. The harness was not at fault; it bounds every request. Re-run
against `hermes-router/small-stack`, which answers: a second trap there is
`max_tokens` — at 8 it returns an empty completion with `finish_reason: 'length'`,
which looks exactly like a broken endpoint.

**Clean run, n=25, seed 42, tree `91b5597`, loadavg 57.63 → 48.67, 286.5s over
100 LLM calls, 346,517 prompt tokens:**

| arm | accuracy | correct | scored | unscored |
|---|---|---|---|---|
| retrieval-conditioned | **40.0%** | 10 | 25 | 0 |
| closed-book control | **8.3%** | 2 | 24 | 1 |
| **delta** | **+31.7pp** | | | |

**The +31.7pp is the load-bearing result of this section: memory is doing real
work, and the feared "retrieval is at parity with no memory at all" did not
happen.** The 40.0% is not a memory-system quality score, and must not be quoted as
one — see below and `eval/ANSWER_QUALITY.md`, which says so at length.

**The 40.0% is floored by the default recall budget, and that is a product finding
rather than a harness artifact.** The harness uses `DEFAULT_RECALL_BUDGET` = 2,000
tokens. The median LongMemEval session is **2,543 tokens** (n=2,913 sessions: p10
814, median 2,561, p90 4,223, max 10,721 at 4 chars/token). **A 2,000-token budget
does not hold one median session.** The budget trim truncates the top hit to the cap
and skips every lower hit that does not fit, so the answerer received a partial
first session and essentially nothing else — while gold at rank 2–5 was
structurally unreachable.

The run's own disagreement table, in the committed `eval/ANSWER_QUALITY.md`, shows
exactly that, and it is the most important number in this section:

| on this slice | count | share of n=25 |
|---|---|---|
| gold session present in the **served context** | 23 | 92.0% |
| … answer judged correct | 10 | 40.0% |
| … answer judged **wrong despite gold being served** | 13 | **52.0%** |
| gold absent, answer correct anyway | 0 | 0.0% |

Per type: `single-session-assistant` 100% (4/4), `single-session-user` 100% (3/3),
`knowledge-update` 50% (6/6) — but `multi-session` **0%** (5/5 gold served),
`temporal-reasoning` **0%** (5/5 gold served), and `single-session-preference` 0/2
with gold **not in context at all** despite that slice's R@5 being 86.7%.

So the loop loses the answer in three distinguishable places: retrieval sometimes
misses (4%), the budget then discards what retrieval found, and the answerer fails
on what survived. **The middle one is ours and is fixable without touching the
ranking.** The 2,000-token default is tuned for short atomic memories
("auth uses jose"); against session-scale memories it silently under-serves, and
no ranking work in `eval/RESULTS.md` can show that, because `recall_any@K` counts
the gold row before the budget touches it.

A budget sweep (2,000 / 20,000 / 50,000 on the same 25 questions) is the direct
test; it was started, abandoned, and replaced with a deterministic measurement in
§14.9.

### 14.6 `eval/CODING_LIFE.md` is stale against its generator — do not regenerate

Found while auditing, and now written into `eval/README.md`.

The committed artifact declares 10 columns
(`configuration | BM25 | overlap | coverage | idf | P@k | R@k | Hit rate | p50 | n`)
and carries 12 rows. `examples/coding_life.rs:218` writes 8 columns (no `coverage`,
no `idf`) from the 4-entry grid at lines 154–157. A re-run would **silently delete
8 rows and 2 columns** — the 5 `idf overlap=*` rows and 3 `shipped + coverage=*`
rows that are the evidence for the E3/E4 removals.

This is the same hazard `README.md` already documents for `SWEEP_FUSION.md`, and
that file was not covered by the warning. The set of such artifacts is now
enumerated in `eval/README.md`.

### 14.7 Gate, on my own run rather than a subagent's word

`cargo test --locked` — **258 passed / 0 failed** (158 lib + 94 bin + 2 + 2 + 1 + 1;
baseline was 237, +21 from the mechanism tests).
`cargo clippy --all-targets --all-features --locked -- -D warnings` — clean, exit 0.
`cargo doc --no-deps --all-features --locked` — 0 warnings. (A subagent reported 3
transient warnings in `src/recall.rs`; that was mid-write state, not a regression.)

### 14.8 Selection count, unchanged

No parameter was selected in this section. The four new mechanisms ship with every
weight at an inert default and each is proved inert by a mutation check. LoCoMo
measured; it did not choose. The count of test-set consultations is unchanged from
`docs/EVALUATION_HYGIENE.md` §2.1.

The `--budget` sweep in §14.9 is the one thing in this section that could be
mistaken for a selection. It is not: it varies one *harness input* to explain an
observed failure, on 25 questions, and the value it points at is the same for
every consumer regardless of what the answer loop scores — the median session does
not fit in 2,000 tokens. Decided on that arithmetic, not on a metric.

### 14.9 The budget finding, measured without an LLM

The LLM sweep was the wrong instrument and was killed. At 20,000-token budgets
each of the 100 calls carries a 20k-token prompt through a local free-tier
gateway, and the harness caps every request at 180s — so it would have spent hours
and plausibly produced nothing but timeout rows. The mechanism does not need a
model; it is arithmetic over the corpus, and that arithmetic does not depend on
which judge produced the 40.0%.

Session sizes in `longmemeval_s_cleaned.json`, at the store's own 4-chars-per-token
rule, over all **23,867** haystack sessions in the 500 questions:

| percentile | p10 | p25 | median | p75 | p90 | p99 | max |
|---|---|---|---|---|---|---|---|
| tokens | 811 | 1,498 | **2,626** | 3,640 | 4,252 | 5,181 | 19,534 |

What fits whole in a budget of each size:

| budget | sessions that fit whole | median-size sessions that fit |
|---|---|---|
| **2,000** (the shipped default) | **35.6%** | **0** |
| 4,000 | 84.8% | 1 |
| 8,000 | 100.0% | 3 |
| 20,000 | 100.0% | 7 |

**The shipped default budget does not hold one median session, and 64.4% of
sessions are truncated by it.** This is not a harness artefact and it is not about
this benchmark: `DEFAULT_RECALL_BUDGET` = 2,000 is a product default, correct for
the short atomic memories the README's quick start uses ("auth uses jose", tens of
tokens) and silently wrong for session-scale memories, where it truncates the top
hit at the cap and skips every lower hit that does not fit. A consumer storing
conversations gets an answer loop starved of its own second-best memory.

The right follow-up is a budget-sweep *regression*, not another LLM run: assert
that the served set holds the gold row for a slice whose R@K is high, at a budget
that admits the corpus's median session. That is a `tests/` assertion, costs no
tokens, and would have caught this.

**The two n=25 runs are bit-identical.** Committed at `eval/ANSWER_QUALITY.md`
(tree `45ac189`); the earlier run at tree `91b5597` wrote to `$TMPDIR` and is
recorded in §14.5. They agree on every number —
40.0% / 8.3% / +31.7pp, 346,517 prompt tokens, the same 2 row errors, and the same
per-question verdicts — at temperature 0. The 40.0% is reproducible on this slice;
the open questions are the slice size (n=25) and the judge, neither of which a
repeat run narrows. Wall clock differed sharply between the two (286.5s vs 21.1s)
on an identical 100-call workload, which is a caution against reading anything into
per-call timing from that gateway.

---

# §15 — closeout inventory, and the doc claims that were false (2026-09-29)

Read-only audit of the tree at `edd5acb` plus a large uncommitted wave, plus
corrections to the doc claims it falsified. **No measurement in this section is a
measurement** — nothing was built or run. Every number below is a byte count, a
row count, a version string or a file size read off the tree.

## 15.1 `fastembed` / the `embed` feature — the removal claims are false, and were

`§8`, `§12.1` #4, `§12.8`, `README.md`, `docs/BENCHMARK.md` §5 and
`docs/VERSIONS.md` §3 all recorded, as fact, that the `fastembed` dependency and
its ONNX runtime were *removed, not deferred*, and cited the lockfile as proof:
"no `embed` feature and no `fastembed`, `ort` or `tokenizers` entry in
`Cargo.lock`" (`README.md`), "zero matches for all three names … The `embed` cargo
feature is gone from `Cargo.toml`" (`docs/VERSIONS.md` §3), "`Cargo.lock` has no
`fastembed`, `ort` or `tokenizers` entry" (`docs/BENCHMARK.md` §5).

**All three were true at the `v0.3.0` cut and are false of the tree now.**
Re-verified immediately before correcting, 2026-09-29:

| Claim | Tree state |
|---|---|
| "`embed` feature is gone" | `Cargo.toml:57` — `embed = [\"dep:fastembed\"]` |
| "`fastembed` is not a dependency" | `Cargo.toml:44` — `fastembed = { version = \"7.1\", optional = true, default-features = false, features = [\"ort-download-binaries-rustls-tls\"] }` |
| "no `fastembed`/`ort`/`tokenizers` in `Cargo.lock`" | all four present — `fastembed` (553), `ort` (1331), `ort-sys` (1344), `tokenizers` (2159), plus `ndarray` (1236) |

The arm behind the feature is not a stub: `src/vector.rs` (45,697 B) is a
retain-time dense arm with an embedder, a `memory_vectors` column and a
query-path branch, and `models/` carries 6 files / **23 MB** of vendored int8
MiniLM weights plus a `PROVENANCE.md`. `src/main.rs` grows a ninth CLI
subcommand, `embed <text>`, behind `#[cfg(feature = \"embed\")]`.

**What did *not* move, and why the correction is narrower than it looks.**
`default = []`, and nothing outside the `embed` feature references `fastembed`, so
a default build activates none of it. Every footprint figure this file and the
README publish — 8,836,032 B binary, 10,716–11,080 kB idle RSS, 3,022,848 B 10k
store, and the rest — remains a **default-build** figure and is unaffected. The *decision* to decline vector retrieval also stands:
`FusionWeights::vector` ships at `0.0` in every build, so no ranking and no HTTP
request reaches the stream.

**Corrected in place** (these files are not historical records): `README.md`
(×2), `docs/BENCHMARK.md` §5, `docs/VERSIONS.md` §3, `docs/BENCHMARK_SCALE.md`.
**Deliberately left as written:** §8, §12.1 #4 and §12.8 above. They are the
record of what was true at the `v0.3.0` cut, and `AGENTS.md` §2 keeps a
deliberate dated record. This section is the correction, appended rather than
back-edited.

## 15.2 The "the tree is ahead of the published release" banner is retired, and it is true again

The top-of-file banner (and the copy in `docs/VERSIONS.md` §0, and §12.0 below)
retires the "the tree on `main` is substantially ahead of the published `v0.2.0`
tag" framing on the grounds that `v0.3.0` is published and `Cargo.toml` says
`0.3.0`, "so the version string describes the tree as well as the release." That
grounding no longer holds. `v0.3.0` is tagged at `3e902ff`; `HEAD` is `edd5acb`,
which is **19 commits past the tag**, on top of the uncommitted wave in §15.3.
`Cargo.toml` still says `0.3.0`, so the version string no longer describes the
tree.

The §12 sections are left alone — they are correctly scoped to the release. This
paragraph restores the pointer.

## 15.3 The uncommitted wave

`git status --porcelain` at `edd5acb`: **9 modified tracked files, 8 untracked
paths.** `git diff --stat HEAD` totals **2,775 insertions / 347 deletions** across
9 files.

| | |
|---|---|
| modified | `Cargo.lock` (+714), `Cargo.toml` (+20), `src/api.rs` (+478), `src/recall.rs` (+533), `src/store.rs` (+900), `src/embed.rs` (+95), `src/main.rs` (+26), `src/lib.rs` (+6), `examples/locomo.rs` (−350 net, mostly deletions) |
| untracked, source | `src/vector.rs` (45,697 B), `examples/select_fusion.rs` (118,999 B), `eval/locomo_dev.rs` (22,139 B) |
| untracked, data | `models/` — 6 files, **23 MB** |
| untracked, artifacts | `eval/SELECTION.md` (36,059 B), `eval/SELECTION_VECTOR_AXIS_FIXED.md` (35,926 B), `eval/results_selection.json` (1,543,396 B), `eval/results_selection_vector_axis_fixed.json` (423,078 B) |

`Cargo.lock` grew by 714 lines — the fastembed/ort/tokenizers/ndarray subtree.
None of the four `eval/SELECTION*` or `results_selection*` paths is tracked, and
`.gitignore` does not cover them, so they are all staged-for-nothing and at risk.
`models/` at 23 MB is a poor commit candidate for a repository whose headline is
an 8.4 MB binary; `.gitignore` does not cover it either.

## 15.4 `eval/SELECTION.md` is not a regeneration hazard, and `eval/README.md` is wrong about its own list

`eval/README.md`'s "Artifacts that must NOT be regenerated" section states the
list "is the complete set" and names two artifacts. **It is neither complete nor
accurate for the new work, and the premise of the section does not cover what is
actually in the tree.**

`eval/SELECTION.md` (36,059 B, untracked) does **not** have the `SWEEP_FUSION.md` /
`CODING_LIFE.md` hazard. Those two lose evidence: a re-run drops 8 of 12 rows and 2
of 10 columns because the arms were removed from the generator. `SELECTION.md`'s
axis table declares four pass-2 axes — `overlap`, `k`, `bm25_magnitude`,
`agreement` — while `examples/select_fusion.rs:178` now defines a fifth,
`const VECTOR: &[f64] = &[0.00, 0.10, 0.25, 0.50, 0.75, 1.00, 1.50]`. A re-run
would **add** a vector axis, not delete rows. The failure mode is the opposite
one, and it is not a hazard: it is a stale artifact.

Two further facts, neither determinable from a re-run:

- `eval/SELECTION_VECTOR_AXIS_FIXED.md` is **newer** (02:08 vs 21:43) and carries
  a section the older file does not, explaining that the original vector axis
  would have read as a null **for the wrong reason** — the dev corpus ingests via
  `store.put`, which writes no vector, and `vector::vector_stream` returns an
  empty stream for a vectorless bank by design. The fix embeds all 272 documents
  before the sweep and aborts rather than publishing a grid if the counts
  disagree. So `SELECTION.md` was produced by a harness that did **not** have that
  guard, and `SELECTION_VECTOR_AXIS_FIXED.md` supersedes it for the vector axis.
- Both artifacts carry the same **commit-under-test `edd5acb`**, and both disclose
  in their own provenance block that 14 and 15 paths respectively were uncommitted
  at run time, so neither is attributable to any commit. Neither is a committed
  artifact at all, so `AGENTS.md` §2's rule about not hand-editing them does not
  apply — the honest disposition is to regenerate with `--out-md` named, or to
  leave both untracked and unclaimed.

`eval/README.md` also never mentions `select_fusion.rs` at all, and its
do-not-regenerate list predates both artifacts. It should name the new harness in
its harness inventory and correct "the complete set" — **not** by adding
`SELECTION.md` (which would be the wrong warning) but by saying the new grid
artifacts are superseded-by-regeneration rather than preserved-because-lost.

## 15.5 The consultation count is not recorded anywhere

`docs/EVALUATION_HYGIENE.md` §3.3 is the **counting rule**, not a count. It says
"Every selection made on the test set is logged in `docs/CONSISTENCY.md` with the
date, the parameter, the search space size, and the delta. The count is the
project's overfitting budget and it is meant to be visible and finite."

`AGENTS.md` §1 says `docs/CONSISTENCY.md` records the count. It does not. §14.8 —
the section that exists to address exactly this — says "The count of test-set
consultations is unchanged from `docs/EVALUATION_HYGIENE.md` §2.1", and §2.1 is a
prose audit of **one** confirmed violation, not a tally. So the budget is
described as visible and finite in two governing documents and is stated as a
number in none of them.

**The count is determinable by hand and is 1.** The only parameter ever selected
on the test set is `overlap: 0.25` (E1, 46 configurations on the 500 questions).
§14.2's `overlap: 0.00` is a diagnostic bound, not a candidate. The `--budget`
sweep in §14.9 varied a harness input, not a shipped value, and §14.8 already
rules it a non-selection on stated grounds. §14.4's recency fix was verified
behaviour-neutral at 0 per-question differences. The k-axis in the new
`select_fusion.rs` grid is the live risk: `docs/EVALUATION_HYGIENE.md` §2.6 records
`k = 60` as borrowed-and-never-fitted, and a grid that scores six `k` values on
the dev set is fine, but the moment a `k` is chosen that is a second selection and
the count becomes 2.

Left as a gap rather than written in, because this section is the wrong place to
open a tally: §3.3 asks for per-selection entries (date, parameter, search-space
size, delta) and the audit of 2026-09-28 recorded the E1 sweep in prose without
them. Adding the number without the log it counts would make the budget look
tighter than the record supports.

## 15.6 The `provisional:` marker — promoted in the docs, still live in a generated artifact

`§14.1` already decided it: the marker on `overlap: 0.25` "is discharged — as a
replication, not as an endorsement", on the strength of the LoCoMo result
(+1.4pp R@5, +2.9pp NDCG@10 over 1,531 queries that never chose it). That
decision had not been propagated to the documents that still assert the opposite.

**Promoted** in `docs/EVALUATION_HYGIENE.md` §2.1, §2.2 and §3.2, which claimed
"The shipped value is provisional", described independent confirmation as
outstanding, and described the harness as unbuilt work. The rule that governs the
promotion is `AGENTS.md` §1 — a fitted value carries a `provisional:` marker
"until an independent set confirms it" — and an independent set has confirmed it.
Promotion retires the **marker only**: §2.1 now states the measured
out-of-sample delta (+1.4pp R@5 / +2.9pp NDCG@10) and the ≈94.4% best-estimate
alongside the historical [0, +4.2pp] bound, so the +4.2pp cannot be quoted
detached from its correction.

**Not promoted, and this is a real remaining inconsistency.** The marker's primary
carrier is generated. `eval/RESULTS.md:3` still opens with the `provisional:`
paragraph, and that text is emitted by
`examples/bench_common::fitted_weight_note` (`examples/bench_common/mod.rs:278`),
which hard-codes "**fitted, not earned** … do not quote the difference from an
unfitted configuration as earned". `AGENTS.md` §2 forbids hand-editing a generated
artifact — "Fix the generator" — and the generator is under `examples/`, which
this change does not own and did not touch. So a reader of `eval/RESULTS.md` still
meets the discharged marker stated at full volume.

**This is the one doc fix in this pass that cannot be completed from here.** It
needs `fitted_weight_note` to either re-word to "replicated on independent data,
magnitude not earned" or to take the promotion as a parameter, and then
`eval/RESULTS.md` regenerated. Until then the honest state is: the decision is
recorded in §14.1 and in `docs/EVALUATION_HYGIENE.md`, and one generated artifact
has not caught up.

## 15.7 Test counts — a null result, and the reason it is one

Three documents carry **237**: the top banner (describing §12.9's gate),
`docs/BENCHMARK.md:114`, and `docs/NEXT_ITERATION.md:7`. §14.7 records a later,
larger gate: **258 passed / 0 failed** (158 lib + 94 bin + 2 backup + 2 e2e + 1
scale + 1 doc-test), "baseline was 237, +21 from the mechanism tests".

**None of the three 237s is stale, and none was changed.** `docs/BENCHMARK.md` §5
is headed "Current matrix — memory-wire 0.3.0 tree" and its rows are the
`v0.3.0` release figures (8,836,032 B binary included). §14.7's 258 was measured
*after* the tag, at a later commit. Moving the 0.3.0 matrix to 258 would make a
table headed "Status at 0.3.0" describe a tree that `v0.3.0` does not contain —
the same error §12.8 fixed in the other direction when it moved 217 → 237. The
counts are consistent once their scopes are read; they only look like a conflict
side by side.

**The count for the tree as it stands is not determinable without a build**, and
nothing here was built. The uncommitted wave adds `src/vector.rs` and ~2,000 lines
across `src/{api,recall,store}.rs`, so the count has almost certainly moved again
past 258 in both directions. **Needs a `cargo test --locked` on the working tree
before any release claim quotes a count.**

## 15.8 Retracted and load-confounded numbers — nothing re-quotes them

Checked every occurrence of the two figures this file records as retracted or
load-confounded: the pre-correction README "recall p50 6 ms / p95 10 ms"
(`§12.8`), the 22,116 KB under-load RSS and the 1311 µs coding-life p50 (§6, §9),
and README's former "p50 1.2ms" (§10. All ten hits are either inside this file's
own append-only record, where a retracted number belongs as history, or in
`README.md:201`, which quotes the 6 ms / 10 ms pair **in order to say it is not
re-pinned** and to point at the store's own committed recall figures instead. No
document re-publishes a retracted number as a current claim. Nothing to fix.

## 15.9 Deferred decisions — the register, as of 2026-09-29

Five, of which two are the ones previously known and three were not recorded in
one place before:

1. **A bad `update_mode` string answers `400 invalid content`.** §7.1. The frozen
   error table has no field-specific message, so `update_mode: "upsert"` rides the
   content error even though the content was fine. Kept because adding a
   field-specific code is a contract change, not a doc fix. Deferred at least
   twice — recorded in §7.1 and carried in the README's error contract.
2. **`trim_to_budget`'s signature is frozen**, so the duplicate `contents` map
   cannot collapse to one. §7.2. Eliminating the map means changing
   `pub fn … contents: &HashMap<&str, &str>`, and the overlap scorer was already
   made buffer-reusing around it. The map is the last remaining allocation and
   removing it needs the unfreeze.
3. **`install/get-memory-wire.sh:56-57` prints the default data directory** in its
   uninstall message, not the `--db` path the user passed. Recorded in §4.5, still
   open in §10, and never re-examined since — `install/` has been outside every
   phase's write scope across four of them.
4. **The E1 open contradiction**, `docs/NEXT_ITERATION.md:127`: the claim that the
   two streams already agree on their ordering "cannot be true, and the sweep
   artifact proves it two ways". The data needed to settle it was never collected.
   `docs/PERFORMANCE_PLAN.md` P1 is the phase that settles it, and every fusion
   decision rests on it.
5. **The vector arm's product trade**, `docs/EXCEED_PLAN.md:218`: a model download
   on first use breaks the "one static binary, offline" property. The plan records
   it as "a real product trade and the user's call, not mine." The uncommitted
   wave has now taken that decision unilaterally in one direction — vendored and
   offline, ~23 MB of weights in-tree — without the trade being recorded anywhere
   as answered.

**Not deferred, and worth saying so:** the `overlap: 0.00` null result (§14.2) and
the `detail=none` latency claim that could not exist (§12.5) are recorded results,
not open questions. `§12.5` is a negative finding that stands, and re-proposing a
latency win for `detail=none` would be re-litigating a rejected lever under
`AGENTS.md` §4.

---

# §16 — the `embed` build's `libstdc++.so.6`, and what it took to remove it (2026-09-29)

§15.1 corrected the *bookkeeping* about the `embed` feature being present. This
section is the part that could only be answered by building: **what the feature
does to the shipped artifact's shared-library dependencies, and what a plain
`cargo build --release --features embed` now costs.**

Every number here is a byte count, an ELF `DT_NEEDED` entry, a test count or a
verbatim command. **No latency and no RSS is quoted anywhere in this section**,
so `AGENTS.md` §3 does not apply to any of it; the box was at `loadavg` 21.29 on
24 cores throughout and that is recorded only so nobody assumes the number means
anything it does not.

## 16.0 The toolchain this was measured on, because two of the findings are toolchain-specific

`rustc 1.98.0` (`88d9e12ae`, 2026-08-18), `cargo 1.98.0`, LLVM 22.1.8, host
`x86_64-unknown-linux-gnu`, **gcc 16.2.1**. rustc links through
`rust-lld` via rustup's `gcc-ld` wrapper with `-fuse-ld=lld` and `-nodefaultlibs`;
the release profile is `lto = true`, `codegen-units = 1`. `bubblewrap 0.12.0` for
the minimal-root harness. The glibc static caveats named in `16.4` are
toolchain-independent; the `-static-libstdc++` no-op in `16.2` is a consequence
of the LLD/`gcc-ld` path and would not reproduce on a toolchain that still uses
GNU `ld` as the default linker.

## 16.1 The regression, reproduced before anything was changed

| Configuration | Size (B) | `readelf -d` `NEEDED` | minimal-root |
|---|---|---|---|
| default, no features | **8,874,144** | `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` — **3** | **passes** |
| `--features embed` | **62,632,504** | `libstdc++.so.6`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`, `ld-linux-x86-64.so.2` — **5** | **fails** |

The failing run, verbatim:

```text
$ memory-wire --version          # inside the minimal root
/memory-wire: error while loading shared libraries: libstdc++.so.6: cannot open shared object file: No such file or directory
exit 127
```

**The mechanism, read out of the dependency's own source rather than guessed.**
`ort-sys 2.0.0-rc.13` fetches a prebuilt *static* `libonnxruntime.a` and emits
`cargo:rustc-link-lib=static=onnxruntime`, so the ONNX runtime itself needs no
`.so`. But `build/static_link/mod.rs:21-34` also emits
`cargo:rustc-link-lib=stdc++`, and that resolves to the **shared**
`libstdc++.so.6`. The captured link line shows the two regions:

```text
[3]  -Wl,-Bstatic
[4]  …/libonig_sys-….rlib
[5]  …/libort_sys-….rlib          <- carries libonnxruntime.a
[6]  …/libsqlite3_sys-….rlib
[7]  …/libcompiler_builtins-….rlib
[8]  -Wl,-Bdynamic
[9]  -lstdc++                      <- shared; becomes a DT_NEEDED
[10] -lgcc_s … -lc
```

so ONNX Runtime's C++ symbols are satisfied *by the shared library*, which is
precisely what puts a C++ runtime on a Rust binary's load list.

## 16.2 Two options that do not work, kept here so they are not re-proposed

**`-static-libstdc++` is a no-op, and the previous attempt's own figure was
wrong.** Built with `RUSTFLAGS="-C link-arg=-static-libstdc++"`:

| | Size (B) | `NEEDED` |
|---|---|---|
| `--features embed` | 62,632,504 | 5, `libstdc++.so.6` first |
| the same build + `-static-libstdc++` | **62,632,504** | **identical, 5** |

**0 bytes, not the +128 B previously recorded.** The conclusion ("a driver flag
cannot override an explicit `rustc-link-lib`") reproduces; the magnitude does
not, so the +128 B figure is wrong and is not carried forward. The reason is more
specific than "a driver flag cannot override": rustc links through
`-B …/bin/gcc-ld -fuse-ld=lld`, and that wrapper forwards the library list to
LLLD without expanding gcc's link specs, so `-static-libstdc++` is parsed and
then ignored. `-C link-arg` position is not the issue — the flag never reaches a
linker that would act on it.

**`ORT_CXX_STDLIB=static` is not the value that suppresses anything.** From
`ort-sys`'s own code, `static_link_prerequisites` does:

```rust
if let Some(stdlib) = vars::get_any(vars::CXX_STDLIB) {
    if stdlib.is_empty() { None } else { Some(stdlib) }
}
```

so the value is used **verbatim** as a library name. `ORT_CXX_STDLIB=static`
would emit `cargo:rustc-link-lib=static` and ask the linker for `libstatic`.
The only value that suppresses the directive is the **empty string**, and it
suppresses it completely — which is also why it is not the answer here, because
it removes the C++ runtime without replacing it. Verified rather than reasoned:
replaying the captured link line with `-lstdc++` deleted and nothing put in its
place **fails to link**, with `undefined symbol: std::__throw_out_of_range_fmt(…)`
among a cascade the linker declined to finish ("too many errors emitted,
stopping now").

## 16.3 What actually works: a static `libstdc++.a`, in position

Two link-line shapes were measured by replaying the captured `cc` invocation
against a snapshot of its own inputs, so each variant is the real link and not a
reconstruction. Both leave `-lstdc++` exactly where rustc put it:

| Variant | Size (B) | `NEEDED` | minimal-root |
|---|---|---|---|
| baseline | 62,632,504 | 5 | fails |
| static `libstdc++.a` **replacing** `-lstdc++` at its own position | 63,748,384 | 4 | **passes** |
| static `libstdc++.a` **inside the `-Bstatic` group**, `-lstdc++` left in place | **65,006,360** | **4** | **passes** |

The second shape is the one shipped, and the reason is that it needs no
cooperation from ort-sys at all. rustc already links with `-Wl,--as-needed`, so
if every C++ symbol ONNX Runtime needs is satisfied *before* the shared
`libstdc++.so.6` is reached, the linker declines to record a `DT_NEEDED` for it.
The same measurement, twice, on a real build and on a replayed link, gave
65,006,360 and 65,007,536 — the 1,176 B difference is link-layout slack between
two different `rcgu.o` sets, not a different result.

**`libsupc++.a` is deliberately not linked.** With and without it the binary is
byte-identical: modern `libstdc++.a` already contains the C++ ABI objects. The
only symbol-level claim worth making is a negative one that survives a partial
scan: `libonnxruntime.a` does reference `dlopen`, `dlsym`, `dlclose`, `dladdr`
and `dlerror`, which matters for `16.4` and nowhere else.

## 16.4 `crt-static` works, and is still the wrong answer for this repository

| Form | Result |
|---|---|
| `RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --features embed` | **does not build**: `error: cannot produce proc-macro for async-trait v0.1.92 as the target x86_64-unknown-linux-gnu does not support these crate types` |
| the same **plus `--target x86_64-unknown-linux-gnu`** | **65,214,520 B, zero `NEEDED`**, static-PIE, minimal-root passes, `memory-wire embed` returns a real 384-d vector inside the sandbox |

So the glibc-static caveats were checked rather than assumed, and they do not bite
here. `libonnxruntime.a` links into a static-PIE with no relocation errors
(it is built `-fPIC`, and the bundle is the same object set the `.so` is built
from). `dlopen`/`dlsym`/`dlclose`/`dladdr` *are* referenced by the ONNX bundle
(they are in the 1,030), so under static glibc they are the stub
implementations that fail gracefully rather than load anything; the CPU execution
provider is compiled in rather than loaded, which the `embed` subcommand
returning a correct vector inside the sandbox is direct evidence of. NSS is not
reached: nothing in this crate resolves a user or a hostname.

**It is still rejected**, for a reason that has nothing to do with glibc: cargo
has no per-feature `rustflags`, so `-C target-feature=+crt-static` lands on the
default build too and turns a 3-`NEEDED` dynamic binary into a 0-`NEEDED` static
one. That is a different artifact, not a fix to this one, and it needs a user-set
environment variable and an explicit `--target`. Recorded as working, rejected
for scope.

## 16.5 The shipped fix: `build.rs`, and what it does and does not touch

`build.rs` (new, 111 lines) resolves the C++ runtime with
`cc -print-file-name=libstdc++.a` and emits
`cargo:rustc-link-search=native=<dir>` + `cargo:rustc-link-lib=static=stdc++`,
**gated on `#[cfg(feature = "embed")]` and on a `*-linux-gnu` target**. A plain
`cargo build --release --features embed` needs **no environment variable, no
`RUSTFLAGS`, and no `.cargo/config.toml`**. If the runtime cannot be located it
emits one `cargo:warning` and leaves the toolchain default in place rather than
breaking a build that used to work.

rustc places the archive in the `-Wl,-Bstatic` group ahead of the shared
`-lstdc++`, which is the position `16.3` measured. Confirmed in the link line of
the real build — the group grew from four entries to six:

```text
[2]  -Wl,--as-needed
[3]  -Wl,-Bstatic
[4]  …/libmemory_wire-….rlib      <- carries the bundled libstdc++.a
[5]  …/libonig_sys-….rlib
[6]  …/libort_sys-….rlib          <- carries libonnxruntime.a
[7]  …/liblibsqlite3_sys-….rlib
[8]  …/libcompiler_builtins-….rlib
[9]  -Wl,-Bdynamic
[10] -lstdc++                      <- reached with nothing left undefined; --as-needed declines it
```

**The default build is not degraded, and the claim is measured rather than
asserted.** Building the same tree with `build.rs` moved aside reproduces the
pre-`build.rs` binary **byte for byte** (`cmp` clean, 8,874,144 B), so the
toolchain here is deterministic and the comparison is meaningful. With
`build.rs` present the default binary is **8,874,128 B** — 16 B *smaller* — and
the only section whose size changes is **`.strtab`, by −12 B**; the remaining 4 B
are the ELF header and build-id. `.text`, `.rodata` and `.data.rel.ro` are
byte-for-byte the same size. A build script changes the crate's `-C metadata`
hash, which changes mangled symbol names, which shortens the string table. **No
instruction changed.** The `DT_NEEDED` list is still exactly three.

## 16.6 The minimal-root test, both configurations, and proof the C++ runtime is real

The root contains `ld-linux-x86-64.so.2`, `libc.so.6`, `libm.so.6` and
`libgcc_s.so.1` and nothing else. No `libstdc++.so.6` is present, and it was
deliberately left out rather than included to make the test pass.

| Configuration | Size (B) | `NEEDED` | `memory-wire --version` in the root |
|---|---|---|---|
| **default** | **8,874,128** | `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` — **3** | `memory-wire 0.3.0`, exit 0 |
| **`--features embed`** | **65,007,536** | `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`, `ld-linux-x86-64.so.2` — **4** | `memory-wire 0.3.0`, exit 0 |

**A passing `--version` is not evidence the C++ runtime works**, so it was
exercised, in the sandbox, on the shipped artifact:

```text
$ memory-wire embed "auth uses jose middleware and rotating keys"
[-0.030153006,-0.022352213,-0.047021147,-0.0957627,0.03199739,0.012406587,…]
$ memory-wire embed "the rate limiter is a token bucket"
[-0.093209974,0.0070842616,-0.010345894,-0.04167332,0.06556005,-0.03236901,…]
```

384 floats each, and different — that is real ONNX Runtime inference from the
23 MB vendored int8 MiniLM, in a root with no C++ shared library. Separately, the
six `vector::tests` that load the model (`the_embedder_returns_384_dimensions`,
`the_embedder_separates_a_paraphrase_from_an_unrelated_pair`,
`the_stored_vector_is_the_embedding_of_the_redacted_text`,
`the_vendored_model_is_the_file_the_provenance_records`,
`the_vendored_tokenizer_is_the_fast_tokenizers_serialisation`,
`the_default_weight_never_embeds_anything`) were run **inside the same sandbox**
and all six pass. A full `memory_retain` → `memory_recall` MCP round trip on the
same binary, same root, also passes, so the non-C++ paths are unaffected.

**One difference is not fixed and is not claimed to be:** the embed build
carries a fourth `DT_NEEDED` entry, `ld-linux-x86-64.so.2`, that the default
build does not. It is present in the *unfixed* embed build too, so it comes from
the dependency graph rather than from the C++ runtime, and the minimal root
carries the loader, so it costs nothing. Its origin was not chased further; the
default build's three-entry list is unchanged, which is the property that
matters.

## 16.7 Gates, verbatim, on this tree

| Gate | Result |
|---|---|
| `cargo test --locked` | **288 passed, 0 failed** — 188 lib + 94 bin + 2 backup + 2 e2e + 1 scale + 1 doc-test |
| `cargo test --release --locked --features embed --lib` | **203 passed, 0 failed** — the 15 extra are `vector::tests` |
| `cargo clippy --all-targets --all-features --locked -- -D warnings` | clean, exit 0 |
| `cargo doc --no-deps --all-features --locked` | 0 warnings, exit 0 |
| `cargo build --release --locked` | ok, 8,874,128 B, 3 `NEEDED` |
| `cargo build --release --locked --features embed` | ok, 65,007,536 B, 4 `NEEDED` |
| minimal-root, both configurations | both exit 0, `memory-wire 0.3.0` |

**288 is not comparable to any count earlier in this file.** §15.7 already
recorded that the uncommitted wave moves the count and that "the count for the
tree as this stands is not determinable without a build". 288 is that build,
on the tree as it stood at 2026-09-29 03:0x, with `src/vector.rs` and the
`src/{api,recall,store,main,lib,embed}.rs` wave present. §12.9's 237 and §14.7's
258 describe different trees at different commits and stay as they are.

## 16.8 Feature disposition: **keep-and-working**

The decision the user took is that **the deployment ships the lexical arm only**.
That is a statement about the deployment, and it was already true before this
section: `default = []`, `install/get-memory-wire.sh` downloads a release
tarball rather than building, and nothing in the release path passes
`--features embed`. What changed is that "opt-in, and starts on a minimal root
like the default build does" is now a **measured, tested** property rather than a
hope.

Kept, because it is real work that is now correct:

- `src/vector.rs` (45,697 B) with a test that runs the vendored model, a
  `memory_vectors` column, a retain-time arm and a query-path branch.
- 23 MB of vendored int8 MiniLM with a provenance table and a SHA-256 test that
  re-derives the digest, satisfying the Apache-2.0 §4 obligation in source.
- 15 unit tests that exercise ONNX Runtime end to end, six of which pass inside
  a root with no C++ shared library.
- A `memory-wire embed <text>` subcommand that makes the weights reachable from
  the shipped executable rather than stripped by LTO.

A working fix existed. Descoping would have discarded correct, tested work and
the measurement record that justifies keeping it, and the brief's own condition
for descoping — no option works — was not met.

**The vector arm still ships inert.** `FusionWeights::vector` is `0.0` in every
build, so no ranking and no request reaches the stream. Nothing in this section
changes that, and nothing here is evidence for any fusion configuration.

## 16.9 Left for a human

1. **The `ld-linux-x86-64.so.2` fourth `NEEDED`** (`16.6`) is untraced. Harmless
   on the minimal root, but "three dependencies" and "four dependencies" are
   different sentences and the second one now applies to the embed build.
2. **Cross-compiling the `embed` feature.** `build.rs` asks `$CC` (default `cc`)
   for the static runtime, which is right when the target is the host and wrong
   when it is not. `CC=aarch64-linux-gnu-gcc` is the fix and is not wired up or
   tested, because the release pipeline builds each architecture on its own
   runner and never crosses. Worth a line in the release docs if that changes.
3. **`ORT_CXX_STDLIB=` remains unset**, deliberately: the shipped fix does not
   need it (`16.3`), and setting it globally in `.cargo/config.toml` would break
   a macOS embed build, where `libc++` is the right answer. If a future change
   wants the shared library *kept* on Linux, that is the knob and it is one line.
4. **The six "static binary" / "no runtime" assertions** elsewhere in the docs
   (`README.md:3`, `README.md:116`, `docs/RERANKING_PLAN.md:5`,
   `docs/PERFORMANCE_PLAN.md:213-215`, `docs/EXCEED_PLAN.md:216-218`,
   `plugin/skills/memory-wire/SKILL.md:3` and `:8`) are outside this section's
   write scope. None of them is newly false — the default build has always been
   dynamically linked to three libraries — but none of them says so either, and
   the `embed` build's four-library list is now on the record here for the first
   time. Left for the task that owns those files.
5. **Two doc claims that are false against the tree and are not covered by
   §15.1's disclaimer.** `§15.1` lists "deliberately left as written" as §8
   (`:263`), §12.1 #4 (`:558`) and §12.8 (`:782`). Two more are not on that list:
   - **`docs/CONSISTENCY.md:289`** — "The `fastembed` removal is real, but it is
     more than offset by the MCP SDK landing…". False (the removal is not real)
     and nothing disclaims it. This is the one line in the file that a reader
     could take at face value today.
   - **`docs/RERANKING_PLAN.md:67` and `:91`** — "ort needs ONNX Runtime, whose
     static library is **108 MB** uncompressed". The `.a` really is 105,481,448 B,
     so the arithmetic is roughly right, but the *artifact* is not: with
     `ort-download-binaries` plus `--gc-sections` it lands inside a 65,007,536 B
     binary, and the cross-encoder remains disqualified either way. A dated
     rejection record, so it stays; it just should not be read as a claim about
     the current binary's size.

---

# §17 — the assertions that were false, closed out, and the consultation budget stated (2026-09-29)

Continues §16, which closed item 4 of its own §16.9 register. **Appended, like
every section here.** §16's measurements are not repeated, only pointed at; nothing
was built and no test was run for this section, except the one `readelf -d` call
below, which reads an existing binary and contends on nothing.

Two of the four work items here are corrections to claims that were *never*
false — they were never *true*, and no document had said otherwise. One is a
number no document stated. One is a framing a prior commit retired correctly and
which has since become true again.

## 17.1 The "static binary" assertions: closed, with the measurement

`§16.9` item 4 left six assertions to the task that owns those files. Re-verified
on this tree, from the release binary that exists in `target/release/`:

```text
$ readelf -d target/release/memory-wire | grep -c NEEDED
3
$ readelf -d target/release/memory-wire | grep NEEDED
 (NEEDED)  Shared library: [libgcc_s.so.1]
 (NEEDED)  Shared library: [libm.so.6]
 (NEEDED)  Shared library: [libc.so.6]
$ file target/release/memory-wire
ELF 64-bit LSB pie executable, x86-64, dynamically linked,
interpreter /lib64/ld-linux-x86-64.so.2, … not stripped
```

**The default build has never been statically linked.** It is a dynamically
linked PIE with three `DT_NEEDED` entries, all of which are part of any glibc
system. That is a strong and *checkable* claim — three is a number, and a reader
can run the same command — and it is what the docs now say. The pitch is not
weakened by it: the real advantage was never staticness, it is that the whole
service is one file with no daemon, no language runtime, no database server and
three libraries the OS already has.

Corrected, in the four files their own owners hold:

| file:line | before | after |
|---|---|---|
| `README.md:3` | "Agent memory in one 8.4 MB static binary" | "one 8.4 MiB binary, three shared libraries", and "No runtime" → "No language runtime, no database server" |
| `README.md:116` (footprint table) | no dependency row at all | a **Shared libraries** row naming all three, plus a **Minimum box** cell that stops implying you install SQLite — `rusqlite` is declared `features = ["bundled"]`, so the database is compiled in |
| `docs/RERANKING_PLAN.md:5` | "the single ~8.4 MB static binary, offline" | "the single ~8.4 MiB binary, offline … **It is not a statically linked ELF**" + the three names |
| `docs/PERFORMANCE_PLAN.md:213-215` | "the '8.4 MB, one static binary, nothing to install' claim" | "the '8.4 MiB, three shared libraries, one file, nothing to install' claim" |
| `docs/EXCEED_PLAN.md:216-218` | "breaks `docs/PERFORMANCE_AUDIT.md`'s 'one static binary, offline' property" | the same trade, stated without the false attribution — see §17.6 |

**`docs/EXCEED_PLAN.md`'s citation was false in a second, separate way, and that
is the more serious half.** `docs/PERFORMANCE_AUDIT.md` never states any such
property — a case-insensitive search of that file for `static`, `offline`,
`single file` and `install` returns **nothing**. The document was invoked as the
authority for a constraint it does not contain. The line now names the property
and its real home instead of citing a file that never made the claim.

**Two places still say it, and neither is a doc fix.**

- **`plugin/skills/memory-wire/SKILL.md:3` and `:8`** — "a single static Rust
  binary" in the front-matter description, and "One binary, no daemon, no
  runtime" in the body. Both outside every phase's write scope to date, and
  outside this one. The second is defensible on its own terms ("one binary" is
  true; "no runtime" means no language runtime); the first is not.
- **The published `v0.3.0` release body** — "Upgrades are a single static binary —
  no runtime, no daemon, no database to install." It is published, so no edit
  reaches it. It is also the sentence the retired banner in this file's header
  was written against, which is worth knowing before anyone reads the retirement
  as agreement with the release page.

## 17.2 The embed build is now reachable from the front door

§16 is the record — the `libstdc++.a` link mechanism, the four-entry
`DT_NEEDED`, 65,007,536 B against 8,874,128 B, the `bwrap` minimal root, the two
rejected alternatives. What §16 could not do is put any of it where a reader
starts. Three pointers added, no numbers moved:

- `README.md`'s `embed` paragraph now carries the cost of the feature in the same
  breath as its existence: 65,007,536 B vs 8,874,128 B, the `build.rs` static
  `libstdc++.a` trick, no `libstdc++.so.6` recorded at all, and the minimal-root
  test running real ONNX inference rather than `--version`.
- The footprint table's new **Shared libraries** row carries the 3-vs-4 split.
- `docs/VERSIONS.md` §0 now says the pins do not cover the `embed` feature,
  `build.rs` or `src/vector.rs`, because all three are post-`v0.3.0`.

`§16.4` and `§16.2` are the "do not re-propose this" half and are unchanged; the
point of the pointers is that a reader arriving at the README now hits the
rejected alternatives on the way out rather than re-deriving them.

## 17.3 The consultation count, reconstructed

`§15.5` found that `docs/EVALUATION_HYGIENE.md` §3.3 states a counting *rule* and
no document states a *number*, and left the number unwritten because opening a
tally needs a log to count. Here is the log, reconstructed from the record, with
the arithmetic `§15.5` did by hand checked against the artifacts.

**The rule, as `§3.3` words it:** *every selection made on the test set* is
logged with date, parameter, search-space size and delta. The budget is the count
of those occasions.

### The three occasions the test set was consulted

| # | date | phase | harness | search space | what was decided | resulting delta | where the record is |
|---|---|---|---|---|---|---|---|
| 1 | 2026-09-28 | **E1** | `examples/sweep_fusion.rs` | **27 configurations**, 500 LongMemEval-S questions, seed 42, one index per question | `overlap` → **0.25 shipped** (axis A, 9 values 0.00→2.00); `k` → 60 retained (axis B + corner E); `agreement` → 0.0 retained (axis C, 4 values) | `overlap`: R@5 93.0 → **97.2** (+4.2pp), NDCG@10 83.5 → **88.2** (+4.8pp), R@20 flat at 99.6%. `k`: 0.0 — no corner beats 0.25/k=60. `agreement`: 0 of 500 questions moved at any magnitude | `eval/SWEEP_FUSION.md` at `b3ca603`; provenance: loadavg 20.03, index build 160.6s for all 27 |
| 2 | 2026-09-28 | **E3 + E4** | same harness, same 500 questions | **46 configurations** — occasion 1's 27 re-measured plus **19 new**: axis F `idf` (9 weights) and axis G `coverage` (10 rows) | `idf` overlap → **rejected**; `coverage` stream → **rejected** | `idf` at the shipped 0.25: **−0.4pp R@5** (97.2→96.8) for +1.7pp NDCG@10. `coverage=0.05`: **−0.2pp R@5** (97.0 vs 97.2) | `eval/SWEEP_FUSION.md` at `993134d`; provenance: loadavg 60.42, index build 398.8s for all 46 |
| 3 | 2026-09-28 | **E2** (Porter stemming) | `longmemeval` | **2 configurations** (E1-only vs E1+stemming), 500 questions, seed 42, all 2,500 per-question values diffed; plus a 2-point sub-comparison at equal weight | `tokenize='porter unicode61'` → **rejected and reverted** | R@5 **+0.00** (4 up / 4 down / 492 same), NDCG@10 +0.65; at equal weight R@5 93.0 → 94.2, but E1 had already taken that headroom | `docs/NEXT_ITERATION.md` §E2 — **prose only, not in a committed artifact** |

### The count, three ways, because "consultation" and "selection" differ

- **Occasions the test set was consulted: 3.** All 2026-09-28, all
  `examples/sweep_fusion.rs` or `longmemeval`, all 500 questions, seed 42.
- **Parameters whose shipped value was *chosen* by looking at those numbers: 1.**
  `overlap: 0.25`. This is the one `docs/EVALUATION_HYGIENE.md` §2.1 audits, the
  one that carries the historical `provisional:` marker, and the one `§14.1`
  discharged on independent data. **`§15.5`'s hand count of 1 is confirmed.**
- **Levers *rejected* on test-set evidence: 2, plus 1 that was algebra.** `idf`
  and Porter stemming were turned down because a test-set number said so. The
  `coverage` stream is not one of them: `docs/EVALUATION_HYGIENE.md` §1 exempts it
  because the decisive argument was algebraic (`coverage: w ≡ overlap: 0.25 + w`,
  RRF being linear in the weights), and axis G merely agrees. Listing it as a
  consultation would overstate the budget; omitting axis G would understate the
  evidence.

**The two retentions are not selections, and saying so is the point.** `k = 60`
was inherited from Hindsight and nothing changed; the corner sweep only confirms
it. `agreement` moved 0 of 500 questions at every magnitude, which is a null
(`AGENTS.md` §6) rather than a choice. Neither burns budget. That is also the
narrow sense in which `docs/EVALUATION_HYGIENE.md` §2.6's "borrowed, not fitted —
and therefore also unvalidated here" still stands: §2.6 is about the *origin* of
`k = 60`, and after occasion 1 the value has been measured here without having
been chosen here. A reader should not take §2.6 to mean the constant has never
been swept — it has, in axis B and corner E, and that sweep is what this table
counts.

**One adjacent measurement, recorded because the rule covers it and it is easy to
mis-file.** E1's decision also weighed the *synthetic* recall curve
(`bench_recall_curve`, 32 fixed queries, overlap 0.50/0.75/1.00, R@5
96.9/90.6/96.9/96.9 at four sizes). That is not the test set, so it is not a
consultation under §3.3, but `AGENTS.md` §1 says the synthetic set is not to be
tuned against either, and `docs/EVALUATION_HYGIENE.md` §2.3 is where the
resulting trade-off is framed. It is listed here so nobody has to rediscover it.

**The live risk is the `k` axis of the dev-set grid, and it has not fired.**
`eval/SELECTION.md` scores six `k` values on LoCoMo, and
`docs/EVALUATION_HYGIENE.md` §2.6 records `k = 60` as borrowed. Both artifacts are
grids with no recommended configuration — `SELECTION_VECTOR_AXIS_FIXED.md` says so
in its own text — so nothing has been selected off them and the count is still 3/1.
**The moment a `k` is chosen from either table, the selection count is 2 and the
occasion count is 4**, and the choice must be made on the dev set and never
checked against LongMemEval.

### What the record does not settle

1. **Occasion 1 and occasion 2 are two runs, or one run reported twice.** The
   committed artifact says 27 configurations at `b3ca603` and 46 at `993134d`, an
   hour apart, with two different provenance lines and two different index-build
   times (160.6s vs 398.8s) at two different loads. That is two runs. But
   `docs/NEXT_ITERATION.md` §E3 describes "**the same 46 configurations** took
   398.8s of index build here against 160.6s in the E1 run", which cannot be
   literally true of a 27-configuration E1 run. **Both readings are left standing,
   per `AGENTS.md` §6** — the artifact headers and the two commits are the stronger
   evidence, and the prose sentence is the weaker one. The count does not turn on
   it: 3 occasions and 1 selection hold either way, because both readings contain
   the same single shipped selection.
2. **Everything before `v0.2.0`.** This repository's history is **29 commits** and
   begins at `50614e4` ("memory-wire 0.2.0", 2026-09-27). §1–§5 of this file
   describe a `0.1.0`-era sweep whose commits are not in this repository's log, so
   no pre-`0.2.0` selection can be reconstructed from the record — and no
   pre-`0.2.0` parameter is named as selected anywhere in §1–§5 either. The honest
   statement is that the count above is complete **for the history this repository
   holds**, and that the `0.1.0` era is out of reach rather than clean.
3. **Whether E2's numbers ever reached an artifact.** They did not, as far as this
   tree goes: `eval/BENCH_RECALL_CURVE.md` records the E1-only recall curve, and
   E2's stemming run is described as byte-identical to it, so nothing was written
   for it. `AGENTS.md` §2 requires prose figures to say so; §E2 does not say so.
   That is a live inconsistency in `docs/NEXT_ITERATION.md`, and that file was not
   in this pass's write scope.

## 17.4 `eval/SELECTION*.md` are stale, not hazardous

`§15.4` reached the same verdict and left the edit to the file's owner. It is now
made, in `eval/README.md`, and the supporting axis comparison is a table there:
`SELECTION.md`'s pass-2 table declares six axes, the generator's constants are
seven, the six match value-for-value, and the seventh is `vector`. A re-run
therefore **adds** rows — the opposite of the `SWEEP_FUSION.md` /
`CODING_LIFE.md` hazard, where a re-run deletes evidence. Neither artifact is on
the do-not-regenerate list, and the reason is stated there rather than implied.

One thing found while making that comparison, and reported rather than fixed:
`SELECTION_VECTOR_AXIS_FIXED.md`'s §5 renders the walk's range bounds as
`f64::MAX` where the measured set is empty. It is a formatting bug in
`examples/select_fusion.rs`, which `AGENTS.md` §2 says to fix in the generator, and
`examples/` was not in this pass's write scope. It is not a measurement.

## 17.5 The tree *is* ahead of the published release, and the tag is `v0.3.0`

`§15.2` restored the pointer. What the docs did not do is act on it, and one brief
instructing this pass asserted that "`v0.2.0` is the published tag". **That is
wrong, and by name: `v0.3.0` is the published release.** Checked against the
GitHub API, not inferred from the docs — `releases/latest` for
`ishan-parihar/memory-wire` returns `tag_name: v0.3.0`, `draft: false`,
`prerelease: false`, `published_at: 2026-09-28T08:21:33Z`, one asset,
`memory-wire-linux-x86_64.tar.gz`. `v0.2.0` is 28 commits back.

So the accurate position, which is a *different* statement from the one that was
retired at `c56b1f1`:

- `v0.3.0` is published. The installer's `latest` resolves to it. That part of
  the retirement was right and stays right.
- `HEAD` (`edd5acb`) is **19 commits past the `v0.3.0` tag**, on top of an
  uncommitted wave (`§15.3`: 9 modified tracked files, 8 untracked paths).
- `Cargo.toml` still says `0.3.0`, so **the version string describes the release
  and not the tree** — which is exactly the gap the retirement claimed did not
  exist. The embedding of the `embed` feature, `build.rs` and `src/vector.rs` in
  the shipped artifact is a consequence: `v0.3.0` is the lexical arm only.
- The header of this file still carries the retired banner, because this file is
  append-only and that line is history. **This section is the correction**; the
  banner at `:22-30` should be read as superseded on this one point.

Fixed where it could be: `docs/VERSIONS.md` §0, which is not append-only, now
states the position instead of the retirement; and `README.md`'s install section
now says plainly that `curl … | sh` gives you `v0.3.0` while the rest of the file
describes later work.

## 17.6 §16.9 item 5: both claims resolved, one by an addendum

- **`docs/CONSISTENCY.md:289`** ("the `fastembed` removal is real, but it is more
  than offset by the MCP SDK landing") — false, and inside an append-only file, so
  it stays. `§15.1` is the correction and `§17.1`'s shared-library row is the
  consequence; this line is the third pointer. It is the one line in this file a
  reader could still take at face value, and it will keep being takeable — that is
  the cost of the append-only rule, paid knowingly.
- **`docs/RERANKING_PLAN.md:67` and `:91`** ("ONNX Runtime, whose static library is
  **108 MB** uncompressed") — a dated audit record, kept as written, with an
  addendum under §3.2 giving the measured figure (a 65,007,536 B binary with 4
  `NEEDED` entries) and stating that the disqualifier is the ~600–800 ms, which
  packaging does not touch. The §3.2 conclusion's "breaks the single-binary claim
  by 3–11×" was rewritten to point at the addendum rather than restate a ratio
  that no longer has a measured denominator.

## 17.7 What was not fixed, and why

1. **`plugin/skills/memory-wire/SKILL.md:3`** — "a single static Rust binary".
   Outside the write scope of this pass and of every prior one. One line, one
   front-matter string.
2. **The published `v0.3.0` release body** — "a single static binary". Published;
   unreachable by an edit. Fixable only by a later release's notes.
3. **`eval/SELECTION_VECTOR_AXIS_FIXED.md`'s `f64::MAX` bounds** — generator bug,
   `examples/` not in scope. §17.4.
4. **`docs/NEXT_ITERATION.md` §E2's prose-only figures** — no committed artifact
   behind them, which `AGENTS.md` §2 requires the prose to say. §17.3 item 3.
5. **`docs/PERFORMANCE_AUDIT.md` has no dependency, offline or install claim at
   all**, so nothing there needed correcting — but that is why `EXCEED_PLAN.md`'s
   citation was false, and it means the file cannot serve as the citation for any
   such property. §17.1.

---

## 18. The answer loop, the arm we did not ship, and the v0.4.0 cut

Appended 2026-09-28, ahead of the `v0.4.0` tag. Appending to an append-only file.

### 18.1 The largest single win in this project was a default value, not a ranking change

`DEFAULT_RECALL_BUDGET` was **2,000 tokens** against a **2,626-token median
LongMemEval session**, measured over 23,867 haystack sessions. A recall budget
below the size of a stored memory cannot return a median memory: `trim_to_budget`
truncates the top hit to the cap and skips every memory that does not fit. So
rank 1 arrived as a fragment and ranks 2+ did not arrive at all.

Raised to **8,000** — 3× the median, so three sessions fit whole. Decided on that
mechanism, then observed. It was **not** searched against a metric.

| end-to-end answer accuracy, n=25 | budget 2,000 | budget 8,000 |
|---|---|---|
| retrieval-conditioned | 40.0% | **60.0%** |
| closed-book control | 8.3% | 8.3% |
| **delta** | **+31.7pp** | **+51.7pp** |
| prompt tokens, conditioned arm | 196,145 | 315,343 |
| gold session present in served context | 92.0% | **92.0%** |
| … answered **wrong** despite gold being served | **52.0%** | **32.0%** |
| … answered correct | 40.0% | 60.0% |

The last three rows are the mechanism. Gold-in-served is **identical** at 92.0%
in both arms, so retrieval did not improve by a single question. What changed is
that the answerer stopped being starved of evidence it was already being handed.

**`eval/RESULTS.md` is structurally incapable of seeing this defect.**
`examples/longmemeval.rs:235` passes an explicit 100,000-token budget, so the
harness never touches `DEFAULT_RECALL_BUDGET` at all. Its retrieval numbers are
bit-identical before and after this change, and that is invariance by
construction, not a null effect. `tests/recall_budget.rs` (3 tests) now asserts a
gold row survives the trim, which is the artifact that was missing.

Caveats, stated: n=25, 2 row errors, so the closed-book cell is provisional under
the harness's own rule; the answerer and judge are the same local free-tier
model, not LongMemEval's official grader. It **sizes an effect. It does not
establish a rate.** The committed artifact is `eval/ANSWER_QUALITY.md`.

### 18.2 A second dead configuration path, same shape as the first

`recallSynonyms` was configured, documented, and unreachable. `src/api.rs:548`
discarded the synonym set whenever an explicit budget was supplied:

```rust
let (budget, synonyms) = match budget {
    Some(b) => (b, &*EMPTY_SYNONYMS),   // an explicit budget discards synonyms
```

Both the HTTP and MCP recall handlers always pass an explicit budget, so no bank
could ever have used it. Now threaded through. This is the second time in this
release that a knob existed, was documented, and did nothing — the first being
`FusionWeights::vector` at 0.0. A configuration surface that does not reach the
request path is worse than no surface, because it reads as a feature.

### 18.3 The dense arm: built, measured, held at 0.0, and why that is a decision

`--features embed` vendors a 23 MB int8 all-MiniLM-L6-v2 and adds a third fusion
stream. A coordinate descent over its weight on the 1,531-query LoCoMo dev set
(`eval/SELECTION_VECTOR_AXIS_FIXED.md`) swept `vector` across 0.00 → 1.50.

| `vector` | R@1 | R@5 | R@20 | NDCG@10 | up/down |
|---|---|---|---|---|---|
| 0.00 | 60.4% | 86.0% | 98.0% | 73.6% | — |
| 0.10 | **60.8%** | 86.7% | 98.0% | **74.2%** | 18/6 |
| 0.25 | 57.2% | **87.4%** | 98.3% | 73.0% | 34/12 |
| 0.50 | 53.4% | 87.1% | 98.5% | 71.1% | 58/40 |
| 1.50 | 45.4% | 78.2% | **99.2%** | 64.2% | **97/216** |

**R@20 rises monotonically while R@1 falls** — reordering, not retrieval. The
dense arm alone reaches *less* than the lexical fusion (R@pool 100.0%, R@5
62.4%). Its honest contribution is **+1.4pp R@5 at 0.25 with NDCG@10 and MRR
moving backward**, against +53.8 MB of binary and a fourth shared library.

The counter-reading is real and is recorded rather than argued away: **NDCG@10
and MRR both peak at 0.10**, where R@1, NDCG@10 and MRR improve together
(60.8 / 74.2 / 72.3) for 18 up and 6 down. `0.00` and `0.25` help *disjoint*
question sets (Jaccard 0.43), so this is a genuine configuration choice, not a
stronger and weaker version of one setting. Which one is right depends on how
many results a caller reads — a product question, not a benchmark question.
**Unmade, and no artifact names a winner.**

### 18.4 A finding this release surfaced and has not yet acted on

`eval/SWEEP_FUSION.md` section D measures each stream alone. **BM25 on its own
scores 97.0 / 99.0 / 99.6 / 89.9 / 91.4** at R@5 / R@10 / R@20 / NDCG@10 /
MRR. Against the shipped fusion (97.2 / 98.6 / 99.6 / 88.2 / 89.2) that is
**R@10 +0.4, NDCG@10 +1.7, MRR +2.2, R@5 −0.2** — better on three of five.

The token-overlap stream was accepted in Phase E1 because it raised R@5 without
moving R@20. It did. But it was never compared against *deleting itself*, and on
this set that comparison favours deletion on three metrics. LoCoMo independently
found `overlap: 0.00` ties `0.25` on R@1 and NDCG@10. Two datasets, same
direction. The counter-argument stands and is why the stream is still here:
LoCoMo banks hold 19–32 documents against LongMemEval's ~48 and `tests/scale.rs`'s
5,000, so the dev set under-measures the pool size at which a second lexical
voter pays (§14.2). **Live and unmade; the burden of proof has moved.**

### 18.5 The two corrections this release makes to how we read the competitor numbers

1. **agentmemory's graph stream is at 0.3, not 0** —
   `hybrid-search.ts:32`, `src/index.ts:375`, `.env.example:106`. But
   `longmemeval-bench.ts:196` passes `0.0`, so their 95.2% was measured with the
   graph **off**. The constructor default and the benchmark call site disagree,
   and only the call site is evidence about the number.
2. **Their 95.2% is a single unswept configuration.** Weights `0.4/0.6` are
   constructor defaults; `LONGMEMEVAL.md` documents no tuning procedure, no
   ablation of the agreement bonus, and no negative results. It is a point
   estimate from a hand-set configuration, not a swept optimum.

And the correction that reframes the whole comparison: **our FTS5 BM25 alone
scores 97.0% R@5, 10.8pp above their BM25-only 86.2% and above their full hybrid
95.2%**, while carrying two features they had to add and still trailing. Their
+9.0pp from adding vectors is largely repair of their own weak lexical arm —
their own doc says BM25+Vector 95.2% "nearly matches" pure vector search 96.6%.

### 18.6 A process failure worth recording: `--locked` is a tripwire

Bumping `version` in `Cargo.toml` without `Cargo.lock` makes **every** `--locked`
command fail with `cannot update the lock file`. Two agents hit this
independently during the `v0.4.0` cut; one worked around it in a `/tmp` copy
before the lock was synced. A silent-looking symptom — a stale binary left in
`target/` after a *failed* build — nearly produced a wrong footprint
measurement, because two consecutive "measurements" returned byte-identical
numbers for two different feature sets. The tell was that identical, not the
bytes themselves. Fixed with `cargo update --offline -p memory-wire`; CI runs
`--locked`, so this would have failed the release build.

### 18.7 Deployability: one source, two flavours, one unqualified default

Measured at `v0.4.0` (`8,872,000 B` / `3,605,103 B` gzipped / 3 `NEEDED` for the
default build; `65,005,744 B` / `30,550,868 B` gzipped / 4 `NEEDED` for
`--features embed`):

- **The default build is the deployment.** 3.4 MiB to download, three shared
  libraries, no daemon, no database to install. Every competitive claim in the
  README is a claim about this artifact.
- **`--features embed` is a source-build option, documented and measured, and no
  release asset.** An embed build with `vector` at 0.0 is *strictly worse* than
  the default: identical behaviour, 7.3× the bytes and a fourth `NEEDED`. There
  is no honest reason to ship that artifact, so it is not shipped.
- Bank config **cannot** enable vectors in the default build, because the
  embedder is not compiled in. The arm is a build-time choice; only the weight
  could ever be runtime, and per §18.3 no weight has been chosen. Shipping a dial
  with no principled setting is the same error as §18.2.
- If and when a weight is chosen, the shape is a second release asset plus an
  installer flavour flag, with the weight taken per-bank alongside
  `recallMaxTokens`. Not built, deliberately.

### 18.8 The consultation count, reconstructed

**Three** occasions on which LongMemEval-S was consulted to make a decision, and
**one** parameter whose value was selected on it. All three on 2026-09-28, all at
seed 42 over the same 500 questions.

| # | phase | configurations | decision |
|---|---|---|---|
| 1 | E1 | 27 | `overlap` → **0.25**; `k` → 60 retained; `agreement` → 0.0 retained (0/500 queries moved) |
| 2 | E2 | 2 (Porter stemming, on/off) | stemming **rejected** — flat at the shipped weight, −2.26pp on temporal-reasoning |
| 3 | E3+E4 | 19 new (46 total) | IDF weighting **rejected**; coverage stream **rejected** |

`k = 60` moved from "borrowed and unvalidated" (§2.6 of the hygiene doc) to
"borrowed, measured, and retained" — a status change the audit had not recorded.

**Left unresolved rather than guessed.** (1) Whether occasions 1 and 2 are one
run or two: the artifact's two committed versions (27 rows at loadavg 20.03 /
160.6s, then 46 rows at 60.42 / 398.8s, two commits an hour apart) say two;
`NEXT_ITERATION` E3 says "the same 46 configurations", which cannot be literal.
Both readings stand and the count is 3 either way. (2) **Everything before
`v0.2.0`** — this history begins at `50614e4`, so the `0.1.0`-era records have no
git evidence here. Unreachable, not clean. (3) E2's figures are prose-only and
now say so at the point of use.

### 18.9 Also closed in this release

- `rank_by_cosine` discarded any candidate with cosine ≤ 0 instead of ranking it
  last, deleting a document at −0.013 similarity. Dense-arm R@pool 99.9347% →
  100.0%.
- `created_at` is plumbed from `haystack_dates`; the harness passed `None`, so
  every row was wall-clock stamped and a recency stream would have ranked by
  insertion order. Verified behaviour-neutral: **0 per-question differences**
  across all 500 rows and all 6 metrics.
- `build.rs` links a static `libstdc++.a` into rustc's existing `-Wl,-Bstatic`
  group, so the embed build no longer fails to start on a minimal root. The
  default build is byte-identical with `build.rs` moved aside. The embed build's
  4th `NEEDED` is `ld-linux-x86-64.so.2`, reachable only through `ld.so` since
  glibc 2.34 — traced by replaying the link line, and benign.
- Gate at `v0.4.0`: **291 tests** (188 lib + 94 main + 2 backup + 2 e2e + 3
  recall_budget + 1 scale + 1 doc), clippy `--all-targets --all-features -D
  warnings` clean, `cargo doc` 0 warnings.

### 18.10 Standing items, recorded so they are not mistaken for oversights

- The dense arm is **off in every build**. Off by measurement, not by oversight.
- The overlap stream's necessity is **unresolved** (§18.4).
- `plugin/skills/memory-wire/SKILL.md` said "a single static Rust binary" on two
  lines. Fixed. The **published `v0.3.0` release body** carries the same claim and
  is unreachable by an edit; the `v0.4.0` notes name it.
- `eval/SELECTION_VECTOR_AXIS_FIXED.md` readings 2 and 4 still render an *unrun*
  axis as a real number via `map_or(0.0, …)` — same defect class as the
  empty-fold fixed in this release, different mechanism, out of the recorded
  finding's scope. Unfixed.
- `eval/results_selection_vector_axis_fixed.json` is stale relative to its `.md`
  on provenance fields only; all measured values are identical.

## 19. Integration gaps G1–G4: a daemon, two hook events, and a real bank identity

`docs/INTEGRATION_GAPS.md` audits the competitor integration surfaces — agentmemory at
21 harnesses / 54 MCP tools, hindsight at 18 harnesses / 39 tools — against our 5
config-file entries and 4 tools. Four gaps are now closed. This is the record of what
changed and what did not.

### 19.1 G4 — the bank was a directory name, and two repos could collide

`/home/x/api` and `/home/y/api` were both bank `api`, and `MEMORY_WIRE_BANK` did not
override the hook path, so a cloned repository could read your memory by having the
same directory name. hindsight states the principle directly: *"a cloned repository
must not be able to turn memory on."*

The hook bank is now derived from the `[remote "origin"]` url in `.git/config`, parsed
as text. `git` is never spawned, which also removed the pre-existing
`git rev-parse --show-toplevel` subprocess — the exact antipattern hindsight documents
at `git-layout.ts:1-13`, where every failure mode including `EAGAIN` collapsed to
`null`. Order: `--bank` > `MEMORY_WIRE_BANK` > remote `owner/repo` > worktree basename
> `memory-wire`. Verified live against a fixture remote: `acme/widget` → `acme-widget`,
where the old code produced the directory name.

**Caveat that does not go away:** sanitisation is lossy, so `acme/api` and `acme.api`
both become `acme-api`. A large improvement on basename, not a uniqueness proof. The
explicit and env steps are the escape hatches when an id must never collide.

**Not done, deliberately:** no opt-in policy. G4 fixes uniqueness, which is the bug.
Whether a repository must opt in to memory is a product policy question and is not
bundled into a correctness fix.

### 19.2 G2 — `PreCompact` and `SessionEnd`, and a worse finding underneath

`PreCompact` fires immediately before Claude Code discards a conversation to context
compaction, and `SessionEnd` is the one-shot flush. Both ship. `connect` writes five
events per host. Our own audit had recorded `PreCompact` as "best hook bytes available"
and never built it.

The diagnostic run before the change found something worse than the missing events:
`stop` retains a transcript **path** and its byte size, not the conversation. Nothing
in the crate can read that row back, so `stop` contributes no retrievable knowledge —
and it fires every turn, making it the highest-churn writer of a useless row. The two
new events read the file instead (a 128 KiB window at its end, the last 2,000
characters of prose) and persist the conversation. `seed::turn_text` was made
`pub(crate)` and reused rather than writing a second JSONL parser; the `src/seed.rs`
diff is 5 lines.

**Open:** `stop` is unchanged and still writes a pointer. It is the weakest of the
five hooks and the obvious next cut.

### 19.3 G1 — a daemon, and the one bug that would have shipped as a phantom

`memory-wire daemon {start,stop,status}`. `setsid` via `libc` — already in the
dependency tree transitively, so it costs nothing at runtime and the default build
still has exactly three `DT_NEEDED` entries. One state file beside the default
database, carrying pid, addr, db, start time, and the process start time.

**The finding worth keeping.** `setsid()` does not return 0 on success on this
platform; glibc returns the new session id. The POSIX-documented `== 0` test read a
*stale* `errno` on the failure path of a call that had actually succeeded, so every
`daemon start` failed with `No such file or directory (os error 2)` while `getsid(0) ==
getpid()` confirmed the detach had worked every time. Had the error text been believed
rather than the syscall checked, the next hour would have gone into fixing a non-bug.
It is now compared against `-1`, which is both the documented failure and what `std`
itself compares against.

**A pid is not an identity.** The one case that cannot be closed with a pid plus an
endpoint probe is a recycled pid *while* a real memory-wire answers on the port: the
endpoint says yes, the pid says alive, and they are different processes. Recording
`/proc/<pid>/stat` field 22 next to the pid closes it. Linux-only; elsewhere the check
degrades to endpoint-only and `status` says so beside the pid rather than assuming it
away. Verified by planting a live `sleep`'s pid with a wrong start time: reported as
somebody else's process, refused a signal, and the innocent process survived.

**A correction I made to the brief.** The first specification said `stop` must refuse
whenever the endpoint is silent. With identity proven by start time, that is
over-cautious: a daemon that has wedged with its listener gone is exactly the case
where refusing leaves the user with nothing but a manual `kill`. The rule is now
`may_signal(identity)` — a matched start time authorises the signal, an unavailable one
does not — extracted as its own function so it is testable, since signalling the only
live pid available in a test would end the test.

**`start` waits up to 5 s before returning.** It never waits on the child; the wait is
a readiness proof, because a spawn returning a pid proves the process exists, not that
it serves. Without it, `daemon start` immediately followed by `daemon status` is a coin
flip and the end-to-end test is flaky.

**Not done, and it is a real limit:** there is one state file, so `daemon start` on a
second address while a daemon is healthy is refused. A second server would be a process
no command in the binary could stop. You cannot run two daemons on two ports.

### 19.4 What I got wrong while doing this

- I wired `--bank` as a plain clap arg on `Cmd::Hook`. A non-global arg on a command
  that only dispatches to subcommands is accepted *before* the subcommand and rejected
  after it — so `hook session-start --bank x`, the natural form, errored. Now
  `global = true`; both positions verified.
- I read a 3-minute release build as `daemon start` hanging on a held pipe. It was the
  build. The pipe-fd hypothesis was never tested and was wrong.
- I read `101` as a wrong exit code for a refusal. It was `PIPESTATUS` in my own
  pipeline. Measured without a pipe: 0 / 1 / 0 / 0 / 1 / 0, which is correct.
- I told the bank-identity agent that the `--bank` flag was a two-line change. It was
  blocked entirely — the clap variant and the dispatch both live in files it was
  forbidden to touch — so it shipped the ladder with the flag unreachable and handed
  me the diff. That was the right call on its part and I should not have assumed the
  surface was editable.

### 19.5 Measurements, and what they cost

Binary 8,872,000 B → 8,964,464 B (+92,464, +1.0%) for the daemon, the `libc` calls and
the state file. The rounded `8.5 MiB` and the `3.4 MiB` gzipped download both still
hold. The embed arm's `65,007,744 B` is quoted against the `8,874,128 B` default
measured on that same v0.4.0 build, and the pair is now labelled as such so the two
numbers are not read as simultaneous.

No RSS claim is made for the daemon. It is the same process doing the same work, but
it was not re-measured, and the box was at loadavg 22 on 24 cores for this work.

## 20. Hermes, one port literal, and three claims this section supersedes

Closes G3 and G6.5 from `docs/INTEGRATION_GAPS.md`. Two agents, then me; the gate is
**360 tests passed, 0 failed, clippy `--all-features -D warnings` exit 0, `cargo doc` 0
warnings**, all on my own runs. Binary unchanged at 8,964,464 B by the port work (a
constant costs nothing); the hermes work added the `connect_plugin` module and the
plugin directory, not a release-visible claim I have re-measured.

### 20.1 Superseded claims, stated rather than quietly edited

`docs/CONSISTENCY.md` is append-only, so the three false statements below stay where
they are and are corrected here. The first two are mine; the third was in my own brief.

1. **The `3.4 MiB` gzipped download is false.** Stated at §18 (line 2117) and asserted
   to "still hold" at §19.5 (line 2297). Measured on the `v0.4.0` release binary:
   `gzip -9` of the binary is **3,641,380 B (3.473 MiB)**; the `tar.gz` the installer
   actually downloads is **3,660,179 B (3.491 MiB)**. Both round to **3.5**, not 3.4.
   README:11 and README:181 are corrected to 3.5 with the byte count. The figure was
   measured before the daemon added 92,464 B and was re-checked after; it did not hold
   either before or after that change, so §19.5's "both still hold" was not a
   consequence of the daemon.
2. **Index row 3 (line 557) is stale.** It records `serve --addr` defaulting to
   `127.0.0.1:8899`. There is now one port literal in the tree and it is `8888`.
3. **`docs/INTEGRATION_GAPS.md` G6.7 quotes 8,872,000 B = 8.46 MiB** as "the real
   figure". That was the pre-daemon build. 8,964,464 B (8.55 MiB) is current. Row
   corrected, and the G6.5 row marked resolved.

### 20.2 G6.5: the port is one constant now

`paths::DEFAULT_ADDR` is the only port literal in the tree; `DEFAULT_ENDPOINT` is gone
and `endpoint()` returns `format!("http://{DEFAULT_ADDR}")`. There were **two** clap
defaults to fix, not one — `serve` in `src/main.rs:57` and `daemon start` in
`src/daemon.rs:175` both carried their own `8899`.

The test reads the default back out of the **built clap `Command`** rather than off the
source, so it fails if either side moves. It has teeth: flipping the const to 8899 was
verified to make it fail. Binary byte-identical before and after.

### 20.3 G3: Hermes, as a plugin, not a config edit

`~/.hermes/plugins/agentmemory/` is installed on this machine — the competitor, wired
into the user's Hermes, while we had no Hermes integration at all. The contract was
read from the real loader (`~/.hermes/hermes-agent/plugins/memory/__init__.py` and
`agent/memory_provider.py`), not inferred.

**Four places the installed competitor violates that contract**, found by reading the
loader rather than the competitor:

- `on_pre_compress` **must return a string** — it becomes the compressor's
  `memory_context`. The competitor returns `None` and mutates the `messages` list in
  place, which is at best a no-op and at worst writes a synthetic user turn into the
  transcript being summarised. We return the string.
- `prefetch` and `sync_turn` are **keyword-only**; `on_session_end` is
  **positional-only**. The competitor's `**kwargs` tolerates all of it but does not
  document it.
- A second `.py` file in the plugin directory is **not safely importable**: the module
  is registered as `_hermes_user_memory.memory-wire`, and a hyphen is not a valid
  Python identifier, so `from . import wire` is unreliable even though the loader
  supports sibling submodules. One file it is.
- The `hooks:` list in `plugin.yaml` is **decorative** — neither loader reads it. The
  real key is `provides_hooks`, and that is for the generic hook registry, not memory
  providers. The manifest lists five honest entries as documentation of what exists.

`system_prompt_block` **is** implementable — the brief expected otherwise. It is
assembled inline while the system prompt is built, so ours returns the static historian
preamble with **no network call**. The competitor does an HTTP round trip on the
system-prompt path.

**Five of six events, and the sixth is refused rather than faked.** `on_memory_write`
cannot be done honestly: `action='remove'` has no counterpart (delete is by id, and a
repeat retain is a content-hash no-op, not a handle we were handed), and `target` is
`'memory'`/`'user'` — two files — while memory-wire has banks. So it is absent from the
manifest, the method exists, and it prints **one line to stderr the first time it fires**
rather than inheriting a silent no-op.

**Verified through the real loader**, not a hand-rolled import: `load_memory_provider()`
returned `MemoryWireProvider`, `is_memory_provider_dir` true, `is_available()` true with
no network call, five events exercised, a real retain→recall round trip (5 memories, 7
tags), idempotent reinstall, and an uninstall that left `config.yaml` **byte-identical**
to a pristine 31 KB copy taken beforehand with `find_provider_dir: None`. The real
`~/.hermes` was left with 46 plugins, no `memory-wire`, and `provider: agentmemory`.

**A bare `connect` no longer wires Hermes.** The other five hosts are additive — a hook
entry or an MCP key added to a JSON file. Hermes activates exactly one memory provider,
so wiring it moves a single global slot, from `agentmemory` to us, on this machine,
unasked. `connect::IMPLICIT` is the bare-connect set and excludes it; `connect hermes`
is one word longer and says what it does. Pinned by a test, because the two lists are
adjacent and merging them back would be a one-character change.

### 20.4 The one process failure worth recording

**Both agents independently hit the same red gate at HEAD `75928a2`**: `src/main.rs`
test code did not compile (`E0597`, a borrow of a temporary `Command`). It was
`#[cfg(test)]`-only, so the shipped binary was never affected, and it came from the
port-default test landed in the previous wave. Three-line fix. Neither agent caused it;
both reported it rather than quietly working around it, which is the behaviour I want.

**A flake I did not explain.** In one full-suite run, 3 of the 4 `tests/daemon.rs`
integration tests failed; the same 4 passed 12/12 in isolation and passed in the next
full-suite run. My first hypothesis — the port-default change colliding with the
`uvicorn` server already on `127.0.0.1:8888` on this box — was **wrong**: the fixture
reserves an ephemeral port with `bind("127.0.0.1:0")`, which I confirmed rather than
assumed. So: one unexplained occurrence in roughly four full-suite runs, cause unknown.
Recorded rather than dismissed.

### 20.5 What I got wrong, in this wave

- I read the port collision as the cause of the daemon test failures. I had the fixture
  in front of me and did not read it.
- I reported "clippy issues: 2" from a `grep -c` that counted the summary lines, not
  diagnostics. Clippy is clean; the count was an artifact of my own command.
- I expected `daemon status` to be broken on a non-default port, having seen that it
  has no `--addr`. It reads the endpoint from the state file and correctly reported
  8971/"serving"; rejecting `--addr` is right, since there is one daemon per data dir.
- My brief told the port agent the gzip figure was "about 3.4 MiB". That was wrong and
  it is why the false claim survived a round of review.

### 20.6 Still open, in this area

- `stop` retains a **pointer** (`session s-42 ended; transcript /tmp/… (295 B)`), not
  prose. It fires every turn, so it is the highest-churn writer of a useless row. Both
  new hook events read the transcript; `stop` was left alone as out of scope.
- `on_pre_compress` and `on_session_end` retain the **same prose** when both fire in one
  session — visible in the live recall as two rows with the same 743 characters.
  Inherited from the shared `flush_at` in `hooks.rs`; collapsing them via `document_id`
  is one line but would also collapse genuinely different tails from a mid-session
  compaction followed by more work.
- `$HOME/.hermes` is hardcoded, so a `HERMES_HOME` profile override is not honoured.
  Consistent with the other four hosts, and `get_hermes_home()` does read it.
- `on_memory_write` is refused, not implemented (§20.3).
- G5, HTTP MCP transport and `/mcp/{bank}` scoping, is not started. With the daemon it
  would be natural, but three of four hosts already get tools over stdio and it is a
  new transport for no measured gain.

### 20.7 The final size, after the hermes plugin landed

The port work cost **zero bytes** — it is a constant. The hermes work is what moved the
artifact, because the plugin templates are embedded in the binary so `connect hermes`
works from an installed binary with no repo checkout and no interpreter.

| | bytes | MiB | rounded |
|---|---|---|---|
| binary, default features | 9,059,312 | 8.64 | **8.6 MiB** |
| `gzip -9` of the binary | 3,677,114 | 3.51 | — |
| `tar.gz` the installer ships | 3,696,627 | 3.53 | **3.5 MiB** |
| `DT_NEEDED` entries | 3 | | unchanged |

So 8,964,464 → 9,059,312 B is **+94,848 B (+1.06%)** for the plugin. The rounded download
figure did not move, and neither did the shared-library count — which is the pair that
actually matters against Hindsight's 0.8–1.0 GB.

README:3, :11, :181 and :235 and `SKILL.md:3`, `:8`, `:192` are corrected to 8.6 MiB /
9,059,312 B. §20's opening line ("Binary unchanged at 8,964,464 B by the port work") stays:
it is a true statement about the port work in isolation, and §20.7 is where the current
figure lives.

**Not re-measured:** idle RSS. The daemon was not re-measured for the same reason, and
the box was loaded throughout. The 10.7 MiB headline is unchanged and unverified since it
was last measured.

## 21. G5: MCP over HTTP, and what it cost

Closes G5 from `docs/INTEGRATION_GAPS.md`. Gate on my own runs: **388 tests passed, 0
failed, clippy `--all-features -D warnings` exit 0, `cargo doc` 0 warnings** — up from 360
at §20, and **all twelve pre-existing `mcp::tests` pass unedited**, which was the
condition I set for stdio being untouched.

### 21.1 Why, given I said I would question it

Codex on this machine configures MCP by `url` (`~/.codex/config.toml`,
`[mcp_servers.browseros-neo] url = "http://127.0.0.1:9010/mcp"`). We gave Codex hooks
only, so a Codex user had context injected and **could not call a single tool** — no
`memory_recall`, no `memory_retain`. That is a capability gap, not a nicety, and HTTP
MCP is the only path to closing it. Hermes also speaks `url`-based MCP.

### 21.2 Zero new dependencies, which I did not expect

I told the builder a new crate might be needed: giving a `StreamableHttpService`
factory the `{bank}` path segment needs a `Service` in scope, `axum::ServiceExt`
deliberately has no `oneshot`, and `tower` was only reachable transitively. The
solution needs no new crate at all — rmcp injects the `http::request::Parts` into the
handler's `RequestContext` extensions, so the bank is read from the request URI at
call time:

- `/mcp` → no path segment → identical resolution to stdio, argument then server default.
- `/mcp/{bank}` → the URL pins the bank. A call supplying a *different* `bank` is
  **rejected** with a tool error, not silently honoured. The reasoning: silently
  preferring the URL would make the caller's `bank` argument a no-op that appears to
  have worked, landing the write in a bank they did not name — the exact failure
  `Server::call` already refuses for a blank bank.
- A deeper path (`/mcp/a/b`) pins nothing, so an unaddressable bank name can never be
  minted from a URL.

`Server::call_scoped` is additive; `call` delegates with `None`, which is why the
existing tests needed no edit.

Two crates appeared in `Cargo.lock` as a consequence of enabling rmcp's
`transport-streamable-http-server` feature — `tokio-stream 0.2.6` and
`sse-stream 0.1.19`. Neither was added to `Cargo.toml` as a dependency.

### 21.3 The cost, over the line I set

| | before | after | delta |
|---|---|---|---|
| binary | 9,059,312 B (8.6 MiB) | **10,144,032 B (9.67 MiB)** | **+1,084,720 B, +12.0%** |
| `tar.gz` download | 3,696,627 B (3.5 MiB) | **4,039,811 B (3.9 MiB)** | +343,184 B |
| `DT_NEEDED` | 3 | **3** | unchanged |
| shared libraries | 3 | 3 | unchanged |

I set "+1 MiB is the line where I want this reported loudly." It is over, by 84 KB. The
substance of the competitive claim is untouched — 9.7 MiB against Hindsight's
0.8–1.0 GB is still roughly 80–100× lighter, and the shared-library count, which is
the figure nobody can argue with, did not move. But the download a user actually pays
went from 3.5 to 3.9 MiB and that is a real cost, not a rounding question.

**The alternative, stated rather than taken silently:** this could sit behind a cargo
feature the way `embed` does, keeping the default at 8.6 MiB. The price would be exact
— no release-binary Codex user would get HTTP MCP, which is the entire reason the
change exists. It stays on.

### 21.4 Codex config is TOML, and `connect` did not grow a parser

`~/.codex/config.toml` under `[mcp_servers.memory-wire]` with a `url` key, edited
surgically by `src/connect_codex.rs`, following the shape `connect_plugin.rs` already
set for YAML: we write only what we own, we never clobber a value we did not write, a
malformed or ambiguous file is **refused and left byte-identical**, and `--uninstall`
restores rather than deletes. No TOML crate was added.

Verified live — the pre-existing `[tui]` section survived:

```toml
[tui]

[mcp_servers.memory-wire]
url = "http://127.0.0.1:8888/mcp"
```

### 21.5 A security fact that strengthens the posture, found by reading the vendor

rmcp's streamable-HTTP server validates the **`Host` header** against an allowlist that
defaults to loopback, independently of the path. So binding beyond `127.0.0.1` is not
by itself enough to expose `/mcp` — a request arriving with a non-loopback `Host` is
refused. That is in addition to `serve`'s existing once-on-stderr warning. Neither
check is authentication; both are accidents of good defaults, and both are documented
as such rather than relied on.

### 21.6 What the builder reported and I am recording rather than burying

**`tests/daemon.rs` is load-sensitive and is the one target in the suite that will
flake under heavy load.** One run at loadavg 213.15 on 24 cores failed 3 of its 4 tests;
the same binary and tree then passed 4/4 three consecutive times at load 178, and the
full suite returned to 388/0 at load 148. The mechanism is in the test, not the code:
those tests spawn a real detached `serve` and allow **5 seconds** for `/health`, and at
~9× oversubscription a spawn, bind and first answer exceeds that. The tell was
`serve.log wrote nothing` — the child never got scheduled.

**It was not retuned.** Shrinking a real wall-clock assertion to make a gate green on a
loaded box is the failure `AGENTS.md` exists to prevent, and I told the builder not to
weaken a test. This is pre-existing, not introduced by G5. It is a genuine flake with a
known trigger and a known fix (raise the budget, or gate on a readiness signal rather
than a deadline) that I have not applied.

Also recorded: port **8888 is held by a foreign listener** on this machine, so the live
roundtrip ran on 8899. The builder did not kill it, correctly. The remaining link was
closed rather than assumed: the mount is per-listener via `nest_service` so it is
port-agnostic, and "the default is 8888" is asserted by a **pre-existing, unmodified**
test that reads the default back out of the built clap `Command`.

### 21.7 Deliberately not done

- **The hermes plugin still talks REST, not MCP.** It reimplements the four tools in
  Python against the HTTP API. HTTP MCP would let it delegate to the real server
  instead, which is a genuine simplification — but the plugin is verified working
  through Hermes' own loader, and switching a working integration to a new transport in
  the same change is how you break something. It is a separate, separately verifiable
  step.
- **The tool count is still four.** The gap was 4 against 8, 39 and 54, and it is still
  4. What changed is that the four are now reachable from hosts that could not reach
  them, which was the part of G5 that was a real capability gap. Adding tools to close a
  count is the thing `docs/INTEGRATION_GAPS.md` recommends against, and nothing here
  changed that.

---

## 22. Rust best-practices audit, and the two real defects it found

The `rust-best-practices` skill (Apollo GraphQL handbook, plus the extras at
`/home/ishanp/.agents/skills/rust-best-practices/`) was ingested on 2026-09-29 and
the crate audited against it. The audit was partitioned by chapter across three
agents, each reading only its own chapters, so no slice could re-report another's
findings. **AGENTS.md §4** now carries the rules this repo enforces beyond what the
compiler already catches.

**Two findings are real defects in shipping code.** Both were verified by hand
against the tree rather than accepted on an agent's word.

### 22.1 `StoreHandle` silently dropped `get_bank_config`, so `vector::retain` lost the bank's `retainTags`

`src/vector.rs` defined `struct StoreHandle<'a>(&'a dyn Store)` with a hand-written
`impl Store` forwarding **6 of the trait's 18 methods**. `get_bank_config` was not
among them, so it fell through to the trait default (`src/store.rs:568`,
`Ok(None)`).

The retain path reads bank config: `src/api.rs:484` does
`all.extend(self.config_of(bank_id)?.retain_tags)` and `config_of` calls
`self.store.get_bank_config(bank_id)?`.

**Consequence:** `vector::retain` wrote a memory *without* the bank's configured
`retainTags`, while `MemoryService::<SqliteStore>::retain` wrote it *with* them. Two
public retain paths, divergent answers, no test covering the difference. The
wrapper's own doc comment claimed `MemoryService` "never asks for anything
`put_vector`/`bank_vectors` lack" — the forwarding table contradicts it.

This is chapter 6's "avoid dynamic dispatch when you control the concrete types",
and the vtable was never the real cost. The real cost was that a hand-written
forwarder is a place to forget a method. The fix is a blanket
`impl<T: Store + ?Sized> Store for &T` in `store.rs` and **deleting** `StoreHandle`
— which removes the `dyn`, makes full forwarding structural, and makes the doc
comment true, by deletion rather than by vigilance.

The `embed` feature is off by default, so this could not fire in the published
default build. It is recorded anyway: it was reachable, and silent divergence
between two public retain paths is the failure class worth removing rather than
documenting.

### 22.2 The MCP handlers bypassed the crate's own blocking discipline

Blocking rusqlite work must not run on a tokio worker. If every worker is parked,
the graceful-shutdown future can never be polled and the process stops answering
SIGTERM — `src/api.rs`'s helper documents that exact failure, and the REST routes
use it at 5 call sites.

`src/mcp.rs` used it **zero** times. Four `async fn` handlers — `call_tool`
(`:614`), `list_resources` (`:651`), `read_resource` (`:666`), `complete` (`:723`)
— call sync store-touching methods (`call_scoped`, `list_scoped`, `read_scoped`)
inline.

This reaches a real worker, which I did not take on faith: rmcp 3.5.0's
`src/handler/server.rs:207` is a bare
`self.call_tool(request.params, context).await?` with no `spawn_blocking` and no
dedicated thread, and the HTTP mount (`mcp_http.rs:85-98`, `Server::over(...)` on
the same `Server`) is served under `#[tokio::main]` — a multi-thread runtime. The
stdio path is affected more mildly, since a stdio client is serial; the hazard is
`/mcp` and `/mcp/{bank}` under concurrent clients.

**MCP was the sole gap.** Every REST route was already covered.

### 22.3 The audit's verdict on the rest of the crate

Clippy is clean on `--all-targets --all-features --locked -- -D warnings`. The five
default lint groups are denied in `Cargo.toml`; `pedantic`/`nursery` are off by a
documented decision (~263 findings, mostly naming and docs), which is chapter 2.4's
"you understand why and you document why". **Zero `#[allow(...)]` anywhere in
`src/` or `tests/`.**

**Chapter 4 is the strongest part of the crate.** `ApiError` → `StoreError` is a
thiserror hierarchy with `#[error(transparent)] #[from]`; the library is
anyhow-free with `anyhow` confined to binary-side modules; `http_error` is a single
classification point whose `_` arm is *exactly* the storage path, so one
`tracing::error!` covers both HTTP and MCP. **Zero bare `.unwrap()` on any non-test
line, crate-wide** — the AGENTS.md rule actually holds. Errors are test-validated,
including a dedicated `LockPoisoned` suite across four store methods.

**Chapter 9 primitives are all correct:** no `Rc`/`RefCell`/`Cell`/`static mut`/
`thread_local!` anywhere in `src/`; `std::sync::LazyLock` (the thread-safe one) for
the regex and synonym statics; `OnceLock<Mutex<Embedder>>` for ONNX, `Mutex`
because `embed` takes `&mut self`; mutex poisoning becomes a typed error rather
than an `unwrap`, and a poisoned lock is *refused* rather than served from.

Several things that read as error-swallowing in a grep and are not:
`hooks.rs`'s silent catches (required by the never-fail contract),
`doctor.rs:fold_wal`'s `let _ =` on a PASSIVE checkpoint ("a checkpoint that did
not run is not a health finding"), `paths.rs:341`'s best-effort temp cleanup on a
path that already returns the real error, and `doctor.rs:249`, where an integrity
failure is returned as `Some(Err(why))` and reported as `unreadable`.

Also reported and **not** changed: two adjacent `pub` fields in
`src/recall.rs` carry doc comments that give opposite guidance, and the crate's own
test `a_unit_weight_on_an_inverted_stream_is_a_knife_edge_not_a_wash` refutes one of
them. Two hundred-plus lines of measured rationale live on public fields where
`docs/RERANKING_PLAN.md` and `docs/EXCEED_PLAN.md` would hold them, and the
disagreement between the two fields is the evidence that the channel is where this
content goes stale. A doc comment is documentation of *what*; that material is *why*.

---

## 23. v0.5.0, and a quota mistake I made while cutting it

Published 2026-09-29T20:37:13Z, built **on this machine** via
`scripts/build-release.sh`, not by GitHub Actions.

| | |
|---|---|
| Assets | `memory-wire-linux-x86_64.tar.gz` 3,978,654 B · `memory-wire-linux-aarch64.tar.gz` 3,503,968 B |
| Binary | 9,023,808 B (8.60 MiB), `DT_NEEDED` = 3 (`libgcc_s`, `libm`, `libc`) |
| Gate at the tag | 474 tests / 0 failed, clippy `--all-targets --all-features -D warnings` clean, `cargo doc` 0 warnings |
| Installed-from-URL binary | byte-identical to the cross-compiled artifact and to the uploaded tarball |

**First release to carry a Linux aarch64 asset.** `v0.4.0` shipped
`linux-x86_64` only, so ARM Linux users could not install at all. The macOS gap
is unchanged and was never closable from here: `libsqlite3-sys` links
CoreFoundation, so a macOS binary needs Apple's SDK. The script skips both macOS
targets with that reason and then **refuses to publish an incomplete set** rather
than shipping a partial release silently — which is what happened, and
`--only "linux-x86_64 linux-aarch64"` made the subset an explicit decision.

### 23.1 I spent Actions minutes I was told not to, by disabling the wrong workflow

The instruction was explicit: build here because the quota is exhausted. I
disabled `ci.yml` before pushing the tag — and `ci.yml` was already disabled from
the v0.4.0 cut. The workflow that actually fires on `push: tags: ['v*']` is
`release.yml`. My confirmation query filtered on `name=="CI"`, matched nothing,
and I read that empty result as "already disabled" rather than as "I asked about
the wrong thing." The tag push queued run `36625855201` across four jobs.

I cancelled it; it settled `completed / cancelled` after roughly two minutes in
flight. Some minutes were spent. Two lessons, both now mechanical: `gh workflow
list` hides disabled workflows, so absence is not confirmation; and a state check
that returns empty must be treated as a failed check, not a passing one.

Both workflows are `active` again. The assets came from the local script, which
consumes no Actions minutes.

### 23.2 A published figure was wrong, and I had been quoting it

The README claimed a **10,144,032 B** binary and a **4,039,811 B** download. The
actual published v0.5.0 asset is **9,023,808 B** and **3,978,654 B**.

The 10,144,032 figure was a *local* `cargo build --release` measurement taken
after the HTTP MCP work — and it never matched a published asset, because
`v0.4.0` was cut *before* that work landed and shipped 8,872,000 B. So a number
that had been in the headline of the README for a release described an artifact
no user could download. Corrected to the measured asset throughout, and the
"the working tree is ahead of the release" banner is retired: `HEAD` **is** the
`v0.5.0` tag.

Also corrected in the same pass: the README said `build-release.sh` "builds all
four targets" and told a reader to `rustup target add
x86_64-apple-darwin aarch64-apple-darwin`. It skips both macOS targets, for a
reason it prints. The historical per-build evidence elsewhere in this file is
left as measured.

### 23.3 Verified live from the published URL, not from the tree

Installed through `curl … | sh` with `HOME`, `XDG_DATA_HOME` and
`MW_INSTALL_DIR` all sandboxed, so it could not wire the real agent hosts or
overwrite the v0.4.0 binary in `~/.local/bin`.

- `releases/latest` resolved to `v0.5.0`; checksum verified before install.
- The installer **printed the scan** and `--hosts claude-code` wired exactly that
  one host: 5 hook refs in `.claude/settings.json`, and `codex` / `cursor` /
  `opencode` configs all still absent.
- The home view is content-first (bin, description, server state, bank, store),
  not a route map.
- `connect --list` from the *installed* binary reports `claude-code wired=yes`
  and the rest `wired=no`.
- Cold `tools/list` on `/mcp` with no `initialize` and no session header returned
  the 4 tools — stateless, as shipped.
- `resources/list` on `/mcp/demo` returned `memory://demo/<id>`; on `/mcp` it
  returned `[]`, correctly, because that endpoint serves the *default* bank and I
  had retained into `demo`. A call naming `bank: "other"` on `/mcp/demo` was
  refused: `pinned to demo by this endpoint; refusing other`.
- `x-total-count: 1` on the list route, with the default body unchanged.
- `prompts/list` returns `memory_historian`; `resources/templates/list` is empty
  by design.
- After SIGTERM the WAL was folded (0 sidecars). `connect --uninstall` removed the
  binary and pruned all 5 hooks.

**One check failed and the reason is not data loss.** The database is not
byte-identical after `--uninstall`, where it was for v0.4.0. `connect --uninstall`
opens the store, and SQLite folds the WAL into the main file on close, so the
bytes change. The *data* is intact: a server started on the same file afterwards
recalls the retained memory. Worth stating precisely, because "byte-identical"
and "no data loss" are different claims and only one of them is true here.

Three of my own verification errors along the way, all mine and none the code's:
I compared the installed binary against `target/release/memory-wire` (a stale
10.5 MB host build) instead of the cross-compiled path; I posted retain to
`/banks/:id/memories` when the route is `/banks/:id/retain`, so an empty recall
looked like a fault; and I called `resources/list` on the wrong bank. Each was
diagnosed before being reported, which is the only reason none of them became a
false claim in a document.

---

## 24. omp added as a seventh host; two integration defects found by running things

### 24.1 What landed

`Host::Omp` in `src/connect.rs` — config `~/.omp/agent/mcp.json`, entry
`{"type":"stdio","command":<abs path>,"args":["mcp"]}` under `mcpServers`, added to
`IMPLICIT` because writing that key displaces nothing. Gate at the commit: 477 tests,
clippy `--all-targets --all-features -D warnings` clean, `cargo doc` 0 warnings. The
published `v0.5.0` predates this, so the binary installed on this machine
(2026-09-30) is a **local build ahead of the tag**, not a released artifact.

Verified live, not by fixture: `connect omp` wrote the entry while `$schema`,
`enabledServers` and all four foreign servers stayed byte-identical; a second run
reported `already-wired`; and `omp` was then run and asked to enumerate its tools, which
returned `memory_wire_memory_retain`, `_recall`, `_reflect`, `_bank_config_get`. OMP
namespaces MCP tools by server name — **no document mentioned this before**.

`enabledServers` was investigated rather than assumed. OMP's own schema
(`can1357/oh-my-pi/.../mcp-schema.json`) defines it as an allowlist that *overrides an
`enabled: false` flag*, with the real denylist being the separate `disabledServers` — so
an entry with no `enabled: false` is enabled by default. The tool listing is the proof.
Leaving that key byte-identical was correct.

### 24.2 UNRESOLVED: the published binary size is not reproducible

| build | size | `DT_NEEDED` |
|---|---|---|
| published `v0.5.0` asset | 9,023,808 B | 3 |
| `cargo build --release --locked --target x86_64-unknown-linux-gnu` (the documented command, per `scripts/build-release.sh:151`) | 10,604,776 B | 3 |
| `cargo zigbuild --release --target x86_64-unknown-linux-gnu` | 8,609,792 B | 4 (`libpthread`, `libdl`) |

The only source change since the `v0.5.0` tag is `src/connect.rs` — one enum variant and
three tests, which cannot account for 1.5 MB. The release run printed
`Finished in 0.34s`, i.e. it reused a cached artifact whose provenance I could not
reconstruct. Rebuilding the tag in a clean worktree with the documented command is the
next step and has **not** been done.

**Consequence, stated plainly:** the README's "8.6 MiB binary" is a true claim about a
specific downloadable artifact and a **false** claim about what our documented build
command produces. It is left standing rather than corrected to 10.1 MiB because the
correct answer is not yet known — averaging two unexplained numbers would be worse than
naming one. §3 of `docs/INTEGRATION_PLAN.md` owns the diagnosis.

### 24.3 Two defects in our own integration, both found by running rather than reading

**The hook endpoint is a silent-misroute hazard.** `paths::endpoint()` is
`$MEMORY_WIRE_URL` or `http://127.0.0.1:8888`, and the hooks call it over HTTP
(`src/hooks.rs:92`). On this machine **8888 is the Hindsight HTTP API 0.10.2** on
uvicorn, not memory-wire. A hook with no env var therefore POSTs to Hindsight, which
404s `/banks/{bank}/recall`, and the never-fail contract swallows it: the hook returned
the preamble and **no memories, and no error**. `memory-wire daemon` handles the same
collision correctly — it distinguishes "busy and it is us" from "busy and it is a
stranger" and refuses rather than clobbering — so the fix has a working model to copy.

**The daemon and the hooks disagree about where the server is.** `daemon start --addr X`
records X and `daemon status` reports it from the state file; the hooks read neither.
Demonstrated: daemon healthy on 8899, `hook session-start` with no env var → preamble
only. A user following the daemon's own advice gets a server their hooks cannot reach.

Neither is fixed here. Both are Phase 0 in `docs/INTEGRATION_PLAN.md`, and the canonical
port is a user decision — 8888 is Hindsight's on this machine and moving our default is a
breaking change.

### 24.4 Codex has context but no capability

`~/.codex/config.toml` configures MCP by `url`; `connect` writes only `hooks.json`, and
`Host::Codex` is `Style::Claude`. So a Codex user gets memory injected and cannot call a
single tool. We now serve stateless HTTP MCP at `/mcp`, which is exactly that shape — this
was recorded as "not recommended" in `INTEGRATION_GAPS.md` before HTTP MCP existed, so
that verdict is stale.

### 24.5 An unexplained hermes detail

`~/.hermes/plugins/agentmemory/` exists while `config.yaml` reads
`memory.provider: agentgateway`. A provider directory's name must equal
`memory.provider`. These do not, and the discrepancy is unresolved. hermes stays out of
the implicit set; the honest reason is that we do not understand what holds the slot, not
only that it is a competitor.

## 25. The published Linux asset has a glibc floor, and the VPS install found it

Section 16 recorded the toolchain as a reason to distrust toolchain-specific
findings. This is the reverse: a claim that had held through every previous
release, falsified by installing on a second machine.

### 25.1 What failed

`vps-ssh.ishanparihar.com` is Ubuntu 22.04.5 LTS, glibc **2.35**. The published
`memory-wire-linux-x86_64.tar.gz` from v0.5.0 is 9,023,808 B, `DT_NEEDED` = 3,
checksum verified by the installer — and refuses to start:

```
$ memory-wire --version
/home/ishanp/.local/bin/memory-wire: /lib/x86_64-linux-gnu/libc.so.6:
version `GLIBC_2.39' not found (required by /home/ishanp/.local/bin/memory-wire)
```

The build host runs glibc **2.44**. So the release assets have a hard floor of
**glibc ≥ 2.39** — which excludes Ubuntu 22.04 LTS, still a supported release, and
Debian 12. The README claimed "any glibc box"; that was false, and the three
`NEEDED` entries are what made it look true: the *count* was always right, and
the *version requirement* was never checked.

This is the same failure shape as F1/F2 in `docs/INTEGRATION_AUDIT.md` — a
plausible claim that only a second machine could disprove — and the same shape as
the port-default defect: a single documented value nobody exercised.

### 25.2 The remedy, measured

`x86_64-unknown-linux-musl`, built with the already-installed musl target:

| | `linux-x86_64` (published) | `x86_64-unknown-linux-musl` |
|---|---|---|
| Size | 9,023,808 B | 10,783,976 B (+19.5%) |
| `DT_NEEDED` | 3 | **0** |
| Link | dynamic, `pie` | `static-pie`, no interpreter |
| Runs on glibc 2.35 | **no** | **yes** |
| Test suite on that target | — | **477 passed, 0 failed** |

Verified on the VPS itself, not inferred: `memory-wire 0.5.0`, `statically linked`,
`serve` on 127.0.0.1:8899 answered `ok`, and a retain/recall round-trip returned
the stored row. The full 477-test suite passes when compiled for the musl target,
so this is a sound binary rather than one that merely starts.

**Not yet published.** `scripts/build-release.sh` lists only
`linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64`, so no musl asset exists
in any release and the installer, which derives `ASSET="$BIN-$TARGET.tar.gz"` from
the detected platform, will always fetch the gnu build and fail the same way on
old glibc. Publishing a musl target and teaching the installer to prefer it below
the floor is the fix, and it is a release decision rather than a code fix.

### 25.3 The port, and the two questions it answered by measurement

Hindsight's corpus came across with its shape intact, which the serving path cannot
do and this proved rather than assumed:

- **472 documents → 710 memories, 0 failures.** `created_at` spans **10 real
  days** (2026-09-20 → 2026-09-29). Over HTTP this would have collapsed the whole
  history onto one instant, silently, with nothing in the data to reveal it.
- **Losslessness is proven, not asserted:** reconstructing all 472 documents from
  their stored chunks is byte-identical to the export, **0 mismatches**, 18 of them
  split at turn boundaries.
- **Chunk granularity was decided against a measurement.** Per-turn splitting gives
  **14,315** memories — the 18 oversized documents hold 13,863 turn bodies, ~370
  characters each, mostly assistant mid-thought. Size-bounded groups of whole
  turns give 710.

One claim in the importer's own docs was wrong before it was committed: it reported
sizes as "characters" when `str::len()` counts **bytes**. The corpus carries 44,342
bytes of multi-byte UTF-8 across 6,355,408 code points, so the totals differed by
exactly that. Slicing was always lossless; the label was not. Corrected in the
tool and here, with the old wording named.

### 25.4 Two premises that did not hold

Stated because acting on either would have wasted the work:

- **agent-memory had no data to migrate.** No `state_store.db`, `preferences.json`
  read `lastAgent: null, lastAgents: []`, port 3111 answered 404 on every path, and
  nothing agentmemory-owned had been written in 30 days. So the hermes half was
  rewiring, not a port.
- **The VPS had no agent-memory at all.** A system-wide `find / -xdev` for
  `*agentmemory*` returned nothing and the npm global root was empty. That half
  was a fresh install, not a replacement.

### 25.5 What is now true on this machine

`agentmemory` is gone: three processes stopped (the `npm exec` wrapper needed
`SIGKILL` and left an orphan that needed a second signal), and
`~/.hermes/plugins/agentmemory`, `~/.agentmemory` and
`~/.local/share/agentmemory` removed. `hermes` resolves
`memory.provider: memory-wire` and loads `MemoryWireProvider` from
`~/.hermes/plugins/memory-wire`, implementing **6/6** of the loader's required
methods — re-verified *after* the old plugin was deleted, so the cleanup did not
break the replacement. `OMP`'s `memory.backend: hindsight` binding is removed from
`~/.omp/agent/config.yml`; a fresh `omp -p` session reports the four
`memory_wire_memory_*` tools and no longer opens a connection to 8888.

Backups: `~/hermes-pre-memorywire-20260930/` (config, plugin, `~/.agentmemory`),
`~/omp-pre-memorywire-20260930/` (config, mcp.json), and
`~/hindsight-export-20260930/` (472/472 documents with `SHA256SUMS`).

OMP keeps *tools* but loses *automatic injection*: its native `memory.backend` slot
is closed to third parties, so memory-wire cannot occupy it. That is the honest
trade, and it was the user's call to make — recorded here because the change is
made, not because it was free.

### 25.6 Still open

Hindsight itself is still running: `ghcr.io/vectorize-io/hindsight:0.10.1` with
Postgres in the `hindsight-data` docker volume, on 127.0.0.1:8888. Stopping it
needs a sudo password I do not have, so removal is the user's command to run; the
exact sequence is in the handoff. Nothing writes to it any more — both harnesses
that referenced it have been rewired — so the port is now serving a corpus nobody
will add to, and the export is verified complete.

## 26. v0.5.1: `doctor` was asserting a history that had not happened

Three defects, all found by running the tool against the real store rather than by
reading it, and all in the same area: what a hook resolves to, and what `doctor`
says about it.

### 26.1 The legacy-bank warning counted the wrong table

`doctor` warned when a directory's bank name had changed and a bank of the old
name existed, and told the user that bank "is where memories written before the
switch were kept". The check was:

```sql
SELECT COUNT(*) FROM banks WHERE id = ?1
```

`banks`, not `memories`. A `banks` row is created on connect and by `retain`, so
its presence says a bank was named at some point, not that anything was written
to it. Measured on the real store: the legacy-named bank `memory-wire` held **0
rows** while **710** memories sat in bank `omp`, so the warning named the wrong
bank and promised a history that had not happened. A user following that sentence
would open an empty bank and conclude memory-wire had lost their data.

The doc comment ten lines above the query already stated the correct rule — "a
different name with no bank behind it is not an orphaned memory" — and the query
did not implement it. It now counts memories, and reads every bank in one query
that a second finding also needs. Four tests cover it; the one that matters is
`a_legacy_bank_row_with_no_memories_should_stay_quiet`.

### 26.2 The finding that was missing

`doctor` printed `banks 3` and `memories 710` on adjacent lines and never joined
them. A store holding 710 memories with a hook resolving to an empty bank is a
working install that recalls nothing, and nothing on screen said so — the same
silent-empty-recall shape as the port-8888 collision in §25. It now reports:

```
finding    bank `ishan-parihar-memory-wire` holds no memories; `omp` holds 710.
A hook here resolves to `ishan-parihar-memory-wire` and will recall nothing. Reach them with
`--bank omp`, or set MEMORY_WIRE_BANK=omp.
```

Read-only like every other finding, and silent when the resolved bank has
memories or when no bank has any.

### 26.3 `connect --bank`, and why it is a flag and not an `env` block

I recommended, before checking, that the fix was to set `MEMORY_WIRE_BANK` in each
harnessed host's config. The resolution ladder does honour it — `resolve_bank_with`
reads `env_bank()` at step 2, ahead of the git remote — but it reads the **process
environment**, and whether a host propagates a JSON or TOML `env` key into a hook
it spawns is per-host and undocumented. Claude Code's `settings.json` has an `env`
key; that is verified for one host and not for `codex` or `copilot-cli`, and a
config key that silently does nothing is the same failure as the
`recallSynonyms` dial that reached nothing.

`connect --bank <id>` bakes `--bank` into the hook command it was going to write
anyway. It is already step 1 of the ladder, it works identically on all three
hooked hosts, and it depends on nothing outside this binary. Both the path and the
bank are shell-quoted. Absent by default, and a blank value writes no flag.

### 26.4 Unresolved

- One test failure observed once in the `--bin memory-wire` crate under a full
  `cargo test --locked` run, at loadavg 22 on 24 cores. It did not recur in ten
  subsequent runs (six bin-only, four full-suite) and the failing test was not
  named before it passed again. **Not diagnosed.** It is not the known
  `tests/daemon.rs` 5-second readiness assertion, which is load-sensitive by
  design at loadavg 200+.
- `Cargo.lock` had to be re-synced with `cargo update --offline` after the version
  bump, which is §8.6 recurring: `--locked` refuses to fix a lock that disagrees
  with `Cargo.toml`, and the stale binary then reports the old version.

## 27. A harness sweep, and the two gaps only running it could find

Every host was exercised against the live server and the real 710-row corpus,
not against fixtures: each hook command was read out of that host's own config
and run, each MCP entry was launched as the host would launch it, and hermes was
loaded through hermes' own loader. Two implementation gaps surfaced that reading
the code had not.

### 27.1 The hooks never read the daemon's address (`INTEGRATION_PLAN.md` P0.1)

Found live: a memory-wire daemon 7 hours into serving `palimpsest.db` on
`127.0.0.1:18899`, while every hook POSTed to `127.0.0.1:8888`, where nothing was
listening. `hook prompt` returned **0 bytes and exit 0** — the never-fail contract
behaving correctly for a failure, which is why nothing said so.

`paths::endpoint()` was `MEMORY_WIRE_URL` else the default port. It now resolves
in three steps: an explicit `MEMORY_WIRE_URL`, then the address a running daemon
recorded in `serve.json`, then the default. Ordering is argued in the code: a
person's explicit URL outranks a file, and a recorded daemon outranks the default
because it is evidence a server was started where the default is only a guess. A
stale `serve.json` costs a refused connection, which is what the default would
have cost anyway, so the change can lose nothing.

The resolution is a pure `endpoint_from(url, state_path)` so all four rules are
testable without touching the process environment — `cargo test` shares one
process across parallel threads, and my first attempt at these tests set
`XDG_DATA_HOME` and `MEMORY_WIRE_URL`, which raced the suite and broke an
unrelated test. Five tests. The existing port-literal test now asserts
`default_endpoint()`, because "the default" and "the endpoint to use" are no
longer the same question.

### 27.2 `--bank` reached the hooks but not the MCP argv

Measured on all three stdio hosts: `resources/list` returned **0**, always. The
four tools take `bank` as an argument and MCP's `resources/list` takes no
parameters at all, so over stdio — which has no URL to read a bank from — the
whole resources surface was permanently empty. With `--bank omp` in the argv the
same call returns 100 `memory://omp/…` entries, and a `tools/call` naming a
*different* bank still succeeds: it is a default, not a lock. `connect --bank`
now writes it into the MCP argv as well as the hook commands.

`codex` is deliberately left alone. Its MCP is a `url`, and the HTTP mount
**pins** the bank from the path — verified, `/mcp/omp` refuses `bank: other`
rather than silently preferring. Pinning a multi-bank user would be a
regression traded for a browsable resource list, so codex keeps `/mcp` and an
empty `resources/list`.

### 27.3 What the sweep found that was not a gap

Four were my test's fault and are recorded because each would have read as a
product defect: codex hooks live in `.codex/hooks.json`, not `config.toml`;
copilot's in `.copilot/settings.json`, not `github-copilot/hooks.json`;
opencode stores `command` as an argv array while cursor and omp use
`command` + `args`; and the write hooks require `transcript_path` and correctly
decline without one. The last one is a hook handed nothing, and inventing a
memory from an empty payload would be noise.

### 27.4 Damage I caused and repaired

Cleaning up 19 probe rows, I matched on `content LIKE '%sweep-%'` and deleted
**22**. Three were real corpus rows containing the word "sweep" from earlier
conversations of my own — `project:kosmos`, `project:mindstrata` and
`project:the-undercurrent`. Restored from the pre-cleanup backup with their tags;
`memories` and `memories_fts` are both 714, `integrity_check` is `ok`, and
"in backup not live" is exactly the 19 probes. A looser pattern than the data
deserves is the lesson, and the dry run I *did* run counted rows without
reading them.

### 27.5 Per-host verdicts

| host | mechanism | result |
|---|---|---|
| claude-code | 5 hooks | read 1256 / 4836 bytes, all 3 writes landed |
| codex | 5 hooks + HTTP MCP url | same, and `mcp_servers.memory-wire` present |
| copilot-cli | 5 hooks | same |
| cursor | MCP stdio | 4 tools, 4/4 annotated, retain→recall, 100 resources |
| opencode | MCP stdio | same |
| omp | MCP stdio | same, tools namespaced `memory_wire_memory_*` to omp |
| hermes | `MemoryProvider` plugin | 6/6 methods, `is_available()` true, 4 tool schemas |

Daemon: second start refused with exit 1 and left the running one alone; status 0
while serving and 1 while not; `doctor --strict` 0; stop removed the state file;
restart came back `ok` and the hooks followed it, 4752 bytes.

## 28. omp and pi are two harnesses, and the injection API is not MCP

### 28.1 `pi` was a whole host we did not support

Asked to build a native plugin for "pi and omp", I checked whether `pi` was
omp's legacy name. It is not: `pi` is a **separate harness**, `/home/ishanp/.local/bin/pi`
v0.87.1, a 111-byte bash wrapper around `mise x pi`, with its own `~/.pi/agent/`
tree. `omp` is `/home/ishanp/.local/bin/omp` v18.3.0, a 275 MB single-file ELF.
Both are installed here; memory-wire supported neither natively.

The omp binary contains `T.omp || T.pi` — an explicit `.omp`-prefers-`.pi`
fallback — which is why the two were previously conflated.

### 28.2 The two harnesses discover extensions differently

- **omp**: flat `.ts` files in `~/.omp/agent/extensions/*.ts`
- **pi**: `~/.pi/agent/extensions/<dir>/index.ts` (agentmemory's own adapter says
  so in a comment: "pi auto-discovers `~/.pi/agent/extensions/*/index.ts`")

### 28.3 The injection mechanism, and how it was found

Not from the omp binary, which required a lot of guessing. The answer came from
**agentmemory's working extension**, `_audit/agentmemory/integrations/pi/index.ts:335`:

```ts
pi.on("before_agent_start", async (event, ctx) => {
  const prompt = event.prompt;
  const results = await recall(prompt);
  return { systemPrompt: [event.systemPrompt, TOOL_GUIDANCE, recallBlock]
                         .filter(Boolean).join("\n\n") };
});
```

Returning `{ systemPrompt }` **replaces** the system prompt, so an implementation
that forgets to re-include `event.systemPrompt` silently erases the harness's own
instructions. `before_agent_start` is present in the omp 18.3.0 binary (11
string occurrences), so the pi contract transfers. Their note describes it as
"recall on agent start, capture on agent end" against a REST API — the same shape
we need.

A methodological note, because it cost real effort: my first pass at the event
list used `grep -xE` over `strings` output, which silently dropped
`before_agent_start` and `tool_result` because they appear inside longer strings
rather than alone on a line. An exact-match filter over a bag-of-strings search
is the wrong tool; substring counting is correct.

Also established and worth keeping: the omp binary **embeds its own
documentation set** (`extensions.md`, `hooks.md`, `memory.md`,
`extension-loading.md`, `skills/authoring-extensions.md`), and its native
`memory.backend` slot is closed to third parties — backends are bundled modules
inside `@oh-my-pi/pi-coding-agent` with no `registerMemoryBackend` symbol. MCP
remains the only tool surface for both harnesses; the extension adds **injection**
on top of it, which MCP-only could never provide.

### 28.4 VPS_HOST is on 0.5.1, and it exposed a defect in `doctor`

Deployed 0.5.1 as a static musl build (10,793,320 B, `NEEDED=0`) to
`VPS_HOST`, preserving the running server's exact argv including its `--db`.
A `systemd --user` unit `memory-wire.service` owns the process
(`Restart=on-failure`, `MemoryMax=128M`, `enabled` + `active`) and respawned it
after my own start attempt, which is how I learned it exists. `daemon status`
correctly reports exit 1 there: the host uses systemd, not `memory-wire daemon`.

**`doctor` inspects the wrong file when the server was started with `--db`.** On
VPS_HOST the live server serves `hermes.db` (7,811,072 B) while `doctor` reports
`memory.db` (11,767,808 B, 1,684 memories) — two different files. So the
diagnostic confidently described a store nothing is serving, and its headline
counts (banks 2, memories 1684) are not the live corpus (7,459 rows across 7
banks). This is the same failure class as the bank-mismatch defect fixed in 0.5.1:
a diagnostic that reports something true and irrelevant. Not fixed here; recorded.

Two of my own probe methods were wrong on that host and both would have read as
product faults: `pgrep -f "memory-wire serve"` matches the invoking `bash -c`
command line, and `ss -ltn | grep 8888` returned nothing while a server was
bound. The first is the self-match already recorded for this project; the second
means the port must be checked with `lsof -i :8888` or `ss -ltnp`.
---

## 29. The musl asset shipped but the installer could never reach it

**§25 recorded the glibc floor as a property of the published asset. This is the
other half: the floor was discovered, a static build was made and published, and
the install path still could not use it. A fix that ships an artifact nothing can
install is not a fix.**

### What was wrong

`install/get-memory-wire.sh` computed `ASSET="$BIN-$TARGET.tar.gz"` from
`TARGET="$os-$arch"` and never mentioned musl. `v0.6.0` publishes
`memory-wire-linux-x86_64-musl.tar.gz` beside the gnu asset, and it is verified and
runnable — `DT_NEEDED` = 0, static-pie. On a host with glibc below 2.39 the
installer therefore downloaded the gnu asset, verified its checksum, wrote it to
`~/.local/bin`, printed `installed memory-wire-linux-x86_64`, and exited 0. The
binary failed on first execution with ``version `GLIBC_2.39' not found``.

There is no test for the installer at all, which is why this shipped: nothing in
the gate executed `install/get-memory-wire.sh`.

### Why a version parse was rejected

The obvious fix reads `ldd --version` and compares. That is a version comparison
in a locale-dependent text format answering a question the executable answers
exactly. The installer instead **runs** each candidate — `--version`, against the
staged copy in `$TMP`, before anything is allowed near `$BIN_PATH`. The probe
must precede the `mv`: once an unusable binary is at the install path it is
indistinguishable from a good one.

### What shipped

- `CANDIDATES` is `$TARGET`, plus `$TARGET-musl` for `linux-x86_64` only.
  `scripts/build-release.sh:49` builds `linux-x86_64-musl` and **no**
  `aarch64-musl`, so the extra candidate is added where one exists and never by
  appending `-musl` to whatever `$TARGET` happens to be.
- Candidates are tried in order; the first that starts is installed. The gnu
  asset stays first everywhere, so a healthy host takes the path it always did
  and prints the lines it always printed.
- A `.sha256` **mismatch still aborts** for a fallback candidate too. A corrupt
  musl tarball is a corrupt tarball, not a reason to try something else.
- If every candidate fails, the error names both candidates, the probe's actual
  stderr, `glibc >= 2.39`, and the `MW_LOCAL_ASSET` escape hatch.
- `MW_LOCAL_ASSET` also accepts a **directory** mirroring the release layout. A
  single file cannot express "gnu fails, musl works", so without this the
  fallback is untestable offline. A plain file behaves exactly as before.

### Measured, on the host that motivated it

VPS_HOST, Debian 12, glibc 2.36, x86_64 — real `curl` from GitHub, real
downloads, no fixtures:

```text
downloading …/v0.6.0/memory-wire-linux-x86_64.tar.gz
checksum ok
  memory-wire-linux-x86_64.tar.gz does not run on this host:
    /lib/x86_64-linux-gnu/libc.so.6: version `GLIBC_2.39' not found
downloading …/v0.6.0/memory-wire-linux-x86_64-musl.tar.gz
checksum ok
installed memory-wire-linux-x86_64-musl -> /home/VPS_USER/.local/bin/memory-wire
version 0.5.1 -> 0.6.0 (upgrade)
```

Result on that host: **0.6.0, 9,218,992 B, `DT_NEEDED` = 0**, the systemd unit
byte-untouched, `hermes.db` unchanged at 7,811,072 B, and `GET /health` answering
`ok` *during* the swap.

### Replacing a binary that is running

Verified rather than assumed, and the result decided the design: `mv` over a
**running ELF succeeds** on this kernel — `rename(2)` does not return ETXTBSY, and
the live process keeps its old now-deleted inode. So the install needs to stop
nothing. `ETXTBSY` is real but it belongs to `execve`/`open`-for-write, not to
rename.

That is why version skew is a **warning** and not an automatic restart: the
installer names the running pid, the version it is still serving, and the command
— and then leaves it alone, because that process may be under a supervisor the
script cannot introspect. On VPS_HOST it is a systemd user unit, so the restart
was done by hand.

### The version report

`OLD_VER` is read from the existing binary's `--version` **before** the `mv`, and
only if it matches `^[0-9][0-9.]*$` — without that guard a banner carrying no
version yields the program name as the version, which is what the first smoke
test did. Comparison is `awk`, already assumed present. The four cases:
`first install`, `upgrade`, `no change`, `DOWNGRADE`.

Known limit: a pre-release suffix is truncated, so `0.6.0-rc.1` compares as
`0.6.0`. Fine for a published tag, wrong for a release candidate.

### The test, and a flake that was mine to find

`tests/installer.rs` is new — the first test this installer has ever had. Five
tests, real `sh`, real `tar`, real tarballs, no network: the fallback is chosen;
the gnu asset still wins and `-musl` never appears in the output; every candidate
failing names the floor and writes no binary; all four version cases; and a
running server is reported by pid and **not** stopped.

Teeth were demonstrated, not asserted: deleting the musl branch makes 2 of the 5
fail; restoring makes them pass. The control test stayed green throughout, which
is what makes it a control.

**The builder reported 527 passed / 0 failed. My own run had `installer` at 4
passed / 1 failed.** Roughly 25% of runs, parallel-only, 6/6 clean under
`--test-threads=1`, failing at `tests/installer.rs` in the *fixture* with
`Text file busy` — the spawn of the stand-in server, before the installer runs.
600 sequential copy→rename→exec iterations on tmpfs never reproduced it, so it is
contention in the test harness rather than in the installer. Fixed with a bounded
retry on ETXTBSY in the fixture only; **20/20 clean after**. The product path was
never implicated, and the retry is documented as a harness artifact at the call
site so it is not mistaken for tolerance of a real failure.

Gate after the fix, run here and not quoted from the builder: **527 passed, 0
failed**; `cargo clippy --all-targets --all-features --locked -- -D warnings` exit
0; `cargo doc` exit 0.

The +43 tests between the 0.5.1 gate and here are four real commits, including
`b531a22` (the pi/omp extension host) — not a phantom count.

### A retraction: the VPS_HOST bank split is not what I first called it

I reported the seven banks in `hermes.db` as a blocker requiring the user's
consolidation decision, on two grounds. **Both grounds were wrong**, and I had
asserted them without measuring.

**"Something is actively writing, so merging is unsafe."** Nothing was writing.
The open `hermes.db-wal` fds are SQLite holding its own file open, not evidence
of traffic; the decisive measurement is the newest row, `2026-09-30T04:46Z`
against a clock reading ~15:36Z — **about eleven hours idle**. I read an open file
descriptor as an active writer, which is the same class of error as reading an
empty `grep` window as an absent key earlier in the same session.

**"The corpus is split with no obvious right bank."** The banks are not fragments
of one corpus. Read, they are successive stages of a pipeline:

| bank | rows | shape of a row |
|---|---|---|
| `hermes-observations` | 1052 | `[2026-07-30T23:24:17Z] conversation: …` — raw transcript |
| `hermes-memories` | 661 | `LESSON: …` — distilled from those transcripts |
| `hermes-concepts` | 102 | `Concept: Google Storage Free Tier — current_usage=135%` |
| `memory-wire` | 726 | plugin/architecture notes, unrelated in origin |

Consolidating these would put a raw observation next to its own distillation next
to the concept extracted from it — flattening a deliberate hierarchy, not repairing
a mess. The row *counts* differ because the stages differ, not because rows were
scattered.

So the correct action is to leave them alone, and that is a conclusion rather than
a deferral. What remains true is the original diagnosis: a hook in a directory
whose git remote derives `ishan-parihar-reddit-httpx` recalls nothing, `doctor`
says so, and the two remedies it names are the only two — `--bank`, or
`MEMORY_WIRE_BANK`.

The underlying limitation is worth naming rather than leaving implied: **recall is
per-bank, and there is no cross-bank query.** A user whose memory is staged across
`observations → memories → concepts` gets one stage per call. That is a product
gap, not a configuration error, and it is not fixable by choosing a bank.
## 30. v0.6.3 deploy: the musl fallback re-verified end-to-end on a live box

`v0.6.3` was cut and published 2026-10-07T23:48:51Z from the workstation with
`scripts/build-release.sh --only "linux-x86_64 linux-x86_64-musl linux-aarch64"
--upload v0.6.3`, with `ci.yml` and `release.yml` disabled around the tag push —
`gh run list` before and after showed no new run, so the cut billed no Actions
minutes.

Two installs, both the `curl | sh` path:

- **Local (Arch, glibc 2.44):** downloaded the `linux-x86_64` asset, checksum ok,
  probe passed, `memory-wire 0.6.3`. Installed with `--no-connect` and the hosts
  re-wired with `connect --bank omp` — the installer's wiring step passes no
  `--bank`, and this machine's surfaces are pinned to `omp`.
- **VPS_HOST (Debian 12, glibc 2.36, x86_64):** the gnu asset failed its probe
  with the real `GLIBC_2.39` message, the installer fell back to
  `memory-wire-linux-x86_64-musl.tar.gz`, and the installed binary reports
  `static-pie linked, statically linked` under both `file` and `ldd`. §29's
  fallback record, re-verified on `v0.6.3` by the unattended path itself.

The VPS `serve` (a `systemd --user` unit, `Restart=always`) was restarted
through that unit and answered `ok` on `/health`; bank `memory-wire` in
`hermes.db` held 1032 memories, newest 2026-10-08T00:05:57Z — the update touched
only the binary. One operational misread worth recording: the unit is user-scoped
(`systemctl --user`), so a system-scope `systemctl show` reports
`ActiveState=inactive` while the process runs — check the right scope before
concluding a service is unsupervised.

## 31. 2026-10-08 live-bank retrieval efficacy audit — pointer

An exhaustive operational audit of injection and retrieval across every wired
harness (OMP, pi, opencode, MCP, claude-code/codex hooks, cursor, hermes
provider, operant embedded provider) ran against the live banks with no
parameter changes. Full evidence, the 10-case graded recall battery, and the
ten-item gap register are committed in `docs/RETRIEVAL_EFFICACY_AUDIT.md`;
LongMemEval was not consulted. Headline measurements, all from the running
system: bank `omp` is 798 rows / 6.44 MB of which ~88% of bytes are one-time
Hindsight transcript imports (avg 8071c, max 34185c); the hook surface
injects 4848 bytes for a bare "Continue" (no composition, no caps) and a
6074-byte session-start preamble; the extension v2 composition demonstrably
converts "Continue" into the actual work being continued (top-2 gold); the
documented trading-notes polluter still ranks #1 for trading queries; the
current audit prompt itself ranked an unrelated cortex transcript #1 —
reproduced live, and recorded as the audit's own specimen. The graded case
table is the seed of the dev set the relevance-gating question requires.

## 32. 2026-10-08: v0.7.0 ships the uniform injection contract — measured before/after

The retrieval-efficacy plan (`docs/RETRIEVAL_EFFICACY_PLAN.md`) executed
end-to-end and shipped as `v0.7.0` (published 2026-10-08 from a local build,
`--only "linux-x86_64 linux-x86_64-musl linux-aarch64"`, both workflows
disabled around the tag push — no new Actions runs). Every number below was
read off the live banks, before and after, with the labelled battery committed
at `eval/relevance/` (never LongMemEval; the three-set discipline holds).

| measurement | before | after |
|---|---|---|
| `hook prompt` with a bare "Continue" | 4848 bytes injected | 1442 |
| `hook session-start` preamble+recall | 6074 bytes | 2265 |
| auto-injection battery: junk in top-5 | 4 of 9 cases | **1 of 9** (a cross-project turn row the label counts as junk) |
| auto-injection battery: gold at top | 5 of 6 | 5 of 6 (case H's gold is `transcript`-tagged by design: auto-excluded, still reachable in search — Y) |
| the audit's own pollution specimen (case B) | cortex 20-pools transcript at rank 1 | gone from top-5; the audit turn's real pair at rank 1 |
| headless `opencode run` retain | 1 miss in 2 | **10/10** (10-run probe, same GLM model) |

Corpus work, all reversible and snapshotted: 709 Hindsight transcript imports
and 57 session markers tagged (`scripts/retag_imports.py`, idempotent);
24 reminder-envelope turn rows + 1 test row deleted through the HTTP path.
Bank configs set: `recallMaxTokens: 1200` on `omp` and `memory-wire`, local
and VPS — an MCP call that omits `budget` now costs ~4.8 KB, not ~8 KB.

One measurement recorded as a null result: the marker producer (audit surface
#9) is characterized but unnamed — it execs the installed binary by absolute
path once per opencode session end; ten probe runs with a PATH shim logged
zero intercepts while ten markers appeared. v0.7.0 tags its output
automatically (`marker`), so its rows are out of every auto-injected block;
naming it remains open and does not block anything.

## 33. 2026-10-13: the external benchmark landscape mapped, and PrecisionMemBench measured once

Seven external benchmarks and harnesses were surveyed and pinned
(`docs/BENCHMARK_LANDSCAPE.md`, at `84580d5`). No shipped value changed and
LongMemEval was not run. Gate at `84580d5`: release build, 555 tests passing,
clippy clean, 0 doc warnings.

**PrecisionMemBench, measured once** — AMB @ `03c1d0f`, `--mode retrieval`, no
LLM, provider `eval/amb/memory_wire.py` (no filters, `k` 20), memory-wire 0.7.0
on a fresh scratch database; load 10.7 → 12.2 on 24 cores. Artifact
`eval/amb/PRECISIONMEMBENCH-2026-10-13-v0.7.0.json.gz` (AMB output, unedited):

| | memory-wire 0.7.0 | hindsight-cloud 0.10.0 (AMB's committed run; filters on, LLM-extracted labels) |
|---|---|---|
| total passes | 14 / 77 | 66 / 77 |
| active passes | 3 / 43 | 33 / 43 |
| mean precision / recall | 0.17 / 0.95 | 0.85 / 1.00 |

563 of 567 assertion failures are `unexpected belief in relevantBeliefs`. This is
the over-return diagnosed in `docs/OPEN_HOOK_RECALL_RELEVANCE.md`, now measured
on an independent public set. Role: measure-only. It does not reopen score
thresholds; the follow-up is `TODO.md` #7.

**Two label findings, both verified against the bytes.**
(1) In AMB's copies, BEAM's gold ids resolve to no document (0 of 1,800 at
100k/500k/1m) and PersonaMem's gold is the whole bank, so neither can be scored
retrieval-only (`TODO.md` #9). (2) LongMemEval-S marks its 30 abstention
questions only in `question_id`; upstream's retrieval protocol scores 470.
`examples/longmemeval.rs` scores 500, and so does agentmemory's
`longmemeval-bench.ts`, whose `question_type` filter never matches. The
head-to-head therefore stands on the same 500, but neither number is comparable
to the paper's retrieval tables (`TODO.md` #8).

The AMB provider existed before today only as an untracked file inside the
`../_audit/amb` clone. It is now tracked at `eval/amb/`.

Test-set consultations this section: **0**.

## 34. 2026-10-13: the full-scale baseline, `eval/baseline/2026-10-13-v0.7.0/`

memory-wire 0.7.0 @ `84580d5` plus uncommitted harness edits (listed in the
directory's `PROVENANCE.md`). One script, `eval/baseline/run_baseline.sh`, one
dated directory, every artifact unedited. Numbers and their denominators live in
`eval/baseline/README.md`; this entry records what the run found about the
*instruments*, because those corrections are the part that must not be lost.

**Retrieval reproduced the committed artifacts value for value** (LongMemEval-S
500 q, LoCoMo 1,531 q). New: the 470-question abstention-excluded LongMemEval row
(84.0% R@1, 97.2% R@5), emitted by the generator, not by hand.

**Corrections to earlier claims, by name.**
- The binary is 10.25 MiB, not the 9.7 MiB `AGENTS.md` stated; `DT_NEEDED` is 3.
- The relevance battery's junk-injected count moved 1/9 → 0/9 against 2026-10-08
  with the code unchanged: it runs on the live bank `omp`, which grew. A live-bank
  number is not a pure code comparison.
- `bench_concurrency` **failed** its 2-client gate (1.30× vs 1.50×) at loadavg
  17→22, while absolute throughput *rose* against the committed artifact. Not
  readable as a regression; re-measure on a quiet box (`TODO.md` #14). All
  latency/RSS figures in this baseline are range-quality (load 11–28 on 24 cores).

**LLM-judged rows (reader and judge: aroute `small-stack`, temperature 0).**
- `answer_quality`, LongMemEval-S: 17.0% (85/500) conditioned vs 6.0% (30/500)
  closed-book. A gold session was served in 454/500, ranked first in 419/454, and
  368 of the 374 wrong answers among those were `I don't know`. Gold alone was
  answered 6/10, gold + 2 sessions 1/10 (10 items). A planted-fact probe found the
  needle at every position to 7.8k prompt tokens, so truncation is excluded. **The
  floor is the small reader, not retrieval.**
- AMB LoCoMo `rag`: **84.1% (1,295/1,540)**; 91.2% when every gold session was
  served (1,176/1,289), 53.0% with some (88/166), 36.5% with none (31/85). Only 12
  of 245 wrong answers are refusals: the LME failure shape is absent on LoCoMo.
- Neither number is comparable to a published LoCoMo/LME figure: custom judge,
  free small reader, a fallback chain whose served model cannot be pinned
  (`llm-calls.jsonl` records it: 3,542 of 3,572 AMB-era calls `laguna-s-2.1:free`).

**Instrument defects found and fixed during the run (none a memory-wire retrieval
change).**
1. *AMB provider returned metadata as `raw_response`.* AMB's LoCoMo/LME/LifeBench
   `build_rag_prompt` replaces the formatted documents with `json.dumps(raw_response)`
   when it is truthy, so the reader saw `{"provider": …, "returned": 10}` and no
   memory. First run: 0/29, aborted (`log-amb_locomo_rag-aborted.txt`). Fixed to
   return `None`. PrecisionMemBench (`retrieval` mode) was never affected.
2. *Shim worst case exceeded the SDK timeout.* 8 attempts × 180 s > the OpenAI
   client's 600 s, and AMB does not retry a timeout; a 21:00–22:10 network outage
   killed the run after 384/1,540 (`log-amb_locomo_rag-timeout.txt`). Shim now has a
   480 s total deadline returning a 502 (which AMB retries); `amb_rag` resumes from
   AMB's per-conversation saves. Two further host resets (02:09, 03:34, 2026-10-14)
   were absorbed by the same mechanism; their logs are kept. No OOM, panic or thermal
   record precedes either reset in the journal.
3. *Free models ignore `response_format: json_schema`; AMB sends no temperature.* The
   shim restates the schema in a system message and defaults `temperature` to 0.
4. *aroute defects*, handed off in `docs/AROUTE_BUGS.md` (not edited here): 200 with a
   502 body logged `outcome=ok` (B1); every cline reply wrapped in
   `{"success","data"}` (B2; 2,050 enveloped AMB-era calls); cline token headers 0 on
   all calls, so spend limits miss cline (B3); `opencode-zen` 403 with `cooldown_ms=0`
   until 21:05:55, after which it was no longer attempted (B4).

**Product/harness gaps the run exposed**, tracked in `TODO.md`: no occurrence time on
HTTP `retain` (#15, closed in §35), `answer_quality` passed no session dates (#16,
fixed in §35, re-measure outstanding), whole-session documents make AMB's top-10 the
entire bank on BEAM 100k / PersonaMem 32k (#12), and served-context precision for small
readers (#17).

**Test-set consultations this section: 2.** (1) LongMemEval-S retrieval, once;
(2) LongMemEval-S `answer_quality`, once. Both measurement-only; nothing was selected
on either. Additionally ≈13 LongMemEval items were used for *diagnostic* LLM probes
(refusal vs distractor count, needle position). These characterise the reader
instrument and selected no memory-wire parameter; they are disclosed here because they
are LME items, and `TODO.md` #17 forbids using that observation to pick a lever.
AMB LoCoMo `rag` and PrecisionMemBench are measure-only.

## 35. 2026-10-14: R&D after the baseline — occurrence time, dated reader, `recall_all@10`, turn granularity

Gate at the working tree: release build, 9 suites / 557 tests passing, clippy
`-D warnings` clean, 0 doc warnings. Uncommitted.

**Closed by mechanism (not by score).**
- `TODO.md` #15: HTTP and MCP `retain` accept `created_at` (RFC 3339 or `YYYY-MM-DD`,
  stored UTC in the store's fixed-width shape, else the frozen `400 invalid content`
  with nothing written); `format: full` recall serves it. The retention sweep reads the
  same column, so a backdated memory is as old as it says. `full` recall gained a key;
  default recall is unchanged. Tests: `src/main.rs`, `src/mcp.rs`.
- `TODO.md` #16: `examples/answer_quality.rs` now stores each session at its
  `haystack_dates` entry and puts `question_date` in the prompt. Ranking cannot move
  (candidate pool is by rowid, id tiebreak, recency weight 0). **The prompt changed, so
  runs before 2026-10-14 are a different instrument**; the 17.0% above is undated. The
  one re-measure is outstanding and is a *test consultation* (LongMemEval).

**Measurement added (dev set, no LLM).** `eval/LOCOMO.md` gained `recall_all@10`: the
share of questions with *every* gold session in the top 10 — 83.0% at the shipped
`overlap 0.25`, against `recall_any@10` 94.2%. The session arm is metric-identical to
the previous run. The judged baseline motivates it: accuracy tracks all-gold coverage
(91.2% vs 53.0% vs 36.5%), and `recall_any` hides it. Misses concentrate in
multi-session questions: 43/49 single-hop and 10/10 multi-hop with ≥4 gold sessions.

**Tried and rejected: turn-granularity writes.** `locomo --turns` (one memory per
dialogue turn, session ranked at its best turn, MaxP) on the LoCoMo dev set, one run,
`eval/LOCOMO_TURNS.md`: at `overlap 0.25` R@1 60.4% → 54.6%, R@5 86.0% → 83.0%,
`recall_all@10` 83.0% → 80.7%, NDCG@10 73.6% → 69.7% (n 1,531); per-query
`recall_all@10` 42 up / 76 down. Worse on every aggregate. Recorded as a null result and
not tuned. Consequence: `TODO.md` #12 buys *measurability* of the long corpora at a
ranking cost; it is not a ranking lever.

**Not done, and why.** `TODO.md` #17 (precision for small readers) cannot be selected
on LoCoMo, where refusals are 12 of 245 wrong answers; it needs a dev set that exhibits
the failure first. No LongMemEval number was used to choose anything.

Test-set consultations this section: **0**.

## 36. 2026-10-14: H1.0 — where the missed gold sessions sit (dev set, rank distribution, no LLM)

Pre-registered as H1.0 in `docs/handoff/RND_PLAN.md` before any number existed: a
reordering lever can only promote a session within reach, so before building H1a–c the
plan needed the rank distribution of the gold sessions the shipped configuration
leaves outside its top 10. Descriptive only — selects nothing, tunes nothing.

**Instrument.** New `examples/locomo_ranks.rs`, sharing `eval/locomo_dev.rs` with
`examples/locomo.rs` (same corpus, same ingestion, same metrics), one run per
`eval/LOCOMO_RANKS.md`. Control first: a bare `locomo` run on this tree reproduces the
committed `eval/LOCOMO.md` `0.25` row exactly (R@1 60.4%, R@5 86.0%, R@10 94.2%, R@20
98.0%, NDCG@10 73.6%, MRR 71.8%, R@pool 100.0%, n 1,531), so the miss set the
histogram is taken over is the committed record's own. The rank distribution is
deterministic (no latency column; load `24.03`→`23.39` recorded in the artifact for
completeness only). Per-question data in `eval/results_locomo_ranks.json`; every
aggregate in the artifact was re-derived from that dump by an independent script
before this section was written.

**Finding (n 1,531 evaluated, 261 misses at `FusionWeights::SHIPPED`).** The
worst-ranked gold session of a miss sits at rank:

| worst gold | 11–15 | 16–20 | 21+ | absent |
|---|---|---|---|---|
| n | 89 | 73 | 99 | **0** |

- **No gold session is ever absent from the fused list**, and the fused list equals
  the whole bank on 261/261 misses (banks 19–32 documents, median 29). Every miss is
  an ordering position inside a complete list; none is a matching or pool failure.
- **162 of 261 misses (62.1%) hold their worst gold at rank 11–20**, inside the
  pre-registered gate for "reordering levers worth building" (H1a–c). The remaining
  99 (37.9%) sit at 21+ — bottom third of a median-29 list — and bound what any
  reordering lever can recover.
- Per session, not per query: 374 gold sessions missed, 146 at 11–15, 113 at 16–20,
  115 at 21+, 0 absent.
- Misses concentrate in multi-gold questions: miss rate 5.7% (1 gold, n 1,203), 44.6%
  (2, n 202), 73.1% (3, n 67), 89.8% (≥4, n 59). The largest absolute block is
  single-hop (160 misses of 281); multi-hop is the worst rate (43.8% of 89).

**Consequence.** The stop condition does not fire: H1a–c (lexical reordering levers)
are worth building — there is something within reach to promote for the majority of
misses — with the 99 at 21+ explicitly not recoverable by reordering. H1d (the dense
arm) remains the user's call and is not reopened by this measurement.

Test-set consultations this section: **0**. LoCoMo dev set only; no LongMemEval
process was started.

## 37. 2026-10-14: H1a/H1b/H1c/H2/H3 on the LoCoMo dev set — all levers fail their pre-registered gates; H6 measured

All pre-registered in `docs/handoff/RND_PLAN.md` before any number existed, run once, no
iteration, no selection. Harness: new `examples/locomo_levers.rs` (H1a–c, H3 — one
in-run shipped control plus one pre-registered value per lever, per-category and
up/down counts, artifacts `eval/LOCOMO_LEVERS.md` + `eval/results_locomo_levers.json`);
`examples/locomo.rs --windows 2` (H2, artifact `eval/LOCOMO_WINDOWS.md`,
`eval/results_locomo_windows.json`). **Control:** the shipped arm reproduced the
committed `eval/LOCOMO.md` `0.25` row exactly, and the harness's own session/turns
controls were bit-identical after the `Granularity` refactor. Load 30.6→33.0 during the
levers run — no latency is quoted anywhere below, the metric vector is deterministic
and there is no wall-clock column, so the load row is completeness only.

**H1a `keyword_scope: ExactAndPrefix` — gate FAIL, stays off.** Biggest single-lever
R@1 gain measured on this dev set (R@1 60.4→63.4%, MRR 71.8→74.0%, NDCG@10
73.6→75.3%) and `recall_all@10` 83.0→83.5% (34 up / 26 down), but the pre-registered
gate required `recall_all@10` +>1pp **and** no category regression: single-hop R@5
79.4→79.0% (−0.4pp, real — the harness is deterministic). Both sides recorded; the
gate is the gate. No LongMemEval consultation (a LoCoMo fail closes it, plan §H1).

**H1b `overlap_scope: BestSentence` — gate FAIL, decisively.** `recall_all@10`
83.0→82.6% (14 up / 19 down), R@1 60.4→57.0% overall, multi-hop R@1 37.1→25.8%
(−11.3pp). Concentrating overlap on one dense segment loses more than it gains.

**H1c `bm25_magnitude: 1.0` — gate FAIL.** `recall_all@10` 83.0→82.8% (4 up / 7 down);
multi-hop R@1 37.1→33.7%. The metric SELECTION's walk could not see (`recall_all@10`)
was measured and is negative; the CLOSED row's re-open condition is discharged.

**H2 windows of W=2 turns (stride 1) — gate FAIL, granularity closed.** Against the
session arm: R@1 60.4→59.3%, `recall_all@10` 83.0→82.6%; and R@pool dropped
100.0→98.7% — windowing pushes banks past the candidate-pool ceiling, so some gold
becomes unreachable at any K. `Turns` (§35) and now `Windows(2)` are both worse than
sessions; the hooks' turn-pair write path stays a *capture* decision, not a ranking one.

**H3 recency 1.0 `TemporalQueriesOnly` — falsified, decisively.** Temporal-category
`recall_all@10` 90.3→82.5% (−7.8pp), temporal R@1 57.2→23.8% (−33.4pp), with the
policy's control held exactly: 1,025 of 1,025 detector-negative queries
bit-identical. The `RecencyPolicy::TemporalQueriesOnly` gate is *grammatical*
(`is_temporal_query`), not LoCoMo's category label — the plan's "other categories
unchanged" clause was unsatisfiable as written (the detector fires on 506/1,531
queries, 137 of them outside the temporal category); the honored contract is the
detector's negative set, and the spillover is reported here rather than asserted away.
Mechanism confirmed the plan's own warning: LoCoMo temporal questions ask *when a
specific event happened* — a recency prior actively promotes the wrong sessions.
Recency stays 0.0/`Always` (inert); the dated corpus (H0) remains available for any
future date-*aware* mechanism that is not a recency prior.

**H6 PrecisionMemBench scope-tag filters — measured, capability change.** The AMB
adapter now ingests dataset tags and honours the filter's `any` scope groups via the
store's include-any recall (`supports_filters = True`); the `narrow_any` identity
clauses are not honoured (trigram tag-vocabulary resolution is Hindsight-native
machinery). PMB: **14→19 of 77 passes, precision 0.17→0.24, recall unchanged 0.95**
(n 77 cases, measure-only, no gate, no threshold chosen). The number moved because of
the provider capability change, not a ranking change — ranking is byte-identical
(filters are pre-fusion SQL narrowing). Artifact:
`eval/amb/PRECISIONMEMBENCH-2026-10-14-h6-filters.json.gz`; note for the CLOSED
instrument-artifact list: the old "filters not expressible" clause is now stale.

Test-set consultations this section: **0**. LoCoMo and PrecisionMemBench only; no
LongMemEval process was started. (In flight, uncounted until they land: H4 AMB rag
k=3/5/10 and the H5 dated `answer_quality` — the latter is pre-registered as test
consultation #3.)

## 38. 2026-10-14: H4 — "reader drowns in context" fails to reproduce on the LoCoMo dev subset

Pre-registered in `docs/handoff/RND_PLAN.md` H4 before the run existed: fixed 200-question
subset (`eval/h4_subset.json`, harness `examples/locomo_h4_subset.rs` — eligibility = every
gold session inside the shipped top-3; 1,035 of 1,531 eligible; 200 drawn proportional to
category, 7/140/8/45 multi-hop/open-domain/single-hop/temporal, seeded permutation 42),
served at k = 3/5/10 via the AMB adapter's `MEMORY_WIRE_TOPK` cap (`eval/amb/memory_wire.py`),
AMB `rag` mode, same free `small-stack` answerer and judge as the committed AMB record, three
separate scratch banks. Artifacts: `eval/amb/h4_locomo_rag_topk{3,5,10}.json.gz`. Privileged
process: this was a **dev-judged** run on the LoCoMo manifold — no LongMemEval anywhere in it.

**Measured (n = 200 per k, same questions each time):**

| k | judge accuracy | median context tokens | p90 |
|---|---|---|---|
| 3 | 184/200 = **92.0%** | 4,273 | 5,645 |
| 5 | 188/200 = **94.0%** | 7,234 | 9,083 |
| 10 | 188/200 = **94.0%** | 14,580 | 18,390 |

Wrong answers contain **zero refusal-styled responses** at any k (16 / 12 / 12 wrong).

**Verdict: flat → the failure does not reproduce here.** Serving 3.4× the context at fixed
gold coverage changed nothing the judge can see. The 10→20 accuracy dip observed on the
LongMemEval probe (README instrument table) therefore attaches to that instrument — the 0.5B
reader there drowns; a free-tier small-stack reader on 19–32-session banks does not — and is
not evidence that memory-wire has a precision problem. **TODO #17 closes: not reproduced on
independent data.** Precision levers remain unbuilt, and per AGENTS §6 nothing was ever
selected against the LongMemEval probe anyway.

Recorded interruptions on the run for honesty: the first launch (~14:06) lost ~11 min of k=3
to an AFT daemon restart (checkpoint: 25 answers); relaunched setsid from `/var/tmp`, resumed
via `--skip-ingested`. Aroute free-tier contention produced occasional 100–760 s calls; the
chain absorbed them (n 200/200 at each k, verified above).

Test-set consultations this section: **0**. (The H5 `answer_quality` re-measure follows in the
same chain and is counted there.)

## 39. 2026-10-14: H5 — dated `answer_quality` re-measure (test consultation #3)

Pre-registered as H5 in `docs/handoff/RND_PLAN.md`: TODO #16 fixed the harness on
2026-10-13 (sessions stored at `haystack_dates`, each served memory prefixed `[<date>]`,
`question_date` in the prompt; ranking untouched — pool by rowid, recency weight 0) and the
dated re-measure was owed, once. This is that run: **the third LongMemEval consultation**
(§34 recorded the first two). It is a harness fix, not a retrieval change — every retrieval
number in this repo is untouched by it.

**Instrument.** `examples/answer_quality` as committed (fixed per #16), same free
`small-stack` answerer and judge through `eval/llm_shim.py`, seed 42, n 500, budget 8000
tokens. Wall clock 11,041 s over 2,000 LLM calls; load 20.91 at start (the AMB chain's tail)
falling to 3.04 at end — the numbers below are judge accuracy, not latency, so load is
recorded, not relied on. Artifact:
`eval/baseline/2026-10-14-v0.7.0-dated-answer-quality/ANSWER_QUALITY_LME.md` (+ raw JSON,
per-call `llm-calls.jsonl`, run log, PROVENANCE).

**Result.**

| arm | accuracy | scored | unscored |
|---|---|---|---|
| retrieval-conditioned, **dated** | **18.6%** | 93/499 | 1 |
| closed-book control | 6.0% | 30/500 | 0 |
| delta | **+12.6pp** | | |

The undated 2026-10-13 instrument read **17.0%**. The dated number sits beside it as a
*different instrument* (dates in the reader's prompt), not above it: +1.6pp is what a dated
prompt is worth on this harness, and no retrieval conclusion may be drawn from the
difference. Per the artifact's own rule, the 1 unscored question makes the cell provisional
as a clean-run comparison (93/499 vs 93/500 changes nothing at this precision).

Per question type (conditioned, n as scored): single-session-assistant 60.7% (56),
knowledge-update 17.9% (78), single-session-user 31.4% (70), temporal-reasoning 8.3% (132),
multi-session 9.0% (133), single-session-preference 0.0% (30). The disagreement shape the
harness exists for is unchanged from the undated run: gold served in 90.8% of contexts
(454/500), but only 89 of those were judged correct — **73.0% (365/500) served the gold and
still answered wrong.** The answerer remains the bottleneck, not the ranking; dating the
prompt moved knowledge-update the most (temporal questions remain near the floor, 8.3%,
+3.8pp over closed-book).

Test-set consultations to date: **3** (§34: 2; this section: 1). All measurement, no
selection — no retrieval parameter was read from this run.

## 40. 2026-10-14: H7 — `bench_concurrency` on a quiet box: PASS, the 2026-10-13 failure was load noise

TODO #14 owed one `bench_concurrency` run with `loadavg` < 4, recorded either way. Run
2026-10-14 23:30 IST, loadavg **0.98 before / 4.33 after** (the sweep itself is the load;
no other work running — the LLM chain had finished). Artifact:
`eval/baseline/2026-10-14-bench-concurrency/BENCH_CONCURRENCY.md`, generator output
unedited.

**Result: PASS.** Aggregate ops/s grew **1.85×** from the 1-client step to 64 clients
(931.8 → 1,726.9 ops/s), floor 1.50×. RSS flat at 12.9 MB across the whole sweep (ceiling
71.8 MB), 0 panics. Scaling shape: 1.75× at 2 clients, peak 2.57× at 4 (the 4-connection WAL
read pool saturating), gently declining efficiency to 64 — the documented writer-mutex +
read-pool behaviour, not a serialization signature.

The 2026-10-13 baseline reading (1.30× vs 1.50× floor, fail) was taken at load 17→22 on
24 cores. Same binary, same sweep, quiet box: 1.85×. **The baseline's failure was load
noise, exactly as suspected** — the committed 2026-10-13 artifact stays as the dated record
of that load regime; this run is the clean reading. TODO #14 closes.

Test-set consultations this section: **0.** Synthetic corpus, fixed seed, no LongMemEval.

## 41. 2026-10-15: H1d — the dense arm measured on `recall_all@10` (dev set, gate FAILED; no test consultation)

Pre-registered in `docs/handoff/RND_PLAN.md` H1d: the vector axis existed
(`eval/SELECTION_VECTOR_AXIS_FIXED.md`) but had never reported `recall_all@10`, the metric
the H1 gates are judged on. This run added `recall_all@10` to the shared metric vector
(`eval/locomo_dev.rs::Agg::all`/`labelled` → 7 metrics; `select_fusion`'s `METRIC_NAMES`,
`CONTROL`, grid table and JSON widened to match — the walk objective untouched, still the
declared six) and re-measured the axis. One run, no selection: every value below is a
walked candidate that already existed in the committed axis, re-scored with the added
metric.

**Instrument.** `cargo build --release --locked --features embed` in an isolated
`CARGO_TARGET_DIR` (the default build's `target/release` untouched — verified: same
binary, `DT_NEEDED` 3). Command mirrors the committed axis run:
`select_fusion --axes vector --rounds 2 --budget-seconds 0`, artifact
`eval/SELECTION_VECTOR_AXIS_ALL10.md`, per-question data
`eval/results_selection_vector_all10.json` (incl. `all10_by_query` per run). 19
configurations over 1,531 queries, 198 s wall clock, load 14.5→21.4 (throughput only; the
metrics are deterministic and no latency is quoted). Coverage 272/272 vectors, 10/10 banks;
the lexical-half equivalence check passed at 7 metrics ("interchangeable … to within one
f64 ulp"). Control reproduced `eval/LOCOMO.md` (83.0% `recall_all@10` at `vec=0.00`).

**The grid, `recall_all@10` vs the shipped control (n 1,531, all-up/all-down per-query
counts from the committed JSON):**

| `vector` | recall_all@10 | Δ | all10 up/down | R@1 | R@5 | NDCG@10 |
|---|---|---|---|---|---|---|
| 0.10 | 83.4% | +0.4 | 10/3 | 60.8% (+0.4) | 86.7% | 74.2% |
| 0.25 | 83.9% | +0.9 | 25/10 | 57.2% (−3.2) | 87.4% | 73.0% |
| 0.50 | 84.3% | +1.3 | 35/14 | 53.4% (−7.0) | 87.1% | 71.1% |
| 0.75 | 84.8% | **+1.8** | 54/25 | 50.5% (−9.9) | 84.5% | 69.2% |
| 1.00 | 84.3% | +1.3 | 59/38 | 48.1% (−12.3) | 82.0% | 67.4% |
| 1.50 | 80.3% | −2.7 | 76/116 | 45.4% (−15.0) | 78.2% | 64.2% |

**Gate verdict: FAILED at every value.** 0.10/0.25 sit below the +1pp threshold; 0.50–1.00
cross +1pp only by trading double-digit R@1/NDCG/MRR regressions (the gate's
"no category regression" clause, and the regressions are real — the harness is
deterministic); 1.50 collapses outright. Per the pre-registered rule, a LoCoMo fail means
**no LongMemEval run** — test-set consultations this section: **0** (total remains 3).

**The mechanism claim is falsified where it mattered.** H1.0 left 99 misses whose worst
gold sits at rank 21+, and H1d was the "only arm that reaches the deep misses". Measured
against the committed cohort (`eval/results_locomo_ranks.json`, query-id join over
`all10_by_query`): dense fusion improves the recall of **2 / 2 / 3 / 4 of the 99** at
vec = 0.10 / 0.25 / 0.50 / 0.75. The aggregate +1.8pp at 0.75 comes almost entirely from
borderline rank-11–20 multi-gold queries — the shallow end H1a–c already target — not from
the semantic residue. A ~3× artifact would buy, at its best point, +1.8pp `recall_all@10`,
−9.9pp R@1, and 4/99 deep rescues.

**Consequence.** H1d closes as a *fusion-weight lever*; the `--features embed` capability
itself remains what it was — an opt-in, off-by-default arm for users who want it, whose
axis harness now reports the full seven metrics. The shipping decision is now an informed
one (`docs/handoff/RND_PLAN.md` H1d row): the evidence says do not promote it.

## 42. 2026-10-15: v0.8.0 release acceptance — LongMemEval retrieval, test consultation #4

**Acceptance run, not a selection.** The release chain's one sanctioned LongMemEval
consultation (the plan's "release acceptance only" rule), run once on the exact tree that
ships, after the feature commit and before the tag: `examples/longmemeval --n 500`,
regenerating `eval/RESULTS.md` from the release tree's own provenance.

**Result: byte-identical to the committed v0.7.0 record on every retrieval metric.**
Overall 83.8% R@1 / 97.2% R@5 / 98.6% R@10 / 99.6% R@20 / 88.2% NDCG@10 / 89.2% MRR
(n 500; abstention-excluded row 84.0 / 97.2 / 98.5 / 99.6 / 88.5 / 89.3, n 470); every
per-slice row identical to the committed artifact. Only the wall-clock `p50 ms` column
moved (8→9 ms at load 15.3 — the artifact's own note says not to pin it). **The retrieval
surface is unchanged from v0.7.0's measured record**, exactly as the cycle predicted: the
product batch touched connect/doctor/update/harness code, not the ranker.

Test-set consultations to date: **4** (§34: 2; §39: 1; this section: 1 — this one).
All measurement/acceptance; no value was ever selected on this set.

**The release itself** (cut under the quota discipline of AGENTS §11): two commits —
feature `04123f7`, bump `a272196` (v0.8.0) — tag on the bump commit, `ci.yml` and
`release.yml` disabled around the tag push so the cut bills no Actions minutes, assets
built locally (`scripts/build-release.sh --only "linux-x86_64 linux-x86_64-musl
linux-aarch64"` — the complete Linux set from this host; no macOS asset has ever shipped)
and published through the `gh` REST API. Version 0.8.0: `update` command, `doctor
--all-hosts` + stale-serve finding, claude-code + copilot-cli HTTP MCP entries, bank-pin
preservation, namespace-collision refusal, golden install shapes, `hook --endpoint`,
DT_NEEDED recording; 589 tests, clippy `-D warnings --all-features` clean, 0 doc warnings.

## 43. 2026-10-15: H8 — summary-first serve mode (`format: "summary"`) — gate PASSED on the relevance battery

Pre-registered in `docs/handoff/RND_PLAN.md` §5 H8 after the six-repo audit confirmed OpenViking's
compact tiers are **structural** (`COMPETITOR_GAPS_PLAN.md` §6; their `overview_from_content()`
is first-line/section/AST extraction, no LLM). Gate amended **before the first run** (the
original "junk@5 down" clause was unmeasurable as written — junk *presence* in the top-5 is
ranking-determined and the ranking must not move): the win metric is served characters, the
kill metric is capsule fidelity.

**What shipped** (default build, no new dependencies — the capsule is pure string work in
`src/api.rs::summary_content`): `recall` with `format: "summary"` serves, per hit, the same
object shape as `full` with `content` replaced by its capsule — the **first line**, cut at
the first sentence boundary (`. ` / `! ` / `? `) inside 200 chars, else a hard cut — with
`…[summary of N chars; full: GET /banks/<bank>/memories/<id>]` appended whenever anything
was hidden. One-line memories serve unchanged, unmarked. `context` stays its own field and is
never the capsule (the battery's gold labels are content prefixes). Default, `full`, and
unknown formats are byte-identical to before. 6 new tests: 5 capsule-rule unit tests
(incl. chars-not-bytes on both cut paths) + one e2e asserting the id-order identity of
`summary` vs `full`.

**Gate run** — the relevance battery on the live `omp` bank (copy at a scratch serve of this
tree's binary; the bank's 0.7.0 serve untouched), 10 cases, auto shape's own settings
(budget 1200, `exclude_tags` as the surfaces send them). Artifact:
`eval/relevance/BATTERY-H8-2026-10-15.txt`.

| clause | verdict |
|---|---|
| ranking byte-identical (id order, per case) | **IDENTICAL** — all 10 cases |
| served load | **7,693 chars vs 12,946 — 41% less**, down on every case |
| capsule fidelity (gold label survives) | **HELD** — gold-in-capsule equals gold@5, 5/6 (the miss is the pre-existing ranking limit of case H, identical in both shapes — not a capsule regression) |

**Honest residue, stated rather than buried:** junk still rides the top-5 — at capsule
length (e.g. the harness-noise case serves 1,455 chars of `[BACKGROUND BASH STILL RUNNING]`
capsules instead of 2,000 chars of full junk). H8 shrinks the cost of the over-return
`docs/OPEN_HOOK_RECALL_RELEVANCE.md` diagnoses; it does not fix it, and was never claimed to.

**PMB confirmation, measure-only, once** (`MEMORY_WIRE_FORMAT=summary` in the AMB adapter,
the only adapter change — env-gated, default `full`, byte-identical when unset): **19/77,
precision 0.24, recall 0.95 — identical to the H6 numbers**, exactly as pre-registered:
PrecisionMemBench asserts on document ids, so id-based scoring is serve-shape-invariant.
Artifact: `eval/amb/PRECISIONMEMBENCH-2026-10-15-h8-summary-invariant.json.gz`. Test-set
consultations this section: **0**.

**Consequence.** The mode is opt-in and changes no default: every existing client is
untouched. Whether the *surfaces* adopt it (hooks/MCP injecting capsules instead of whole
memories) is a product decision recorded as the follow-on, not taken here — the auto-shape
battery numbers above are what that decision would cite.

## 44. 2026-10-16: H10 — OmniMemEval HaluMem-Medium, memory-wire's first run on a hallucination-resistance corpus (measure-only)

Pre-registered in `docs/handoff/RND_PLAN.md` §5 H10: run HaluMem **once, measure-only,
whatever it shows** — the battery's first corpus that tests whether the memory system
hallucinates beyond what it stored, and the first under OmniMemEval's standardized
`add()`/`search()` adapter layer. Roles fixed before the run in
`docs/BENCHMARK_LANDSCAPE.md` §4.6: HaluMem is measure-only, never a selection signal.

**Instrument.** OmniMemEval @ `a5c8b4b` (pinned scratch clone,
`../_audit_scratch/omnimevaleval/`) with a memory-wire adapter written for this run
(`scripts/client_factory/memory_wire_client.py`: `add` retains each chat message with
its role prefixed and the framework-injected ISO timestamp as `created_at`; `search`
recalls through the same REST route every surface uses, top-k enforced client-side;
`delete` clears a bank row-by-row — verified end-to-end against a scratch serve before
ingestion). HaluMem-**Medium** (20 users, ~160K tokens/user, 3,467 QA pairs; data
**CC BY-NC-ND 4.0 — run, never vendored**), ingestion `--clear 1` into a fresh scratch
bank; search at the runner's default top-k 20; answers and judging by the free
aroute `small-stack` through `eval/llm_shim.py` — the same judged-instrument shape as
every AMB/`answer_quality` run in this repo. Wall clock ~7 h35 m for the full pipeline
(ingestion 23:05→22:04 previous-day markers; answers 23:05→03:56, 3,467 calls;
judging 03:56→06:40, 2h16 m). Answer-stage tokens: 8,569,066 (3,467 calls, all
free-tier). **Test-set consultations this section: 0** — HaluMem is not LongMemEval.

**Results (LLM-as-judge accuracy; n 3,464/3,467 scored — 3 judge errors, 0.087%,
the framework's strict mode exits non-zero on any, which is why steps 5–6 were re-run
from the saved judged file; judged data unchanged).**

| | |
|---|---|
| **Overall** | **0.6129 ± 0.0000** |
| Memory Boundary | **0.9372** (n 828) |
| Memory Conflict | 0.7018 (n 768) |
| Generalization & Application | 0.5375 (n 746) |
| Multi-hop Inference | 0.4394 (n 198) |
| Basic Fact Recall | 0.3804 (n 744) |
| Dynamic Update | **0.2056** (n 180) |

Lexical (for the record, same instrument): F1 0.1439, ROUGE-1 0.0916, ROUGE-L 0.0796,
BLEU-1 0.0503, METEOR 0.1918; BERTScore not computed by this run (marked `-`).
Difficulty: easy 0.6248 (1,967), medium 0.5940 (1,399), hard 0.6429 (98).
Memory-wire service latency inside the run: add avg **95.8 ms** (p50 91.6, p95 144.1),
search avg **43.0 ms** (p50 41.8, p95 60.9) — scratch db, one local serve, load ~10–20
throughout (throughput context only). Context tokens avg 1,966.7 per answer.

**Readings, honestly bounded:**

- **Memory Boundary 93.7% is the number this corpus exists to produce.** Boundary
  questions ask whether the system asserts something it never stored — and
  memory-wire stores verbatim prose with no ingest-time extraction or generation to
  hallucinate *with*. The one mechanism the six-repo audit found that Hindsight runs
  for their 0.85 PMB precision (an ingest LLM) is exactly the machinery this system
  refuses — and this is the complementary evidence: verbatim storage
  near-eliminates the system-side hallucination channel.
- **Dynamic Update 20.6% is the weakest cell and the mechanism is ours to name:**
  these questions require the *newest* value of a changed fact to override the older
  one, and memory-wire deliberately ships recency weight 0.0 (H3 falsified it as a
  ranking prior; `CONSISTENCY.md` §37) and serves both versions, leaving a small
  free-tier reader to disambiguate by date. Same shape as temporal-reasoning's 8.3%
  on the dated `answer_quality` (§39) — a reader/answerer ceiling as much as a
  retrieval one, and no lever may be chosen from this number (measure-only role).
- **Comparability: none until a second system runs this exact harness with the same
  answerer.** The joint system+answerer number is what HaluMem measures here; MemOS's
  own published HaluMem numbers (their runner, their models) are a different
  instrument and are not placed beside this one.

**Artifacts** (committed): `eval/omnimevaleval/memory-wire-mw_h10_medium/` —
`exp_report.md` (the framework's own report), `memory-wire_hm_judged.json` (8.1 MB,
per-question judgments), `memory-wire_hm_responses.json`, `memory-wire_hm_search_results.json`
(36 MB), `memory-wire_hm_grades.json`, `memory-wire_hm_results.xlsx`,
`token_usage_answer.json`, `snapshot_eval.env`, per-stage status files. Config-table
footnote for honesty: the report's parameter table reflects the step-5 replay
invocation (`LLM_WORKERS 10` default); the judged data was produced with
`--llm-workers 4` — `snapshot_eval.env` is the run-time environment and the judged
file is untouched by the replay.

## 45. 2026-10-16: v0.8.1 and v0.8.2 — capsule release, acceptance #5, and an `update` hop that was dead on arrival (fixed same day)

Two patch releases in one day; the second exists because the first shipped a bug that
only its own acceptance path could find.

**v0.8.1** (feature `fbe0a91`, bump `52e27a7`): the H8 capsule mode (`format: "summary"`),
the `MEMORY_WIRE_FORMAT` hook knob (default off, degrades on unknown values), the
OmniMemEval HaluMem battery entry (§44), and the survey-cycle records. Acceptance —
**LongMemEval consultation #5**: retrieval byte-identical to the committed record
(83.8/97.2/98.6/99.6/88.2/89.2, n 500; the only diff lines are the run date and the
load-dependent p50 column the artifact itself says not to pin). Gates green on the tagged
tree (597 tests). Assets built and published via the REST path; CI disabled around the tag
push, zero Actions minutes.

**The bug the hop found.** VPS_HOST's 0.8.0 → 0.8.1 hop — `update`'s first real
strictly-newer target — printed `up to date: 0.8.0 is the newest release (11 known)` and
did nothing. Root cause: `parse_tag` required the `v` prefix, the release *tags* carry it
but the running binary reports its own version bare (`0.8.0`, `CARGO_PKG_VERSION`), so
`newest(tags, "0.8.0")` returned `None` unconditionally — `update` could never find any
newer release, on any box, ever. **Correction of an earlier claim:** the v0.8.0-era
"live-verified on a second box" update check exercised only this None path — its
"up to date" output was correct-by-coincidence, and should not have been reported as
verification of the comparison path. The unit tests passed because they passed a
`v`-prefixed current, the fake-based orchestrate tests never see `gh`'s real output, and
the live smoke's None-path output is indistinguishable from success — three gaps, each
now closed by the bare-semver regression test (production shape: `newest(["v0.8.0",
"v0.8.1"], "0.8.0") == Some("v0.8.1")`).

**v0.8.2** (fix `62fb072`, bump `95e54c1`): one-line fix — the prefix is now optional, so
both shapes parse to the same triple — plus the regression test and the old contract test
updated (it had pinned the rejection that was the bug). Gates green (598 tests). Assets
published; CI cycled around the push.

**VPS_HOST end state (the acceptance that matters):** installer hop 0.8.0 → 0.8.2 with
`--no-connect` (the 0.8.x `update` is the broken binary — it cannot hop anywhere, so the
pre-`update` installer path is the documented bridge); wiring preserved (opencode +
hermes wired), doctor healthy, the box's pre-existing split-bank finding unchanged.
`memory-wire update` from 0.8.2 reads `up to date: 0.8.2 is the newest release (12
known)` — now a genuine comparison (all 12 release tags parsed against the bare current).
**Honest scope of the live proof:** the strictly-newer case is pinned by the regression
test, not yet by a live hop — a 0.8.2 → v0.8.3 hop is where it gets its live proof, and
the record here is the baseline it will be compared against.

Size re-pin from the published v0.8.2 asset (measured, not estimated): binary
**9,261,472 B (8.83 MiB)**, DT_NEEDED 3, gzipped **4,084,301 B**, sha256
`7e42535b…d2648aa` — SKILL.md and README re-pinned from these numbers.

Test-set consultations to date: **5** (§34: 2; §39: 1; §42: 1; §45: 1). All
measurement-only; no retrieval parameter has ever been selected on LongMemEval.


## §47 — H9: the pool-scale overlap re-test answers (BEAM-100k, 2026-10-16)

Tree `c919f13` (this cycle's W-pass uncommitted at run time). **Dev-set only —
0 test-set consultations; the count below is unchanged.** `loadavg` ~96–102 on
24 cores; a retrieval-only run with no latency claim in any number, load
recorded per §7.

### The corpus, and the unit correction recorded before the run

BEAM 100K (20 conversations, 400 probing questions, 10 dimensions) via the
pinned OmniMemEval `prepare_beam.py`; upstream content gitignored, never
vendored (CC BY-SA 4.0). The pre-registered shape assumed session-level
documents; measuring the corpus falsified that before labelling: 3–5
"sessions" of ~100K characters per conversation — session-docs would give
**3–5-document banks, smaller than LoCoMo's 19–32**, the opposite of §14.2's
question. The corpus's native QA structure supplied the unit: **2,866 QA turn
pairs, 94–196 per bank** — the pool regime §14.2 named, and the granularity
the product's hooks actually write (the live `omp` bank is turn rows). The
choice and its mechanism argument are recorded in `RND_PLAN.md` §6.1.

Labels are agent-authored by content-match (`eval/beam_label.py`, committed;
digest `eval/beam_labels_100k.json` carries ids, scores and the input sha256 —
no upstream text). Two matcher fixes, both driven by label review and never by
a retrieval number: numeric tokens became terms (a quota figure is more
distinctive than any word), and `contradiction_resolution` ideals are matched
clause-wise ("You said X, but you also said Y") so both sides of every
contradiction become gold by construction. 313/400 evaluated; 80 have no
localizable gold by design (`abstention` 40, `summarization` 40); 7 resolved
to nothing — dropped and counted, never scored. Review agreement: 13/15
sampled questions carried the answer-bearing pair in gold, 2 partial
(diffuse aggregate answers). **Both arms score byte-identical labels**, so
label noise damps the delta both ways and cannot manufacture one.

### The answer — three findings, n=313

| overlap | R@1 | R@5 | R@10 | NDCG@10 | MRR | R@pool |
|---|---|---|---|---|---|---|
| 1.00 (unfitted control) | 42.5% | 67.1% | 77.6% | 42.3% | 54.1% | 100.0% |
| 0.25 (shipped, fitted) | 39.9% | 63.6% | 76.4% | 41.2% | 51.9% | 100.0% |
| 0.00 (stream dropped) | 36.4% | 62.3% | 74.8% | 39.3% | 48.7% | 95.5% |

1. **The pre-registered deletion question answers 'keep'.** `0.25` over
   `0.00` on every ordering metric — R@1 +3.5pp, R@5 +1.3pp (per-query 11
   wins / 7 losses), R@10 +1.6pp, NDCG@10 +1.9pp, MRR +3.2pp — no tie at the
   ±1pp bar fixed before the run. §14.2's reservation was right, and the
   mechanism is now measured rather than supposed: at 94–196-document banks
   BM25 truncates at 50 in SQL, and dropping the overlap stream takes
   R@pool from 100.0% to **95.5%** — 14 questions lose their gold pair from
   the ranking at every K, because the pair only the overlap stream surfaces
   sits below BM25's cut. At pool scale the second lexical voter is
   **coverage, not just tie-breaking.** The token-overlap stream is not
   deleteable.
2. **The fitted value did not win the corpus — the unfitted control did.**
   `1.00` over `0.25`: R@1 +2.6pp, R@5 +3.5pp (per-query 19/8), NDCG@10
   +1.1pp, MRR +2.2pp. LoCoMo gave the fitted value +1.4pp R@5 over equal
   weight; BEAM takes 3.5pp back. Two dev corpora, two directions, neither
   dominant beyond its own noise.
3. **Consequence.** Nothing is patched — `FusionWeights::SHIPPED` is the
   user's to change (`docs/handoff/README.md`). The fitted `0.25`'s
   out-of-sample standing is now *replicated on one dev corpus, inverted on
   another* — the honest summary. Selecting a value off either table would
   be a dev-set selection, to be counted here if ever made.

Test-set consultations to date: **5** (§34: 2; §39: 1; §42: 1; §45: 1) — this
section adds 0. No retrieval parameter was selected on LongMemEval.


## §48 — The relevance battery freezes: 21 labelled cases on a pinned bank (2026-10-16)

Dev-set only — **0 test-set consultations** (the count below is unchanged).
No latency or RSS claim anywhere in this section, so the box's load is not a
factor; every mark is a deterministic retrieval judgment.

The battery was the last dev instrument reading a moving target:
`run_battery.py` against the live `omp` bank drifts as sessions retain new rows
(§32 recorded junk-injected moving 1/9→0/9 with the code unchanged). A gating
decision must be reproducible by a later agent without the live bank having
stood still. It now is:

- **Corpus, pinned.** `eval/relevance/freeze_battery.py dump` snapshots the
  live bank read-only — the HTTP list route omits `tags`, which the auto
  shape's `exclude_tags` depends on, so the dump reads sqlite `mode=ro` —
  producing 1,429 rows, sha256
  `c780939b2920daed6fe62944404144e7dd7c799443342471763f0dda5816415b`. The
  snapshot lives gitignored under `eval/data/battery/`: it is the user's live
  session content and is never committed; the digest is the committed record.
  `seed` replays it through the product's own HTTP retain route (content,
  context, created_at, tags); 16 byte-identical rows collapse by content-hash
  dedup — the write path's own semantics — leaving a deterministic
  **1,413-row, 69-tag bank** from a pinned file.
- **Seed fidelity, cross-checked.** Frozen vs live marks identical on the
  seed 10 (gold 5/6, junk-injected 0/9; the char totals differ only by the
  rows the live bank gained in between). The one seed miss, H-trading, is a
  pre-existing bank state — `!` in the committed 2026-10-15 battery too — and
  its gold is reachable in the search shape (Y), which is what its label
  targets.
- **Grown: 10 → 21 cases.** 17 candidates harvested from the snapshot's turn
  rows by the README recipe (the question is the query, the row is the gold);
  6 dropped as gold-ambiguous near-duplicates (four "how much longer"
  variants, two performance-question twins), 11 appended (K01–K11), each gold
  prefix verified to resolve in the snapshot. Labels are agent-authored,
  human review pending; every harvested case's `label` field states its
  provenance. One label fixed in this same commit, per the battery's own
  rule: K11's gold prefix (230 chars) exceeded the H8 capsule's 200-char
  first-line window and read as a fidelity break that was in fact a label
  artifact — ranking was IDENTICAL in every case; shortened to 115 chars.
- **The measurement, frozen bank, 21 cases** (`eval/relevance/
  BATTERY-2026-10-16-frozen.txt`): auto shape **gold 16/17** (11/11 harvested,
  5/6 seed), **junk-injected 0/9**; search shape gold-reachable **17/17** of
  the gold-labelled cases. **D-case re-measured** (the first thing §32 said
  to re-measure): D-composed — gold@5 Y, junk@5 clean, search-reachable Y;
  the borrowed-answer composition still ranks its gold under the shipped
  config on a pinned bank. **H8 gate re-confirmed on the frozen corpus**:
  ranking IDENTICAL, served text 14,807 vs 25,898 chars (**43% less**),
  fidelity HELD on all 17 gold cases.

**Consequence.** The instrument exists: a reproducible 21-case labelled set
over a sha256-pinned bank, with its own freeze/seed tooling. Precision levers
are now registrable against it — one at a time, mechanism paragraph first,
`junk@5` down / `gold@5` flat as the gate, and **no score threshold**, ever
(the §32 decision, measured twice). None is registered today.

Test-set consultations to date: **5** (§34: 2; §39: 1; §42: 1; §45: 1) — this
section adds 0.


## §46 — H12: the dated HaluMem instrument (Dynamic Update answers differently, 2026-10-17)

**Measure-only. Test-set consultations: 0** — HaluMem-Medium only, no
LongMemEval contact; the count below is unchanged. The dated↔undated pair is
reported as **two versions of the instrument**, never as better/worse memory:
the only code difference is the OmniMemEval adapter's `search()` prefixing
each served hit with its `created_at` date behind
`MEMORY_WIRE_SERVE_DATES=1` (`memory_wire_client.py`, pinned `a5c8b4b`),
post-recall, ranking asserted byte-identical at smoke.

### The defect (pre-registered in `RND_PLAN.md` §6.3, 2026-10-16)

H10's HaluMem run served the reader bare content strings: the adapter stored
`created_at` on retain but `search()` discarded it. HaluMem's Dynamic Update
type asks the reader to resolve newest-value overrides — unanswerable when
both statements arrive with no occurrence time. The same instrument defect
TODO #16 fixed for LongMemEval (undated 17.0% → dated 18.6%, H5).

### The pair (both runs: HaluMem-Medium, answer+judge `small-stack` through
`eval/llm_shim.py` → `poolside/laguna-s-2.1:free`, top-20, budget-identical,
db-identical; undated = H10 §44, dated = this section)

| question type | undated acc. | dated acc. | Δ | n (undated→dated) |
|---|---|---|---|---|
| Basic Fact Recall | 0.3804 | 0.6086 | **+22.8pp** | 744→746 |
| Memory Boundary (**control**) | 0.9372 | 0.9118 | **−2.5pp** | 828→828 |
| Memory Conflict | 0.7018 | 0.8986 | **+19.7pp** | 768→769 |
| Generalization & Application | 0.5375 | 0.6568 | **+11.9pp** | 746→746 |
| Multi-hop Inference | 0.4394 | 0.5758 | **+13.6pp** | 198→198 |
| Dynamic Update | 0.2056 | 0.4056 | **+20.0pp** | 180→180 |
| **overall** | **0.6129** | **0.7433** | **+13.0pp** | 3,464→3,467 |

Answer-stage context tokens averaged 1,966.7 (undated) vs 2,202.1 (dated) —
the date prefixes cost +12% context; the control type **fell** under the same
+12% while the temporal types rose 12–23pp, so the gain is not a token-count
artefact.

### Reading, against the pre-registration

- **The control held approximately, not perfectly.** Memory Boundary
  ("did we ever discuss X" — questions that do not turn on occurrence dates)
  moved −2.5pp: the date prefixes are mild noise for that type. The
  pre-registration said a *large* move there would mean the prefix itself
  perturbed the reader; −2.5pp is small, and the concentration of gains
  elsewhere confirms the prefix helped rather than generally perturbed.
- **The predicted concentration was real but partial.** Dynamic Update
  +20.0pp (near-doubled, 0.2056→0.4056) and Memory Conflict +19.7pp moved as
  the mechanism predicted. The honest surprise: Basic Fact Recall moved most
  of all (+22.8pp) — occurrence dates are load-bearing across the corpus's
  temporal types, not only for newest-value resolution.
- **What H10's 0.6129 measured:** the instrument as it was served — a reader
  blind to time on a corpus whose questions need it. Both numbers stand; the
  dated one is the shape the product actually serves (`answer_quality` has
  served dates since H5), so it is the honest headline for any future
  head-to-head.

### Run record

First chain 2026-10-16 18:20 → killed ~02:14 by an AFT daemon restart
(3,265/3,467 answers checkpointed); resume #1 02:18 → killed by a second
restart ~02:30–02:50 (3,344 saved); resume #2 03:00 → 05:28 completed answers
+ judge 3,466/3,467 (rc=1: one free-tier judge response unparseable — prose,
no label; `skip_failed_judge: false` aborted before the metric step);
metric resume 05:33 → 05:43 **rc=0**, retrying exactly that one judgment
(call count 6,945→6,946). Total 6,946 LLM calls, wall clock ~11.5 h across
the chain and its resumes. `loadavg` during the runs: 5.6–30 (the 100+ load
of the evening had cleared; the last two stages ran at 5.6–14). Artifacts —
their own output, unedited: `eval/omnimevaleval/memory-wire-mw_h12_dated_medium/`
(`exp_report.md`, `memory-wire_hm_grades.json`, `memory-wire_hm_results.xlsx`,
responses/judged/search checkpoints, env snapshot). HaluMem data is
**CC BY-NC-ND 4.0 — run, never vendored**; the adapter change lives in the
pinned clone, not this repo.

Test-set consultations to date: **5** (§34: 2; §39: 1; §42: 1; §45: 1) — this
section adds 0. No retrieval parameter was touched; nothing is selected on
any of these numbers. Next free CONSISTENCY section: **§49**.

## §49 — Battery artifact regenerated after a credential leak; the renderer now redacts (2026-10-18)

- **What leaked.** The committed `eval/relevance/BATTERY-2026-10-16-frozen.txt`
  (added in `06b5bd7`) rendered the K11 row, whose text held a Telegram bot
  token pasted into a prompt and captured into the `omp` bank. `06b5bd7` is on
  `origin/main` of a public repository, so the token is public. Revoking it is
  the owner's step; this record does not repeat the value.
- **Fix to the generator.** `run_battery.py` redacts secret-shaped text in every
  rendered row (`<redacted>`, before the 70-character cut). Its pattern list
  mirrors `scripts/secret-scan.sh`.
- **Regenerated, not hand-edited.** The snapshot `eval/data/battery/omp-snapshot.jsonl`
  was checked first (sha256 `c780939b2920daed…`, the prefix the artifact cites),
  seeded into a scratch serve on `127.0.0.1:8897` (`freeze_battery.py seed`:
  1429 rows → 1413 memories, 16 byte-identical rows collapsed, 69 distinct tags),
  then run with `run_battery.py --bank omp`.
- **Diff against the prior artifact, verified.** The K11 rows (lines 22 and 71)
  show `<redacted>` in place of the token. Lines 56 and 68 differ only in the
  memory IDs inside the summary hint (`GET /banks/omp/memories/…`), which are
  generated per seed and so differ on every reseed. Every gold/junk mark, every
  char count, and the H8 gate line (`ranking IDENTICAL; chars 14807 vs 25898 auto
  (+11091, 43% less); fidelity HELD on 17 gold cases`) is unchanged.
- **Not a measurement.** The battery is a dev set, not LongMemEval. No retrieval
  parameter changed. The LongMemEval consultation count stays at **5**.
- **Still open, owner's call.** The live `omp` bank still holds the source row,
  and the gitignored snapshot still contains the token. Neither was edited here.

Next free CONSISTENCY section: **§50**.

## §50 — Correction to §49: the leaked token is removed from history (2026-10-18)

§49 said the source row and the gitignored snapshot were still open, and that
history had not been touched. Both statements are superseded. The history was
rewritten and force-pushed: `main` `20e71a3` → `f170bf7`, tag `v0.9.0` →
`3557aca`. The commit map (old → new) is in `docs/SECRETS.md` §4. The old SHAs
cited in §49 and in `docs/handoff/CLOSING-2026-10-17.md` now name different
commits; those references are mapped there.

- Verified after the rewrite: zero commits and zero commit messages match the
  token pattern. The only file whose content changed in the rewritten commits is
  `eval/relevance/BATTERY-2026-10-16-frozen.txt`.
- The regenerated artifact's numbers are unchanged by this. §49's marks, char counts
  and the H8 gate line stand.
- Still open, and the owner's: revoke the token; delete the `omp` row; the
  gitignored snapshot `eval/data/battery/omp-snapshot.jsonl` still holds the value
  (re-freezing from it must cite a new sha256).
- This is not a measurement. No retrieval parameter changed; the LongMemEval
  consultation count stays at **5**.

Next free CONSISTENCY section: **§51**.

---

## §51 — Trust tier made storable; the auto-injection gate (2026-11-19)

**Not a retrieval measurement.** No ranking parameter, weight or threshold
changed, and LongMemEval was not consulted. Recorded here because it is a
correctness change on the write and inject paths and the consultation count
stays at **5** (the last consultation remains the v0.7.0 baseline's 2, plus
§35's 0).

### What was wrong

`Trust::tier` (`src/api.rs`) — the only parser the retain path consults —
accepted three tiers: `agent_inferred`, `human_stated`, `verified`. Every other
value, **including `untrusted_external`**, resolved to `None` and was stored as
`agent_inferred`. The plan's own schema table
(`docs/plans/2026-11-18-hierarchical-grounded-memory-upgrade.md` §129) and
`src/memory.rs` both name `untrusted_external` as a tier a memory may hold, so
the store's own documentation described a value the store could not carry.

The consequence was not cosmetic: a trust gate on the auto-injection path
refuses exactly that tier. Built against the three-tier parser it would have
been **dead code** — no row could hold the marker, so the filter had nothing to
match, and every test would have passed.

### What changed

- `Trust` gained `UntrustedExternal` at the bottom of the ladder, below
  `AgentInferred`. The ceiling's `downgrade` now bottoms out there instead of at
  `AgentInferred`, so a bank with `maxTrust: "agent_inferred"` excludes
  untrusted content rather than silently re-levelling it.
- `trust` is on the recall wire (`full_hit_json`, `summary_hit_json`) so a hook
  can see the tier it must honour.
- `hooks::recall_section` drops `untrusted_external` rows **before** the
  `MAX_LINES` take, so a poisoned top-ranked row cannot cost a trusted row its
  slot. An explicit `memory_recall` / MCP read still returns those rows: a
  reader who asked has consented, and a tool that silently drops results is
  worse than the risk.

### The rule the gate follows

A row is withheld **on evidence, never on the absence of evidence.** `None`
(the bare wire shape, or a server too old to send `trust`) is kept, and so is
any tier this build does not recognise. Dropping on unknown would turn a missing
field into a silent recall outage — the never-fail contract read backwards.

### Evidence

- `cargo test --locked`: **658 passed, 0 failed** (272 lib + 363 bin + 23 it).
- `cargo clippy --all-targets --all-features --locked -- -D warnings`: clean.
- `cargo doc --no-deps --all-features --locked`: 0 warnings.
- **Load-bearing proof:** with the filter removed from `recall_section`, four
  tests fail (`the_gate_drops_an_untrusted_row_…`,
  `the_gate_runs_before_the_line_cap_…`, `the_gate_can_empty_the_block_…`,
  `the_gate_survives_the_whole_chain_…`). With it restored, all pass. The tests
  fail for the right reason — the poisoning row appears in the injected block.
- Coverage includes a full-chain test through the real router, a real store and
  `hooks::prompt_at` on a real endpoint, not a canned response.

### Deliberately not done

- **No relevance or score threshold on the injection path.** Two prior
  rejections stand (W7b `eb95a0a`; CONSISTENCY §32/§48: no score threshold,
  ever). The trust filter is a deterministic allow/deny on a stored tier with no
  fitted constant, which is why it is a different thing.
- **`maxTrust` enforcement was not extended.** The ceiling already downgraded
  writes; this change only makes its floor nameable. Untouched.

Next free CONSISTENCY section: **§52**.

---

## §52 — Recall failures are now tellable apart on stderr (2026-11-19)

**Not a retrieval measurement.** Nothing about ranking, scoring or the wire
changed. Recorded because it closes a diagnosability defect that the round-2
verification pass named, and the LongMemEval consultation count stays at **5**.

### The defect

An empty recall and a dead server looked identical from outside the process.
`recall_at_fmt` returned `None` for three different reasons — connection
refused, a non-2xx answer, and a 200 body this build could not parse — and all
three produced the same silent hook: exit 0, nothing on stdout, nothing
anywhere else. The reviewing pass had this as "empty framing violates
AGENTS §10"; the verification pass **refuted that** and named the real defect:
the agent and the user cannot tell "no memories matched" from "the server is
down".

§9 (never-fail) and §10 (an empty result says so) are in genuine tension here.
The resolution is that §10 governs output that *claims to be an answer*, and a
hook's empty stdout does not claim anything — it is §9's required silence. So
the fix is on the channel §9 permits, which is stderr.

### What changed

`tracing::warn!` on each failure path in `recall_at_fmt`, naming the mode:

- `recall: <endpoint> unreachable (<err>), injecting nothing`
- `recall: <endpoint> answered HTTP <status> for bank <bank>, injecting nothing`
- `recall: <endpoint> sent a body this build cannot parse (<err>), injecting nothing`

Gated by `RUST_LOG` like every other line, written to stderr, never stdout.
The empty-query path stays silent because it is not a failure — a hook with no
prompt is not a broken recall.

### Evidence

Observed live against the debug binary, three real servers, one run each:

| mode | exit | stdout | stderr |
|---|---|---|---|
| unreachable (`127.0.0.1:1`) | 0 | 0 B | `unreachable (Connection refused (os error 111))` |
| HTTP 404 | 0 | 0 B | `answered HTTP 404 for bank <bank>` |
| 200 + `{"not":"an array"}` | 0 | 0 B | `cannot parse (invalid type: map, expected a sequence …)` |
| `RUST_LOG=off`, unreachable | 0 | 0 B | 0 B |

Pinned by `hooks::tests::the_three_recall_failure_modes_are_tellable_apart_on_stderr`,
which asserts the unreachable and unparseable lines differ from each other, that
neither appears on stdout, and that `off` is silent.

**Load-bearing check, and a trap worth recording:** the first negative check
*passed* with the notes removed, because `hooks` tests invoke the binary through
`main::bin()`, which resolves `target/debug/memory-wire` — and
`cargo test --bin memory-wire` does not rebuild that file. Only after an explicit
`cargo build --bin memory-wire` did the test fail as it should. **A hooks test
that spawns the binary is only as current as the last explicit bin build.** Run
`cargo build --locked --bin memory-wire` before trusting one.

### Gate

659 passed (272 lib + 364 bin + 23 it), clippy `-D warnings` clean, `cargo doc`
0 warnings.

## §53. Round-3 context-pack review — five findings, one false alarm, and a gate that was missing from two doors

**What this is.** The third context-pack review (`research/audits/
context-pack-2026-11-19-round3/`, hydrogen model, 19,809-char reply). Every
finding was checked against the cited line, a run, or the file itself before
adoption; the verdicts are in that directory's `VERIFICATION.md`. No benchmark
was run for this round, so nothing here is a retrieval number and none of it
touched the eval set.

**Adopted, with proof.**

| finding | check | change |
|---|---|---|
| the trust gate existed in Rust and hermes but in neither TypeScript plugin | read both files: `formatRecall` never consulted `trust` | gate added to both; `plugin/integrations/trust_gate_test.sh` executes each file's real `formatRecall` in `node` |
| `docs/ARCHITECTURE.md` said "Redaction happens on write, not on read" | `grep -c redact src/hooks.rs` = 0; `put` has no redaction call | corrected to "redaction is an explicit operation" |
| `AGENTS.md` quoted 10.25 MiB as the current binary | `stat` = 11,141,240 B = 10.63 MiB | corrected, and the line now says re-run `stat` rather than trust the number |
| C-ASK claimed "every number in this pack is `[LIVE]`" | mixed provenance: live, committed, in-sample, derived | corrected to name each |
| `measure_surface.sh` counted `src/` only | `find` showed 695 TS + 927 py + 528 install lines outside the count | reports `plugin/` and `install/` separately |

**The proof that matters, and its negative check.** The trust-gate fix is a
security boundary, so it got the treatment: with the gate in place the harness
reports `leaked=false` and withholds both `untrusted_external` rows while keeping
both trusted ones; removing either gate produces `untrusted_external reached the
block` and exit 1. The "absence is not evidence" rule is asserted in the same
test, so a future narrowing that withholds unlabelled rows fails too.

**One finding refuted, and it was mine.** I initially wrote that AGENTS.md §1's
"gold in 500 of 500 LongMemEval questions" was unsupported because 30 abstention
questions have no gold. Checked: all 30 `_abs` questions **do** carry non-empty
`answer_session_ids` (0 of 30 empty), and `eval/RESULTS.md` already reports the
abstention split honestly as an `overall` row at n=500 and an `abstention
excluded` row at n=470. The objection was arithmetic that sounded right and was
not checked. It is recorded in `VERIFICATION.md` §6a as refuted rather than
quietly dropped.

**Why the missing gate is the round's real result.** Three doors enforce one
policy in three languages, and the two with no test suite were the two that did
not have it. That is not a bug in a plugin; it is the shape of a policy whose
enforcement is duplicated without a shared check. `measure_surface.sh` not
counting `plugin/` at all is the same shape one level up: the repo's own surface
count stopped at `src/`, so 1,622 lines of code that run inside a model's
context were never in the number anyone quoted.

### Gate

Round-3 changes: 5 doc corrections, 2 plugin gates, 1 new test harness. The
`cargo test` gate is unchanged by them (no Rust behaviour moved), and the new
proof is `plugin/integrations/trust_gate_test.sh`, which is the only executable
check the two TypeScript plugins have ever had.

## §54. Batch 1 of the remaining-work plan — the registers were stale in four places

**What this is.** First batch of `docs/handoff/REMAINING_WORK_PLAN.md`. No
behaviour changed; no benchmark was run; nothing here is a retrieval number. The
work was correcting the plan of record against the tree.

**What was wrong, each checked before changing.**

| claim | where | check that closed it |
|---|---|---|
| P2.1 open | `TODO.md` row 4 | `connect::tests::golden_install_shapes`, `src/connect.rs` — a pristine `HOME` plus one `connect` equals golden bytes for seven hosts |
| P4.1 open | `TODO.md` row 4 | `src/connect.rs:535-541` binds the hermes slot by directory name per `find_provider_dir`; the false-positive `wired` check is fixed |
| P3.1 recorder missing | `INTEGRATION_PLAN.md` P3.1 step 3 | `examples/bench_footprint.rs:69` records `DT_NEEDED` via `readelf -d`; only the v0.5.0 byte-compare is unrun |
| G6.8 open | `INTEGRATION_GAPS.md` | `plugin/integrations/hermes/memory-wire/__init__.py:458` implements `system_prompt_block` |

`TODO.md` row 4 also listed G6.4/G6.8/G6.9 as the open set in its header prose;
only G4 is actually open, and G4 is a policy decision rather than a defect.

**Why this is worth a batch.** Every stale row had the same shape: the work
landed, one of two registers was updated, and the other kept the open claim. That
is the same shape as `measure_surface.sh` stopping at `src/` (§53) — a
maintained thing that stopped being maintained — one level up, in the plan of
record. A fresh agent reading `TODO.md` would have been sent to build two things
that already exist.

**The generalisable rule this leaves behind:** a status row is a claim about the
tree, and it decays the moment the tree moves. Check it against a file or a
command before acting on it, including when the row agrees with you.

## §55. Batch 2 of the remaining-work plan — the trust gate's fourth door now has a check

**What this is.** Second batch of `docs/handoff/REMAINING_WORK_PLAN.md`. No
product behaviour changed: the hermes gate already existed and was correct. What
was missing was proof.

The gate was enforced in three of four doors with a check in two of them. Hermes
filtered `untrusted_external` before the take — better than the TypeScript
plugins did when round 3 found them, which did not filter at all — and it had no
executable test, because nothing could run it: a Python plugin that needs a
live hermes runtime and a live memory-wire server.

**The fix.** `plugin/integrations/hermes/trust_gate_test.py` drives the real
`MemoryWireProvider.prefetch` against a local `http.server` stub, so it exercises
the plugin's own code path — endpoint resolution, `_recall`'s request body, the
filter, the block assembly — with no hermes and no network. The endpoint is
injected through `MEMORY_WIRE_URL`, the same variable the real clients read.

**Why `initialize` had to be called.** The first run failed with
`AttributeError: 'MemoryWireProvider' object has no attribute '_base'`. That is
not a defect in the plugin, it is the test missing a step: `prefetch` reads a
field `initialize` binds. Skipping it would have made every query return `""`,
and the test would have passed on an empty block while proving nothing. The
call is in the test with that comment, because the failure mode — a green test
that exercises no path — is the one worth writing down.

**Proof, mutation-checked per door.** `plugin/integrations/trust_gate_test.sh`
now runs all three doors from one entry point. Removing the hermes filter fails
the hermes check (`untrusted_external reached the injected block`); removing the
extension plugin's filter fails only its own check. Each door is independently
covered, so a future door cannot be added without a check and stay quiet.

**Why one runner rather than three.** Three files each naming one door is how the
asymmetry arose: the TypeScript runner's header said "the two TypeScript
plugins", so the question "which doors are covered?" was answered by reading a
comment. The runner now enumerates the doors, so the coverage question has one
answer in one place.

## §56. Batch 3 of the remaining-work plan — occurrence dates on the three doors that dropped them

**What this is.** Third batch of `docs/handoff/REMAINING_WORK_PLAN.md`. The
change serves occurrence dates in the auto-injection path of the hermes plugin
and both TypeScript plugins. `src/hooks.rs` already did this; the other three
doors requested `format: "full"` — which has carried `created_at` on every hit
since TODO #15 shipped — and then dropped the field on the floor.

**Why it matters, and why it is not a ranking change.** `src/hooks.rs` carries
the reason in a comment: H12 measured the date prefix as the single largest
serving-shape lever this project has (≈+13pp overall on the dated HaluMem
instrument, `CONSISTENCY.md` §46). A reader resolving "what did we decide last
week" is blind without it. The change is downstream of ranking — it changes what
a model reads, not which rows were selected — so no `AGENTS.md` §6 or §8 rule
bites, and no threshold is introduced.

**The three doors, now identical.** All four implement the same rule:

| door | where | rule |
|---|---|---|
| `src/hooks.rs` | `recall_section` | `len >= 10` → `[first 10] `, else empty |
| hermes | `prefetch` | same, `stamp[:10]` |
| extension `.ts` | `formatRecall` | same, `slice(0, 10)` |
| opencode `.ts` | `formatRecall` | same, `slice(0, 10)` |

**Degradation is the load-bearing half.** The prefix renders *only* when the
wire carried a stamp. A server older than `created_at` — one answering a bare
array of content strings, which the plugins still accept — renders byte for byte
what it rendered before this change. That is asserted, not assumed: the test
feeds a bare-string array and requires no bracket in the output, and feeds a
short stamp (`"2026"`) and requires the same.

**One thing the live run corrected about my expectation.** I stored a row
without `created_at` expecting an undated hit, and the server returned
`2026-11-19T12:47:55.705Z` — a retain with no occurrence time gets the
*ingest* time. That is correct behaviour, not a bug: the store records when it
learned the fact when the caller does not say when it happened. It does mean
"row without a date" cannot be produced through the current API at all, so the
degradation guarantee is proved against an older *server*, not an older row.

**Proof.** Three layers, because a unit test alone would not have caught the
thing worth catching:

1. **Unit** — the existing three-door runner (`trust_gate_test.sh`) now asserts
   the date prefix, the undated render, and the short-stamp render per door.
2. **Live** — a server built from this tree, rows retained with real occurrence
   dates, and all three doors driven against the same recall response: each
   served `[2026-09-14]` and withheld the `untrusted_external` canary.
3. **Degradation** — a bare-string array renders with no bracket, matching the
   pre-change bytes.

**A trap this session added to the list: `initialize` binds `_base`, and `_bank`
comes from `MEMORY_WIRE_BANK` or config, not an `initialize` kwarg.** My first
live hermes run returned an empty block and the second served the wrong bank. A
provider driven by hand needs both set, or every query answers `""` and looks
like a passing negative.

Gate: 659 tests, clippy `-D warnings` clean, `cargo doc` 0 warnings.

## §57. Batch 4 of the remaining-work plan — the capsule knob reaches the plugin doors

**What this is.** Fourth and last batch of `docs/handoff/REMAINING_WORK_PLAN.md`.
§3 of that plan asked for a decision, not a port: honour `injectionFormat` on all
doors, or document it as Rust-only. The decision, and what was built.

**The decision: honour the environment, not the config key.** The three plugin
surfaces now read `MEMORY_WIRE_FORMAT=summary` and ask the server for capsules.
They do **not** read the bank's `injectionFormat` config key, and that is a
deliberate asymmetry rather than an omission.

The reasoning is a cost argument, and it is checkable in the code: the plugins
already take `MEMORY_WIRE_URL` and `MEMORY_WIRE_BANK` from the environment, so
reading one more variable costs nothing. Reading the config key would put a
second HTTP request on every turn — `src/hooks.rs` already pays one config GET to
read `injectionFormat` and says so in a comment about a session-start costing
"exactly one config GET". Quadrupling that across four doors to buy a knob that
is already reachable through an env var is not a trade worth making, and it
would put a synchronous request on the injection path of every host.

So: **the Rust hook reads both, the bank wins; the plugin surfaces read the env.
Both are documented where the user will hit them.** The asymmetry is named in
README, SKILL.md and the code comment at each site, because a silently different
knob is exactly the failure mode §53 and §54 were about.

**Proof, live.** A server from this tree, one long multi-line memory (293 chars),
driven by all three doors:

| door | `full` | `summary` | differs |
|---|---|---|---|
| extension `.ts` | whole memory, `[2026-06-01]` prefix | 215-char capsule, prefix intact | yes |
| opencode `.ts` | same | same | yes |
| hermes | same | same, `is capsule: True` | yes |

Degradation, asserted in the harness rather than assumed: unset, `""`, `"full"`,
`"SUMMARY_TYPO"` and `" capsules "` all send `format=full`. The test asserts this
on the **request body the server received**, not on the reply, because the stub
answers the same payload either way — a regression that stopped sending the field
would otherwise be invisible. Mutation-checked: replacing the env read with `""`
fails with `MEMORY_WIRE_FORMAT=summary did not send format=summary`.

**Two claims corrected while deciding it.** `README.md` said every auto-injected
*and MCP-recalled* memory carries its date "in-band". MCP recall does not prefix
anything: `full_hit_json` serves `created_at` as a field on each hit, which is
what a structured caller wants, and the prefix is a rendering choice for the
injection path. And the knob was described unqualified as if it worked
everywhere. Both now name which surface does what.

**What was deliberately not done.** No change to the Rust hook (it already reads
both), no new dependency, no new request on any injection path. The capsule
remains off by default everywhere, so this is opt-in behaviour that no existing
user sees a difference from.

Gate: 659 tests, clippy `-D warnings` clean, `cargo doc` 0 warnings.



## §58. A cross-door cap that counts input, not output — round 4, 2026-11-19

The round-4 context-pack review (hydrogen, `gemini-4-hydrogen/xhigh`) was asked
to find bottlenecks, redundancies, fragmentations and integration gaps. It found
one defect in code written earlier the same day, and the finding is worth
recording because of *why* it was invisible.

Both TS plugins (`extension/memory-wire.ts`, `opencode-plugin/memory-wire.ts`)
bounded the recall loop with `i < items.length && i < RECALL_ENTRIES`. That
reads as a cap. It is not one: it bounds the **input scan**, so five untrusted
rows at ranks 0–4 consume the whole budget and a trusted row at rank 5 is never
reached. `src/hooks.rs` and `plugin/integrations/hermes/memory-wire/__init__.py`
filter first and take second; the two TS plugins took first and filtered
second. Both are now filter-first, with the cap expressed as
`lines.length >= RECALL_ENTRIES` on the *emitted* count.

Two things about this are generalisable and neither is obvious from the code:

- **The three doors looked identical and were not.** A cap and a filter that
  both appear in the same loop body is not evidence that two files agree; the
  disagreement is only visible when the input is adversarially ordered.
- **It could not have been caught by the trust gate as it stood.** The existing
  gate tested *that* untrusted rows were withheld. It did not test what happened
  when untrusted rows sat **above** trusted ones, which is exactly the case that
  differs between filter-first and take-first. A guard that checks one property
  does not incidentally check its ordering counterpart.

The new test asserts both directions: a trusted row below five untrusted rows
survives, and seven trusted rows still emit five. Mutation-checked against both
TS doors — reverting the loop bound to `i < RECALL_ENTRIES` fails on each.

**Also verified from the same review, and not acted on.** The comments in all
four plugin files say a score threshold has "no dev set to choose one"; that is
wrong — AGENTS §6 designates `eval/data/locomo/` (~1,530 queries) as the dev
set, and the correct statement is that score thresholds are closed on
determinism grounds (CONSISTENCY §32/§48), not that the data does not exist.
Separately, AGENTS.md §4 documents four MCP tools where the server exposes six
(`memory_supersede` and the historian prompt are missing from the table), and
§3's module table lists 18 of 32 modules against a claimed "22 modules" and
"24.8k lines" for a current 35,298. Both are documentation drift rather than
behaviour, and are left for a dedicated pass rather than folded into a bug fix.

Gate: 659 tests, clippy `-D warnings` clean, `cargo doc` 0 warnings.



## §59. The `connect_*` code-vs-test split, measured (round 4, 2026-11-19)

Round 4 left this explicitly unmeasured — "how much of 6,609 is inline tests vs.
duplicated wiring is not in evidence" — so this closes it rather than speculating.

Measured by the line of `mod tests` in each file:

| file | total | code | tests |
|---|---|---|---|
| `connect.rs` | 2,841 | 1,329 | 1,512 |
| `connect_plugin.rs` | 1,103 | 567 | 536 |
| `connect_ext.rs` | 830 | 292 | 538 |
| `connect_codex.rs` | 857 | 424 | 433 |
| `connect_opencode.rs` | 348 | 241 | 107 |
| `connect_claude.rs` | 324 | 173 | 151 |
| `connect_copilot.rs` | 306 | 191 | 115 |
| **total** | **6,609** | **3,217** | **3,392** |

So the figure is 49% code and 51% tests, against an `src/`-wide average of
roughly a quarter tests. The reading that matters: the `connect_*` files are not
six adapters of duplicated wiring that a shared abstraction would collapse — the
duplication the review inferred from the line count is not there. `connect_ext.rs`
is the clearest case: 292 code lines and 538 test lines, a 1:1.8 ratio. A
`connect_*` adapter's real job is writing a host-specific config file and
verifying the write, which is why its tests outnumber its code.

The practical consequence is that "refactor 6,609 lines into a shared config
abstraction" is not justified by the number the review itself flagged as
unaudited, and the review's own recommendation to audit first is the right one.
What is genuinely shared across adapters — the atomic-write-plus-reread
discipline — is already a single helper: `paths::write_atomic`, called by
`connect.rs:1088`, `connect_codex.rs:188` and `:421`, and `connect_ext.rs:163`,
among others. That is the property that matters, and it is one function rather
than six copies: a host config that fails to parse is refused, not overwritten.

Not a change to behaviour, so no code moved. Recorded so a later agent does not
re-derive it from the line count and propose the refactor again.



## §60. Round 4's other findings — one refuted, four confirmed, none silently actioned

Same review (`research/audits/context-pack-2026-11-19-round4/RESPONSE.md`). Each
finding below was re-checked against the cited line before anything was decided.

**Refuted — "silent fail-open black hole" in the hermes plugin.** The review
read `is_available()` performing no network probe as the plugin hiding a dead
server. It does no probe, and that is documented at
`plugin/integrations/hermes/memory-wire/__init__.py:447-458`: Hermes calls this
during agent init and inside `discover_memory_providers()`, which runs for every
candidate plugin on the box, so a probe would put a 2s timeout in front of
starting the agent. The answer it gives is the one it can give without the
network, and the never-fail contract is what a hook does with the rest. The
reviewer's own recommendation ("stay off `is_available()`, live in diagnostics")
is what the code already does.

**Confirmed and corrected in place — the "no dev set exists" claim, four
sites.** Four plugin files said a score threshold had no dev set to choose one:
the hermes `_recall` docstring and its `prefetch` docstring, plus
`extension/memory-wire.ts` and `opencode-plugin/memory-wire.ts`. AGENTS §6 designates
`eval/data/locomo/` (~1,530 queries) as exactly that set. The real reason
thresholds stay closed is determinism (§32/§48): a cut is fitted on one corpus
and moves when the ranking moves. Four comments were steering a maintenance
agent at a lever §8 forbids re-litigating. Also corrected: `src/main.rs`'s
redact arm claimed "the same service call the HTTP and MCP surfaces would make",
which no longer describes the tree — redact has no HTTP route and no MCP tool.

**Confirmed and left open — the `connect_*` split, now measured (§59).** The
review said the code-vs-test split was "not in evidence". It is 49% code / 51%
tests (3,217 / 3,392), which refutes the inferred duplication and makes a shared
config abstraction unjustified by the line count the review itself flagged.

**Confirmed and left open — AGENTS.md §3's module table.** Lists 18 of 32
modules and states "22 modules / 24.8k lines" against a measured 35,298. Left
for a dedicated pass rather than folded into a bug fix, because it needs each of
the 14 missing modules described rather than a number edited.

**Confirmed and left open — custody asymmetry (TODO row 31).** Verified: HTTP
has `DELETE /banks/:id/memories/:mid` and hygiene, MCP has `memory_supersede`,
and neither has both. This is a surface ruling, not a bug fix. The cheapest
honest improvement is `memory_redact` on MCP — the service method exists, the
`read_only` guard exists, and the tool would be additive.

Gate unchanged: 659 tests, clippy clean, doc 0 warnings, trust gate green.



## §61. Tier A of the execution plan — the plugin gate was wired to nothing (2026-11-19)

`docs/plans/2026-11-19-execution-plan.md` is the plan; this is its first tranche,
and the item worth recording is the one whose absence was structural rather than
a wrong value.

**The plugin door test was wired to nothing.** `plugin/integrations/trust_gate_test.sh`
is cited as the proof for the trust gate in four CONSISTENCY sections
(§53/§55/§58/§60) and in `INTEGRATION_GAPS.md` and `STATE.md`. A grep for its
invocation found it in none of `.githooks/`, `.github/`, or `scripts/`.
`.githooks/pre-commit` ran the secret gates and delegated to the docs gate;
`ci.yml` ran `cargo test` and `cargo clippy`. So the only executable check on the
two doors with no compiler and no type system was a script that ran when a human
decided to run it.

That is the same shape as the defects it exists to catch. Round 3 found the
trust gate missing from both TS plugins; round 4 found the starvation bug in
both. Both were found by a person running the script by hand after the code
shipped. Neither would have been caught by the gate that exists precisely for
them.

Now wired: `.githooks/pre-commit` runs it behind a `command -v node` guard that
prints a line rather than skipping silently, and `ci.yml` runs it as a step
(node and python3 are preinstalled on `ubuntu-latest`, so it needs no setup).
Mutation-checked rather than assumed — restoring `i < RECALL_ENTRIES` in one
plugin makes the hook exit 1. The first real evidence that it works was the
commit that added it: the hook ran all three doors during `131cffb`.

**Also in this tranche, no behaviour change:**

- **genome lint was red** and had been. `E003 register 4` — row 4 is `done` and
  its evidence cell still read as an instruction to a future agent. 27 of 28
  `done` rows carry the `→ [date] <evidence>` grammar; row 4 was corrected in
  place on 2026-11-19 without moving the evidence column. `genome lint` is now
  clean, which matters more than the row: a lint that reports one permanent
  error is a lint nobody runs.
- **`RND_PLAN.md` §6 was titled "the upcoming cycle" for a cycle that closed.**
  W1/W2/W3 are recorded done in §47/§48/§46, but §6.0 listed them in the
  imperative and the header said "Status 2026-10-14" on a document whose last
  section was written 2026-10-16. Reframed as closed-and-kept: §6.0 retains its
  original wording with the outcome appended per item.

**One plan row needed no change and is recorded so it does not get "fixed".**
`docs/BENCHMARK.md` says "4 tools" and "eight subcommands". It is inside a
blockquote declaring §1–§4 describe `0.1.0` and are false of the current tree.
Per AGENTS §7, a historical record that describes a dated build stays.

Gate: 659 tests, genome lint clean, plugin doors green on all three.



## §62. The opencode door was dead on 2.x — found by the probe meant to justify a refactor (2026-11-20)

The B2 plan item was a consolidation question: 101 of the two TypeScript
plugins' code lines are identical, so should they share one core? The probe
that was supposed to decide *how* found something worse, and the refactor is now
the smaller half of the work.

**Both halves of the opencode door were broken, and neither was visible from
this repo.** OpenCode 2.x changed the plugin contract twice over:

- the export shape: v1 was `export default async (input) => ({...hooks})`, v2
  requires `{ id, setup(ctx) }`. The v1 shape fails the v2 loader's schema with
  `PluginModule.LoadError: Plugin must export a default definition with an id
  and an effect or setup function`.
- the install layout: 1.x auto-loaded a flat `plugins/*.ts`, 2.x discovers
  local plugins as *directories* and reads `<dir>/index.ts`. A flat file is
  skipped with no error and no log line at all.

So an opencode upgraded to 2.x kept `wired` from `connect`, kept its config,
kept its MCP entry, and had no memory plugin. `doctor` could not see it,
because `doctor` asks whether the file is ours, not whether the host loads it.

**Verified live on 2.3.2, the version installed on this box**, not inferred
from release notes: the shipped file at the path `connect` writes fails with
that exact message, and the flat path never appears in
`msg="loading plugin"`.

**What makes this generalisable.** Every previous cross-door bug in this
project was a *policy* difference: one door had the trust gate and another did
not (§53), one capped by input and another by output (§58). Those are visible
by reading two files side by side. This one is not: the file was correct for
the host it was written against, and the host changed underneath it. A
plugin-door test that asserts *our* invariants (trust, cap, dates) passes
happily on a file the host rejects at load. The trust gate cannot catch it
because the trust gate never loads the plugin.

**So the test that would have caught it is a load test, not a content test**,
and that is the shape B2 should adopt: for each host, install into a scratch
HOME and ask the *host* whether it loaded us. That is what was done by hand
here (a real `connect` into a temp HOME, then a real `opencode run` against
it), and it is the only check that would have failed.

**The port, verified rather than transcribed.** Hook names came from
`opencode.ai/docs/build/plugins/migrate-v1` and were confirmed against the
2.3.2 binary (`session.hook("prompt"|"context"|"compaction"|...)` is present;
the old `experimental.chat.system.transform` string is not). One v1 assumption
did not survive contact: `session.idle` still exists in 2.3.2 and still carries
`{sessionID}`, but it does not fire under `opencode run` — 31 other event types
arrived over a real turn and idle was not among them. The retain path uses
`session.execution.succeeded`, which does fire and is the narrower claim.

**What was verified, and how.** The hooks were proven to fire, not assumed:
`session.hook("prompt")` and `session.hook("context")` both fire on a real
turn; the plugin loads at the new directory path with no failure; driven
through a stub ctx the context hook recalls and pushes
`## memory-wire long-term memory` onto `ev.system`; and the retain path wrote an
`asked:/answered:` row to a live server. Round trip, not just load.

Installer: `plugin_rel` is `plugins/memory-wire/index.ts`, the version marker
goes 2 → 3, and both install and uninstall remove the pre-v2 flat file. The
legacy removal is not tidiness — a stale flat file beside the new directory is
a user-visible "is memory-wire installed here" that is wrong.

Gate: 660 tests, clippy `-D warnings` clean, `cargo doc` 0 warnings, trust gate
green on all three doors, genome lint clean. Commit `3376b5c`.

Next free CONSISTENCY section: **§63**.

## §63. 2026-11-20 — AGENTS.md §3, three files missing a trailing newline, and a stale table that nothing checked

**The stale table.** §3's module table listed 18 of the tree's 32 modules and
claimed "24.8k lines across 22 modules". The real figure was 35,373. It had been
wrong for months and nothing checked it, which is the whole problem: §3 is the
map a fresh agent reads *before* touching anything, so a table that drifts is
believed rather than ignored. Fourteen modules were absent outright, five of them
whole features (W3 redact, W4 hygiene, W5 grounding, the skills door, the update
path).

The table is now generated from the tree, and `scripts/module_table_check.sh`
grades it in `.githooks/pre-commit`: every `src/*.rs` must appear, every row must
name a file that exists, each per-module count must equal `wc -l`, the row count
must equal the module count, and the headline's two numbers must agree. It does
**not** grade a role line's prose; that is a judgement and still a human's job.

Mutation-checked both ways it can fail — delete a row (`MISSING: sweep.rs`), and
change a count (`COUNT: store.rs is 5127 lines, AGENTS.md says 5000`) — and the
gate exits 1 on each.

**Three files had no trailing newline.** `hygiene.rs`, `grounding.rs`,
`skills.rs`. Two separate consequences, both found rather than theorized:

1. `wc -l` counts newlines, so it reported each one line *under* its true
   count. That is why the first pass of the new table disagreed with itself:
   the generator read Python line counts (646/350/279) and `wc -l` said 645/349/
   278. The fix is a newline, not a number change.
2. It is a quiet violation of the POSIX text-file convention, and the reason a
   `wc -l`-based gate would have been wrong to "correct" the numbers instead.

**Nothing was measured for the number.** AGENTS §7 forbids a hand-edited prose
figure that exists in no artifact; this is the inverse — the figure existed only
in prose and disagreed with the artifact (the tree). The generator is the fix,
and the gate is what keeps the next edit honest.

Next free CONSISTENCY section: **§64**.

## §64. 2026-11-20 — connect_* helpers: six byte-identical functions extracted, and the first thing the new table gate caught

**What was duplicated, measured rather than inferred.** Grepping every
`fn` signature in `src/connect*.rs` and grouping by name found eleven names
appearing more than once. Six of those were byte-identical bodies, confirmed by
`diff` on each pair and not just by a matching name: `mcp_url` (claude,
copilot **and** codex — three copies, not two), `baked` (ext, opencode),
`carries_marker` (both), `is_ours` (both), `preserve_comment` (codex, hermes).
Four of the six differed only in the constant the caller supplied.

Two were *not* duplicated and are worth naming, because a name collision
looks like one from a grep:

- `connect::is_ours` tests a `serde_json::Value` entry for the marker;
  `connect_ext::is_ours` reads a file from disk. Collapsing them would mean
  serializing a value to a string it already holds. Left alone deliberately.
- `version` and `prune_empty_dirs` differ between `connect_ext` and
  `connect_opencode` by the directory they stop at (`extensions` vs `plugins`)
  and by how they treat a non-empty directory. Parameterizing a two-line
  difference to save one copy is not a win.

**The rule, not the lines, is what was worth extracting.** `mcp_url` encodes a
load-bearing convention in three hosts: the bank travels as a `/mcp/<bank>` path
segment because the stateless mount pins the whole subtree and refuses a call
naming a different one. A fourth host that put the bank somewhere else would
produce an entry that looks right and refuses every call — the same failure
shape as §62's dead opencode door, one layer out.

**Shape.** Callers import the shared function directly; there are no same-named
wrappers, because a wrapper whose body is one call adds a hop and a second doc
comment for nothing. Net −138 lines across the six files, +177 for
`connect_common.rs` including its five tests.

**Mutation-checked twice.** Removing the quote/backslash escaping from `baked`
fails `baked_escapes_a_hostile_bank_value_rather_than_breaking_the_literal`;
reducing `carries_marker` to a single-marker test fails
`carries_marker_needs_both_markers`. Both restored and re-run green.

**The §63 gate caught its first real drift on the next commit.** Adding
`connect_common.rs` made the table 32 rows against 33 files, and the seven
connect modules had shifted by the extraction. The generator from §63 plus the
new row is what keeps §3 honest; this is the gate paying for itself on the very
next change rather than the one it was written for.

Gate: 665 tests (272 + 370 + the integration binaries), clippy 0, doc 0
warnings, trust gate green on all three doors.

Next free CONSISTENCY section: **§65**.

## §65. 2026-11-20 — `memory_redact` on MCP: the door-parity gap with a consequence

TODO #34, the row the round-4 review produced and this session narrowed. The
general claim was "one service, three doors, every door exposes a different
subset"; the sharpest instance was that `redact` was reachable from the CLI and
HTTP but not MCP, so **an agent that retained a secret through MCP could not
retract it through MCP**. That is the one asymmetry that is a lockout rather
than an absence: hygiene's missing CLI and supersede's missing HTTP route are
gaps a user can route around, while a credential only ever seen through MCP had
no retraction path at the surface it arrived on.

`MemoryService::redact_memory` already existed and the `read_only` guard already
covered it (`af3a0a5` wired the custody writes). The work was a tool
registration, a dispatch arm, and three tests.

**What the tests caught in the tests.** The first version of the end-to-end test
asserted a secret survived to storage and was redacted by pattern
`sk-live-deadbeef`. It failed with `redacted_rows: 0`, and the reason is
worth more than the fix: **`redact_pii` runs at retain time**, and its OpenAI
rule (`sk-[A-Za-z0-9_-]{8,}`) eats that string before it ever reaches the
store. A test built on it would have been testing a tool against content it
never had to touch. The realistic case for `memory_redact` is precisely the
second pass — a value the first redactor does not recognise, or one added to a
row after ingest — so the test now seeds plain prose that survives the
retain-time redactor, asserts that it is really there by reading it back, and
only then redacts. The comment in the test says this in place.

Second: the tool's `pattern` argument is a **regex**, not a literal (the store
compiles it and refuses an invalid one). The first version of the schema
described it as "literal text", which was simply wrong about the interface a
client would build against. Both the schema description and the test now say
regex.

**Mutation-checked.** Replacing the dispatch body with `let rows = 1;` (a
success with no write) fails the end-to-end test, so the test is load-bearing
rather than decorative.

**Count corrections, because the number is a contract.** Nine places stated the
tool count and all said five or four: `AGENTS.md` §3 table row and §4 prose,
`README.md` ×3, `src/main.rs` (the unauthenticated-port warning), `src/mcp.rs`
(the `HISTORIAN` doc and two "the four tools above" comments), `src/mcp_http.rs`
(the tools/list length assertion, which is what the gate actually caught), and
`docs/INTEGRATION_GAPS.md` ×2. The constants-vs-tools offset stays at one: seven
`memory_`-prefixed constants, six tools, because `HISTORIAN` is a prompt.

Gate: 667 tests, clippy 0, doc 0 warnings.

Next free CONSISTENCY section: **§66**.

## §66. 2026-11-20 — doctor names every bank side by side, and the resolved one even when it is empty

C2's deliverable, and the smallest one in the plan: one command instead of three
reads. The plan's own words were "the one thing worth adding is a single command
that names both banks and their counts side by side, so the choice is one read
instead of three."

**What was already there.** `doctor::collect` called `bank_memory_counts` —
a `GROUP BY bank_id` over `memories`, already sorted largest-first — and then
reduced it to `elsewhere_at`, which keeps only the single largest bank when the
resolved one is empty. The screen therefore said "bank X holds no memories; Y
holds 4241" and stopped. That answers *where did they go*. The question a user
actually faces is *which one should be authoritative*, and that is a choice
between named banks, so naming one is not enough.

**What was added.** `Report::banks_by_memories`, the full list, rendered as a
block. Nothing else: no migration, no auto-move, no ranking suggestion. The
module doc says so in place, because the tempting next step is exactly the thing
`BANK_IDENTITY.md` forbids.

**The resolved bank is listed even when it holds nothing.** This is the part that
took a second look. A list built from `memories` rows cannot contain a bank with
zero rows, so the one bank the user's hooks actually point at was the one bank
missing from its own comparison — the screen would say "here are your banks" and
omit the one that matters. It is appended by hand with `0` and
`<- resolved here, holds nothing`, and the column width is shared with the real
rows so it aligns.

**Verified against the real store.** Output on this box, load not measured (this
is a read-only render, not a benchmark):

```
banks by memories:
       4241  omp
       1339  memory-wire
        540  dsh-self-improve
         54  default
          4  ops
          2  tsgate-1385352
          1  artificial-route
          1  job-outreach-audit
          1  talent
          0  ishan-parihar-memory-wire  <- resolved here, holds nothing
           Pick one with `--bank <id>`, or set MEMORY_WIRE_BANK. Nothing is moved:
           which bank is authoritative is your call, not this tool's.
```

The block is suppressed below two banks: one bank is not a choice, and the
resolved bank already appears in the header.

**Mutation-checked.** Removing the hand-appended zero row fails
`the_bank_breakdown_names_every_bank_and_marks_the_resolved_one`, including its
ordering assertion.

Gate: 668 tests, clippy 0, doc 0 warnings. `docs/BANK_IDENTITY.md` documents the
new block next to the warning it complements.

Next free CONSISTENCY section: **§67**.

## §67. 2026-11-20 — C2(b) is not a defect on this box, and the part that is real is a release

The plan's C2 said two live operational defects, both observed. (a) was the
empty resolved bank, and it was real — §66's output is it. **(b) does not
reproduce as described, and the reason matters more than the correction.**

The claim was "wired hosts point at the installed binary, not the running one",
with `doctor --all-hosts` printing a finding. What it actually prints here:

```
copilot-cli  detected=yes wired=yes
  finding  entries point at `/home/ishanp/.local/bin/memory-wire` but this
  binary is `.../target/debug/memory-wire`.
cursor       detected=yes wired=yes
  finding  ... same ...
```

Every word of that is true, and the conclusion "re-run `connect`" is wrong. The
hosts point at `~/.local/bin/memory-wire` — **the installed binary**, which is
the correct thing to point at. The "wrong" binary in the message is the one
`doctor` was *run from*: a `target/debug` dev build. `connect` uses the running
executable as the source of truth, so running it from `target/debug` would
rewrite every host to a debug path that a `cargo clean` deletes. The finding is
G6.9 working exactly as designed — it compares what is wired against what is
running, and the operator chose to run a dev build.

**The correct action is to run `connect` from the *installed* binary**, not from
the tree. On this box that is:

```bash
~/.local/bin/memory-wire connect
```

I did not run it. It rewrites `~/.claude.json`, `~/.copilot/`, `~/.cursor/`,
`~/.config/opencode/` and `~/.hermes/config.yaml` — five of the user's live
agent configs, outside this repository, and the plan's own instruction was that
this is the user's call. Recording the command and the reason is the honest
handoff; running it unasked is not.

**What is genuinely out of date: the installed binary.** Measured:

| | version | size | DT_NEEDED |
|---|---|---|---|
| `~/.local/bin/memory-wire` | **0.9.0** (Oct 20) | 9,265,408 | — |
| `target/release/memory-wire` | 0.10.0 at `6a2a125` | 11,166,048 (10.64 MiB) | 3 |

The installed build predates 54 commits and the `v0.10.0` tag. It also predates
`memory_redact` (§65) and the new doctor block (§66), so the hosts wired to it
cannot use either. Closing that gap is the release action in §68/C4, not a
`connect` re-run.

**The stale `serve.json` is a third, smaller thing.** `daemon status` reports
`pid 1371296 (no such process)` and calls the state file stale, while a real
server is listening on 8888 as pid 1295. The `daemon` subcommand and the
running server disagree about which pid owns the port, because pid 1295 was
started outside `daemon start`. `daemon start` clears the stale file, so the
documented recovery is one command — recorded, not run, for the same reason as
above.

Next free CONSISTENCY section: **§68**.

## §68. 2026-11-20 — release readiness, measured, not cut

AGENTS §11: "Do not tag, publish, or cut a release unless asked." This is the
measurement the plan's C4 asked for, with the decision left where it belongs.

**Footprint, the load-bearing property.** `target/release/memory-wire` at
`6a2a125`:

| | this build | v0.7.0 baseline (§1) |
|---|---|---|
| size | 11,166,048 B = **10.64 MiB** | 10.25 MiB |
| `DT_NEEDED` | **3** (`libgcc_s`, `libm`, `libc`) | 3 |

No dependency was added, and the three entries are the same three. The
competitive position in AGENTS §1 holds: one static binary, three shared
libraries, no daemon required.

**Distance.** `v0.10.0-54-g6a2a125` — 54 commits past the tag, all of them
reviewed and gated: Tier A (three gates wired or corrected), the opencode v2
port (§62, a door that had never loaded on its named host), the connect helper
extraction (§64), `memory_redact` on MCP (§65), and the doctor bank breakdown
(§66).

**What is not in this build and should be decided before a tag:**

- C3, PersonaMem v2 at 37.8% (1,872/4,954). The run is finished and its output
  directory is `.gitignore`d deliberately, because it wrote memory rows verbatim
  and one held a pasted token (§14). Recording the aggregate with the artifact
  path named as uncommitted is the cheapest honest option, and it is the
  *user's* ruling, not mine.
- The stale installed binary: 0.9.0 from Oct 20, 54 commits behind. A release
  does not fix that by itself; `install/get-memory-wire.sh` or a manual
  `update` does.
- `serve.json` naming a dead pid while a real server listens (§67).

**Not done here, deliberately:** the tag, the three-Linux asset build, the
`gh` publish, and the CI disable/re-enable pair that `scripts/build-release.sh`
requires. Those are the user's call and cost nothing until made.

Next free CONSISTENCY section: **§69**.

## §69. 2026-11-20 — context-pack round 5 (Hydrogen/xhigh): the review found two real defects I had shipped

Fifth round of the fresh-context review protocol. Venue `aistudio`,
`gemini-4-hydrogen` at `xhigh`, page 340, reply 22,209 chars, verified line by
line in `research/audits/context-pack-2026-11-20-round5/VERIFICATION.md`.

**Why this round and not a re-run of round 2.** Round 2 asked the same question
and its headline was adopted. What changed is the *evidence*: a door turned out
to have never loaded on its host (D1), round 4's falsifier became measurable
(52% of `connect_*` is inline tests), and three gates were wired that had run
nowhere (D5). Round 4 itself was **never verified** — sent at 23:52 and no
`VERIFICATION.md` written — so this round's first job was to re-check its two
live claims. Both were already closed by the next morning's commits (D0).

**The reviewer's headline, adopted with a correction to my framing.** It chose
(B) verification over (A) per-turn injection, and the causal chain is the
strongest thing in the reply: `trust_gate_test.sh` ran nowhere; it then missed
the post-slice starvation bug and the export-shape bug; `golden_install_shapes`
verified self-authored bytes and therefore could not see that opencode 2.x
never loads a flat file; `memory_redact`'s first test used a string its own
redactor eats. Every recent high-severity defect came from a check that ran
nowhere or verified the wrong thing. I had framed C-ASK as (A) vs (B) when the
pack's own evidence already favoured (B).

**Two real code defects, both in code I wrote this session:**

1. **`injectedQuery` cached an empty block across a failed recall**
   (`opencode-plugin/memory-wire.ts`). `var block = Array.isArray(items) ? … : ""`
   then `injectedQuery = query` **unconditionally**. A failed `post` therefore
   cached `""` under the query, and the next turn with the same prompt hit
   `query === injectedQuery` and injected nothing — a transient outage froze
   recall until the user retyped. I rewrote this file in B0 and verified it
   *loads* and *injects*; I never exercised the failure path.
   **Fixed**, with the cache write now guarded on `Array.isArray(items)` and
   the failure branch clearing it so a recovered server is picked up next turn.

2. **`"…and N more"` understated the omitted count** (`src/hooks.rs`,
   `hermes/__init__.py`). The footer printed `hits.len() - MAX_LINES`, but the
   loop can exit on the **character** cap before reaching `MAX_LINES`, in which
   case the real remainder is larger. Both languages share it because I ported
   the Rust shape to hermes. **Fixed** in both, with a `shown` counter, and
   with a new Rust test that reproduces the early-break path — every existing
   test used hits small enough that the line cap was always binding, which is
   exactly why it survived. Mutation-checked: restoring the old footer fails
   the new test.

**One latent divergence, filed rather than fixed (2c).** The TS doors skip
blank content before the take; Rust and hermes count it. Verified as a
difference, then narrowed: `src/api.rs:749` rejects blank content on every
retain path, so a blank row cannot be written by this build. The schema has
`content TEXT NOT NULL` with no `CHECK`, so it is *schema-legal* — an older
build or a raw insert could produce one. Filed with that reasoning rather than
fixed, because a change made because a review mentioned it, with no case that
reproduces, is a change made on assertion (AGENTS §8's lesson).

**Three of my own arithmetic errors, all caught by the reviewer recomputing
rather than reading:**

- `B-DELTA` D6 said "7 modules" over a table of 8. The sums were right; the
  count was a slip.
- `B-DELTA` D2 said "six byte-identical helpers" and tabulated five. The sixth
  is `version`, which I left in place because its two copies differ by a
  comment. Now named in the table so the count is checkable.
- `B-DELTA` D7 said the footprint delta was "+5 KB". It is **+24,808 B
  (+24.2 KiB)**, and 11,166,048 B is **10.65 MiB**, not 10.64. That made
  `AGENTS.md` §1 stale; corrected in the same commit, with the sentence that
  already warned about this now recording its second instance.

**What the reviewer asked for that the pack lacks, and it is right:** live
end-to-end evidence. `agent-memory-bench` (TODO row 10) is still open, so every
ranking above is inference from static retrieval benchmarks and unit checks.
Recorded as the honest limit of the round.

**Nothing in the reply was refuted.** Across five rounds that is unusual, and it
is evidence the pack was specific enough to be checkable.

**Convergence worth noting:** rounds 4 and 5 independently reached the same
instrument for the `connect_*` question — an *enumerated parity check sourced
from `Host::ALL`*, not a shared trait — from different evidence. That is the
strongest signal in the whole review record, and it is now the shape to build
next.

Gate: 669 tests, clippy 0, doc 0 warnings, trust gate green (now 8 checks,
including two new ones for the opencode cache rule).

Next free CONSISTENCY section: **§70**.

## §70. 2026-11-20 — the rulings round, and the four errors it caught in my own work

A **rulings round** rather than an audit round: the plan written this session
ended with three decisions waiting on the operator and no artefact settled any
of them. Pack at `research/audits/context-pack-2026-11-20-rulings/`, verdicts in
`VERIFICATION.md`. Hydrogen at default effort.

Nothing in the reply was refuted. That is the second round in a row with that
property, and it is evidence the pack was specific enough to be checkable.

**R1 — fence, don't extract. And my cited cost was misattributed.** I had used
the round-5 footer bug as the cost evidence for the TypeScript door duplication.
Verified false: `grep -c "and .* more"` returns 0 for both TS doors and 3 for
`src/hooks.rs`. The TS doors render no footer. Their measurement settles the
rest — `git log -L` over the 8 shared functions shows divergent history for
`textOf` and `bank`, **both of which are commits I made today**, so before this
session the copies had identical history. The honest reading is that extraction
buys nothing *observed*.

**My fence was the wrong instrument and they showed why.** `door_core_check.mjs`
compared declarations as bytes, comments included. The two `formatRecall` doc
comments already differed, so it was red on day one until **I reflowed a comment
to satisfy it** — the source bent to the check. Deleted. Replaced with a
behavioural comparison in the trust gate: extract each door's real
`formatRecall`, run both against 7 shared fixtures, compare the output.
Mutation-checked: dropping the blank-row guard from one door makes it fail.

**R2 — the parity suite was misclassified and my own plan reproduced the
failure class it names.** I called it "Tier 1 by my own classification" and
listed it as operator-owned in the same breath. Worse, I specified it as
"CI-only" while `AGENTS.md` says the Actions quota is exhausted and `ci.yml`
fires only on PR, dispatch and `v*` tags — a suite that runs nowhere. That is
the exact defect the round exists to name.

**R3 — measure now, and one real error in my plan.** Plan §3.1 attributed
`10.65 MiB` to "`v0.7.0`'s baseline". `AGENTS.md` puts v0.7.0 at 10.25 MiB and
10.65 at `6a2a125`. My sentence was wrong. Also verified:
`build-release.sh --check` builds and verifies without uploading, so the
three-Linux set *can* be measured safely — the pack said it could not.

**Audit findings, all verified:**

- **A tenth site for the tool count.** TODO 34 listed nine places it corrected
  and missed hermes, whose `get_tool_schemas` said "the same four tools" when
  MCP serves six. Hermes serves **four** — it lacks `memory_redact` and
  `memory_supersede` — so the number was right and the *claim* was stale.
  Docstring now names the four and the two it omits.
- Row 37's acceptance was struck through while its status still read `open`,
  so a finished row was counted in the open total.
- `opencode-plugin:213` should be `:215`; TODO 4 said "seven hosts" where
  `Host::ALL` has 8.
- **No evidence classes.** I wrote the `[LIVE]`/`[CERT]` convention into my own
  skill notes and then used none of it.

**What the plan did not see, and should have:** a per-host write-then-read smoke
test (TODO 35's dead door was found by accident), and the question of *why*
rendering policy lives in the doors at all — the server already serves
`format=summary` and an opt-in `toon`, which would make the doors thin and
parity nearly trivial. Both adopted as new work.

Gate: 673 tests, clippy 0, doc 0, trust gate 9 checks.

Next free CONSISTENCY section: **§71**.

## §71. 2026-11-20 — release readiness measured (R3a), load 27, and the count corrected

The rulings review ranked R3 first: measure now, keep the cut as a separate and
later word. **Measured, not cut** — AGENTS §11 puts tagging and publishing with
the operator, who has said release comes after development is final.

- **Footprint: 11,168,928 B = 10.6515 MiB**, `DT_NEEDED` = 3, from a
  `--release --locked` build at `333185b`.
- **Growth over `v0.7.0`: +421,024 B = +0.4015 MiB = +3.92%.** AGENTS §1 warns
  that the default build must not "grow materially" and defines no number, which
  the reviewer correctly flagged as unpriced. +3.9% across 113 commits and a
  whole release cycle is the figure; whether it is material is the operator's
  line to draw, not mine.
- **`build-release.sh --check` exists** (`DO_UPLOAD=0`, "build and verify,
  never upload"), so the three-Linux set can be measured without publishing.
  The pack said this was "not in evidence" — it was wrong, and the reviewer was
  right to say so.
- **The commit count is 66 past `v0.10.0`**, not the 59 and 60 the plan and the
  rulings sheet stated at different moments. `v0.10.0` is a real tag;
  `v0.9.0..HEAD` is 96. A pack that states a moving number as a fact is
  defective, and that is the reviewer's audit item 5.

**This is not a quiet-box measurement.** `loadavg` was 27.19 / 25.37 / 25.83 on
24 cores at the time. Per AGENTS §7, a footprint figure at that load is a range
at best. The *byte size* of a linked binary does not vary with load — unlike a
latency or RSS figure — so the number stands as a size, and is labelled here as
taken under load for honesty rather than because it perturbs the result.

**Not done, deliberately:** no tag, no publish, no asset set, no install over
`~/.local/bin/memory-wire` (still 0.9.0). Each is the operator's call, and the
installed binary is 66 commits behind the tree.

Next free CONSISTENCY section: **§72**.

## §72. 2026-11-21 — executing the plan: the unmeasured gap, and four bugs in my own check

The 2026-11-21 plan's top item was that nothing in the repository verified a
memory written in session 1 reaches a model's prompt in session 2, on any real
host. Verified before building: `grep` across `tests/` for `before_agent_start`,
`ev.system`, `inject` returns nothing, and none of the 22 integration tests
drives a host and reads back what it injected.

**Shipped: `plugin/integrations/door_roundtrip_test.py`**, wired into
`trust_gate_test.sh`. It starts a real memory-wire on a free port, seeds a marker
through the real retain API, then drives each door's own entry point and asserts
the injected block carries the marker. All three doors pass. Mutation-checked:
making the opencode context hook return immediately -- a door that loads and
injects nothing, which is TODO 35 exactly -- fails it.

**Four driver bugs, each of which looked like a door defect and was not:**

1. `node -e` does not pass argv after `--` the way a script file does. Guessing
   at the indexing produced `undefined` twice.
2. `setup()` takes **one** argument; `session` and `event` live on the context.
   Passing a second argument with `session` in it made `ctx.session` undefined
   and `setup` registered nothing -- the same silent no-op the export-shape
   check exists to catch, reproduced in the check itself.
3. The opencode context hook mutates `ev.system` **in place** and returns
   nothing. Asserting on a returned object failed for a reason that had nothing
   to do with the door.
4. The opencode door needs the `prompt` hook fired before `context` has a query.
   Firing only `context` correctly injects nothing, which is the door working.

Each is the same lesson: **run the check against the real code, not against a
copy of the logic or an assumption about its signature.**

**Layer 2 is present and skipped loudly.** `claude` and `opencode` both have a
headless CLI on PATH, and a real drive would rewrite the operator's live host
config, which a check must not do. The skip names both hosts and says why. A
silent skip is how TODO 35 stayed invisible.

**Also shipped from Tier 1:**

- `scripts/count_claim_check.sh` (wired into pre-commit). Eleven prose counts
  have drifted; this sources each from the code and compares. Its first version
  flagged hindsight's 8 and agentmemory's 54 as errors, because
  `INTEGRATION_GAPS` compares surfaces in a table where each cell is a different
  project. Excluding table rows and competitor-naming lines is now the comment
  above the loop. Mutation-checked: restoring "Six" fails it.
- The door-parity ruling in `INTEGRATION_GAPS.md`: the asymmetry stays, with a
  rule applied to all four gaps, the cost stated, and the one thing that would
  reopen it (a concrete caller, not an empty table cell). Two review rounds
  raised this and neither answered it.
- The row-inclusion invariant (`the_included_row_ids_are_the_invariant_across_the_door_policy`),
  which pins *which row ids* reach the block rather than how they render. Four
  of the record's auto-injection defects were inclusion bugs; none could be
  caught by a rendered-output comparison, because the doors legitimately render
  differently.

**The plan-review round did not return a reply.** The pack was posted inline to
`gemini-4-hydrogen/high` (91,464 chars, page 372) after two correct refusals
(a file attachment on a venue with no file input; a short composer fill), but
the page was recycled before the reply was read -- another session was driving
the same browser. Recorded in `notes/SEND-NOT-COMPLETED.md`. The plan was
executed on its own evidence with every claim re-checked by hand.

Gate: 674 tests, clippy 0, trust gate 11 checks, count gate green.

Next free CONSISTENCY section: **§73**.

## §73. 2026-11-21 — two corrections to §67 and §68, and the stale number in both

Appended, not edited: `docs/CONSISTENCY.md` is append-only (§7 of AGENTS), so a
wrong claim in an earlier section is corrected by a later one rather than
rewritten.

**§67's claim was half wrong.** It says the installed build "predates
`memory_redact` (§65) and the new doctor block (§66)". Verified against the tag:

| claim | verdict | evidence |
|---|---|---|
| predates `memory_redact` | **correct** | `git show v0.9.0:src/mcp.rs \| grep -c memory_redact` -> 0; `src/mcp.rs` at HEAD -> 3. The tool was added in `b3ecc3b`, after v0.9.0. |
| predates the new doctor block | **wrong** | the bank-finding block was added in `bde4b6a`, which is `v0.6.0~4` -- five versions *before* 0.9.0. `memory-wire doctor` on this host prints it correctly right now: `finding  bank 'ishan-parihar-memory-wire' holds no memories; 'omp' holds 4241.` |

The second row is the one that matters: a doc claiming a capability is missing
when it shipped five versions earlier is worse than no claim, because the reader
stops looking.

**§68's closing line is the same defect one file over.** §68 ends "Next free
CONSISTENCY section: **§68**" while the file was at §72 when I read it and is at
§73 now. `AGENTS.md` §13 carried the identical hand-written number and I removed
it earlier today after finding it stale for the third time (§36, then §50, then
§72). This section does the same here: **the file's own last section is the
answer, and a hand-maintained cross-reference to a file that grows by appending
is the defect, not the number.** There is deliberately no "next free section"
line at the end of this section.

**Why this is in CONSISTENCY rather than a quiet edit:** the file's purpose is to
be the record of what was measured and what was rejected. A claim that misdescribes
the binary is a measurement error, and it belongs where the measurements are.

Gate: docs-check, count gate, module table. No code changed.

## §74. 2026-11-21 — full-scale execution: what shipped, what was measured, what is blocked

Executing `docs/plans/2026-11-21-remaining-gaps-plan-v2.md` at the user's request.
Four commits, all gated.

**Shipped.**

| commit | what |
|---|---|
| `6df26dd` | `doctor` names the *input* that produced an empty bank, not just the flags. `paths::BankSource` + `bank_source_in` report which rung of `resolve_bank_with` resolved it, and the fix line differs correctly between env-sourced and derived banks. |
| `34237bf` | `POST /banks/:id/memories/:mid/supersede` (supersede had an MCP tool and no HTTP route) and `memory-wire hygiene` (hygiene had an HTTP route and no CLI). Both verified live. |
| `59a2919` | TODO 36 closed as *deliberately not extracted* with the measured reason; TODO 38's real-drive block recorded with its evidence. |
| `d86d200` | the plan itself. |

**Two of TODO 31's three claims were already false**, and I corrected the row
rather than the code: `memory_supersede` is a real MCP tool (the set is pinned
at 6 by `tools_list_should_show_six_annotated_tools`; `memory_historian` is a
prompt, not a tool), and `memory-wire grounding` is a real subcommand. What was
actually missing is narrower and is what I built.

**Measured, free, after the changes:**

- **LoCoMo dev (row 2)**, `cargo run --release --example locomo`: R@10 94.2%
  (vs 93.3%), R@20 98.0%, NDCG@10 73.6% (vs 70.7%), MRR 71.8% (vs 68.0%),
  R@pool 100.0%. Per-query R@5: 57 improved, 35 regressed, 1,439 unchanged.
  **Load average 32.37 on 24 cores** at the time, so this is a ranking
  measurement and not a latency one.
- **Relevance battery (row 3)**, `run_battery.py --bank omp`: **H8 gate held**
  — ranking IDENTICAL, auto-injected chars 16,173 vs 27,606 (**41% less**),
  fidelity held on 17 gold cases.

**Not run, with the reason:**

- **LongMemEval-S (row 5) — deliberately not run.** The dataset is present, so
  it was runnable, and I chose not to. Today's changes are doors, a doctor
  line, and docs: none touches ranking, fusion, the candidate pool, or the
  budget trim. Running the test set to confirm that would spend one of the
  five counted consultations for zero new information about the change.
  §6's rule is that a consultation is for measurement or release acceptance,
  and this is neither.
- **agent-memory-bench (row 7, TODO 10) — blocked twice over.** The repo is not
  cloned, and the run needs an answering model plus Docker, which is the user's
  budget to agree (§7). Recorded, not attempted.
- **AMB / PrecisionMemBench (rows 4, 8) — blocked on external state.** The
  AMB clone at `../_audit/amb` is gone, so the free 10-second retrieval run
  cannot execute without re-cloning and re-patching the provider.
- **Rows 9-11 (OAMB, MemBase, memorybench, OmniMemEval) — need a paid model.**
  OAMB and MemBase also re-run LongMemEval, so each is a test consultation on
  top of the cost.

**The operational gap is still open and is the user's call:** the installed
binary is 0.9.0, 68 commits behind, and verifiably lacks `memory_redact`. This
host's hooks resolve to bank `ishan-parihar-memory-wire`, which holds no
memories, while `omp` holds 4,241. `doctor` now names the fix and the command;
running it rewrites five live host configs, so it was not run.

Gate: 676 tests, clippy 0, doc 0, module table 33/40,388, count gate.

## §75. 2026-11-21 — v3 execution: three defects found by looking, one by testing

Executing `docs/plans/2026-11-21-remaining-gaps-plan-v3.md` at the user's request.
Three commits, all gated.

**Shipped.**

| commit | what |
|---|---|
| `1fcde7d` | Tier 1. `src/mcp_http.rs` said "four tools" in three places and serves six; `INTEGRATION_GAPS.md`'s comparison table said 4 and "all 4"; both plans of the same date now carry supersession markers. |
| `c425f1e` | The count gate now scans `src/`, which is where the first defect hid. It checks the numeric form of `N tools` and `N hosts` against the same two authorities the rest of the gate uses. |
| `ed96bbd` | `POST /banks/:id/memories/:mid/redact` -- the last door `redact` was missing. |

**The defect found by testing the new route, not by reading.** An invalid regex
returned `500 storage error`. `StoreError::BadInput` fell through
`http_error`'s catch-all, so a caller who mistyped a pattern was told the server
had failed. It now maps to `400 invalid content` with the fixed string, not the
regex engine's prose. This was reachable before through the CLI and MCP, so it is
a correction to the frozen-contract table rather than a new-route detail.

**The defect found by reading, and why the gate missed it.** `mcp_http.rs` said
"four tools" while serving `Server::tools()`, and the test named
`a_client_can_reach_the_four_tools_...` passed the whole time -- its *assertion*
compared against `Server::tools()` rather than a literal, so nothing failed. Only
the name and the docs were wrong. That is a documentation defect and not a
coverage one, and the distinction is why it survived review.

The count gate did not catch it because it scanned `AGENTS.md`, `README.md` and
`docs/INTEGRATION_GAPS.md` and never looked at `src/`. Invisible by
construction. It now does, mutation-checked both ways: a bad count in
`mcp_http.rs` and a bad count in `connect.rs` each fail with the file, the line,
the claim and the code's number.

**Measured, free, after the changes:**

- **LoCoMo dev:** R@5 86.0% (vs 84.5%), R@10 94.2% (vs 93.3%), R@20 98.0%,
  NDCG@10 73.6% (vs 70.7%), MRR 71.8% (vs 68.0%), R@pool 100.0%. **Load 23.71 on
  24 cores**, so this is a ranking measurement and not a latency one.
- **Relevance battery:** **H8 gate held** -- ranking IDENTICAL, auto-injected
  chars 16,034 vs 27,766 (**42% less**), fidelity held on 17 gold cases.

Both are identical to §74 within rounding, which is the expected result for a
batch that touches doors and docs and no ranking code.

**Footprint:** release build **10.73 MiB** (was 10.65), `DT_NEEDED` still **3**.
No dependency added. The competitive position in AGENTS §1 holds.

**Deliberate deferral:** hygiene gets no MCP tool. A hygiene scan is a
maintenance job a human runs, not something an agent reaches for mid-session, and
a 7th tool moves a count asserted in AGENTS, README, `mcp_http.rs` and a pinning
test. Recorded in TODO 31 as a decision so it is not re-opened as an oversight.

**Still not run, unchanged from §74:** LongMemEval-S (a consultation spent to
confirm what two free harnesses already show), agent-memory-bench (needs an
answering model and Docker -- the user's budget), AMB/PrecisionMemBench
(`../_audit/amb` is gone).

Gate: 677 tests, clippy 0, doc 0, both count lines, module table 33/40,561.

## §76. 2026-11-21 — a doctor that went quiet in the state that mattered most, and a rulings round

**The R4 fix, and why the old behaviour was wrong rather than merely thin.**
`memory-wire doctor` printed `Server: up` on a host where `memory-wire daemon
status` printed `not running: serve.json points at pid 1371296`. Both measured
truthfully; the doctor was still the one that lied, because it answers the
question an agent actually asks. Two mechanisms, not one:

1. `stale_serve_at` read `/proc/<pid>/exe` and used `?` on the result. A dead
   pid makes that read fail, so the function returned `None` — and its own doc
   comment listed "a dead pid" among the cases where it is *deliberately*
   quiet. The choice was documented; it was still the wrong outcome.
2. Its only caller was gated on `report.server == ServerState::Up`, so in the
   `Down` state the function was never reached at all. The dead-pid branch was
   unreachable from `collect`.

Fixed both: the dead pid is reported in its own words, distinct from a stale
build because the remedies differ (remove the state file vs restart the
server), and the call is no longer state-gated.

**Measurement.** This host, 2026-11-21: pid 1295
(`~/.local/bin/memory-wire`, 0.9.0) has held 127.0.0.1:8888 since Nov 17;
`serve.json` named pid 1371296, dead. The doctor's stale-serve check had one
job and it produced nothing.

**Mutation check.** `a_dead_serve_pid_is_reported_as_a_stale_state_file`
passes against the fix and fails when the swallowing `return None` is
restored. Recorded because the first attempt at this check ran the test
against `cargo test --lib`, where `doctor` is not compiled (it is a
`src/main.rs` module, tests under `--bin memory-wire`) — so the "passing"
mutation run was vacuous and would have looked like a green mutation check
that proved nothing.

**Rulings round.** Sent an inline pack to `gemini-4-hydrogen` on aistudio
(48,046 chars in, 20,793 out). Spec sha256 `1e3a04d2303de735…` (46,672 B),
drift gate clean, mutation battery 5/5. Five rulings: release now (gated on
R4(b)); `connect --bank omp`; defer agent-memory-bench until release + connect
land; fix the doctor silence; run LongMemEval-S once at the release boundary,
not as an inner-loop instrument.

**A correction to my own pack, which is the reason this section exists.**
`ASK.md` told the reviewer the host banks resolve to `omp` (4,246 memories).
Diagnosing R4 properly found three pools: the default DB
`~/.local/share/memory-wire/memory.db` holds **6,262** and is the one the
running server serves; `banks/omp` holds 4,246 and is unserved; `banks/
ishan-parihar-memory-wire` holds 5 and is what the hooks resolve to. The
recommendation stands, the premise did not. `connect --bank omp` and the
restart are not independent choices — the restart changes which pool is live
and the 6,262-row DB stops being served by that process. That is the
operator's call and the pack should have said so.

**Not a test-set consultation.** No LongMemEval number was produced or read.
The 2 consultations counted in §34 stand.

**Load at measurement:** not load-sensitive (no timing claims).

## §77. 2026-11-21 — plan v4 Tier 1 executed: two docs, one gate, and a count I got wrong

**What landed.** `docs/plans/2026-11-21-remaining-gaps-plan-v4.md` proposed four
items. All four are done, all on 2026-11-21.

| # | item | commit |
|---|---|---|
| 1 | doctor names a dead serve pid + unadopted server | `9b2782d` |
| 2 | OPEN_HOOK item-2 contradiction repaired | `19d265f` |
| 3 | INTEGRATION_AUDIT status line, `[V]`/`[C]` legend clarified | `5950ddf` |
| 4 | citation-name gate, mutation battery 5/5 | `0aaefb5` |

**#2 was not a staleness problem.** The correction block at line 27 of
`OPEN_HOOK_RECALL_RELEVANCE.md` said the score is no longer discarded; item 2,
eight lines below, went on saying `recall_at` deserialises to `Vec<String>`. A
correction above the text it corrects is a second wrong thing, and the wrong one
reads as a finding. Repaired to the real state (`recall_at` at `hooks.rs:727`
returns `Option<Vec<ScoredHit>>`, `ScoredHit` at `:516`, `recall_section` at
`:680-706` never reads `score`).

Its citation was worse than stale: `src/api.rs:1903` for
`recall_should_score_with_the_fused_rrf_value`. The test is at **3132**; line 1903
is a bare `}`; and at `36bb947`, the commit that document pins itself to, it was
at **2168**. It never pointed at its target.

**#3 corrected my own first draft.** I wrote F6 up as "still open, and
deliberate" before checking. It had been explained on 2026-10-15: `memory.provider`
binds to a directory name, so `provider: agentgateway` with plugin dir
`agentmemory` was a **dead slot** — `find_provider_dir` found nothing and hermes
ran with no memory at all, silently. Corrected in the same commit. The count also
went from three open findings to two (F5 traceability, F7 the Python provider).

**#4's mutation battery, 5/5.** The gate compares a backticked `path:line` against
the function named beside it, tolerating 6 lines for a `///` doc block, and skipping
citations that are pinned to a commit or quoted as an example of the defect.
Two of the five cases took three attempts each, and **both failures were the gate
being too eager, not too lax**: a 3-line window reached up into the previous
paragraph's commit pin and excused a citation that paragraph was not making, and a
word-list match on the phrase `verified at` did the same. The window is now the hit
line plus one, and a pin must be a backticked hash. Case 5 disables the comparison
and confirms the defect then slips through — the vacuity check, because a gate that
cannot fail is worse than no gate.

The gate found one more real defect while being written, which is the argument for
it: `2026-11-18-hierarchical-grounded-memory-upgrade.md` said "What is actually true
at HEAD" and cited `hooks.rs:660` for `recall_at`, which is at 727. Fixed in the
same commit.

**A count I got wrong.** I reported 679 tests after `9b2782d`. The real number is
**678**. I had added the per-suite figures in my head (273 + 382 + 2 + 4 + 2 + 10 +
3 + 1 + 1) and landed one out. Chasing the phantom took four runs; lib is 273
(untouched, all my code changes are in the bin), bin is 382 and contains my test.
Recorded because a number in prose that no artifact backs is exactly what §7 exists
to catch, and this one was mine.

**Not a test-set consultation.** No LongMemEval number produced or read. The count
in §34 stands at 2.

**Load:** not load-sensitive; no timing claims.

## §78. 2026-11-22 — plan v5: a fix on an unreachable path, and two registers that disagreed

**The defect, and it was mine.** `9b2782d` (2026-11-21) fixed the doctor's
stale-serve check so a dead pid in `serve.json` would be reported instead of
silently swallowed. It passed its unit test. **The CLI printed no finding
anyway.**

`doctor::run` — the function the `doctor` subcommand calls — reaches
`collect_at`, not `collect`. `collect_at` set `stale_serve: None`
unconditionally. The fix lived entirely on a path nothing in the product takes.
Two functions computed the same report and only the unreachable one was fixed.

Found by running the built binary against this host:
`memory-wire doctor` printed `server up` while `memory-wire daemon status`
printed `not running: serve.json points at pid 1371296`. No test found it,
because no test went through the entry point.

**The regression test I wrote first was blind in the same way.** It called
`stale_serve_at` directly and built the `Report` by hand. I reverted
`collect_at` to `stale_serve: None` and **24 tests still passed** — including
the one written for exactly that defect. The serve-state path is now a parameter
(`collect_at_with_state`) so a test can name it, and the test goes through the
entry point. Re-running the mutation fails it.

**Two further corrections fell out:**

- A dead pid got stale-build advice. The shared trailing sentence said "the old
  process keeps serving the old bytes", which is nonsense when the pid is gone:
  nothing is holding that port. The advice is now conditional.
- `collect_at` read the ambient `serve.json` regardless of which store it was
  asked about. Two doctor tests began failing on this host for a reason unrelated
  to the code they test. It now guards on the state file naming that store.

Landed `46ceba3`. 679 tests, clippy 0, doc 0. Mutation-checked.

**The register disagreement, and a correction to my own plan.** Plan v5 said
`STATE.md`'s status table was hand-written and wrong. It is **generated**
(`genome:zone`), and regenerating it produced the right numbers: open 6, done 31,
not open 4 / done 24. Hand-editing it would have been overwritten on the next
`genome emit` and would have hidden the drift. Fixed with `genome emit`.

**What the registers actually got wrong:**

- `REMAINING_WORK_PLAN.md` opened by saying it superseded "that file's §4/§5" —
  naming *itself*. It had copied the sentence from
  `2026-11-19-execution-plan.md`, which is the file that supersedes it, and lost
  the filename in the copy.
- `2026-11-19-execution-plan.md` had no supersession marker at all.
- `STATE.md` was titled 2026-10-16, described v0.8.2, and was **133 commits**
  behind the `c919f13` it named as HEAD — while having been modified that day.

**The artifact that described work that never happened.**
`context-pack-2026-11-21-rulings/notes/RESPONSE-NOT-COLLECTED.md` said the lost
reply was "transcribed to `RESPONSE.md` and verified in `VERIFICATION.md`".
Neither file exists. `SEND-NOT-COMPLETED.md` in the same directory said the true
thing — "no reply was received, so there is nothing to verify" — and the false
note was written last, so it read as the settled account. Merged into one.

The pack's subject was `9a61762`, whose Tier 1 *did* land (`dc97c40`, `3050ab2`,
`3a4b1a6`, `303a096`, per the plan's own supersession header). The lost reply cost
nothing. That is luck, not design: a review that goes missing while reviewing a
plan someone executed anyway is two things going right by coincidence.

**A false positive worth recording so it is not re-filed.** `tracing-subscriber`
looked like an unused declared dependency under `grep 'crate::'`. It is called as
`tracing_subscriber::fmt()` (`src/main.rs:320`). No unused dependencies.

**Not a test-set consultation.** No LongMemEval number produced or read. The count
in §34 stands at 2.

**Load:** not load-sensitive; no timing claims.

## §79. 2026-11-22 — v0.11.0 released, the bank wired, and the live server restarted

**Release.** `v0.11.0` tagged `51b3133` (the bump commit), pushed as `f65aa3b`.
Three Linux assets, built locally with `scripts/build-release.sh` and published
through the `gh` REST API, so **no Actions minutes were billed**. `ci.yml` and
`release.yml` were disabled around the tag push and re-enabled after, per §11.

| asset | size | `DT_NEEDED` | verified |
|---|---:|---:|---|
| `linux-x86_64` | 4.1M | 3 | runs, prints 0.11.0 |
| `linux-x86_64-musl` | 4.2M | **0** (static-pie) | runs, prints 0.11.0 |
| `linux-aarch64` | 3.6M | — | cross-built |

All three `sha256` files verify locally (`sha256sum -c`). The musl asset is the
one to prefer on a host with an older glibc: it has no floor.

**The bank.** The user's decision was to move the hooks onto `omp` (4,249
memories). What the work actually found is that **the hosts were mostly there
already**:

| host | before | after |
|---|---|---|
| copilot-cli | hooks with `--bank omp`; no MCP entry | wired, `--bank omp` + `/mcp/omp` |
| cursor | `mcp --bank omp` | unchanged, verified |
| omp | **refused** — a foreign `memory-wire` under `mcpServers` | left untouched, by design |
| pi | extension with `DEFAULT_BANK = "omp"` | unchanged, verified |
| claude-code | **not wired** | wired, 5 hook events with `--bank omp` |
| codex | **not wired** | wired, hooks + `mcp_servers.memory-wire` |
| opencode | **not wired** | wired, MCP + plugin |
| hermes | not wired | deliberately excluded (it displaces a provider) |

Seven of eight hosts wired. The `omp` host refused and was left alone: it has a
`memory-wire` server registered that this tool did not write, and displacing it
is the operator's call, not `connect`'s.

**A correction to what this section would have said.** `doctor` reports
`bank ishan-parihar-memory-wire holds no memories` and recommends
`connect --bank omp`. That is advice about **this directory**, whose bank is
derived from the origin remote, and it does not mean the hosts are mispointed.
Four of them already carried `omp` before anything was run. I nearly reported
"the hosts were on the wrong bank" — they were not, and the empty bank is what a
bare `memory-wire hook` invocation in this repo resolves, which is not a path any
host takes.

**Update.** `memory-wire update` ran from 0.9.0. It removed the stale
`serve.json` (dead pid 1371296), swapped the binary, and kept the old one as
`memory-wire.old`. **The restart step failed**: it looked for an extracted binary
at `update-v0.11.0/memory-wire` and found only the tarball. So the binary was
0.11.0 while **pid 1295 kept serving 8888 from `memory-wire.old`** — the
stale-serve case, live, on this host, one minute after shipping the fix that
names it.

Restarted by hand: `kill 1295`, then `daemon start`. Now pid 1768060 serves 8888
from the new binary, `daemon status` says `serving`, and the doctor's
`server up` / `not running` contradiction is gone.

**That is a real defect in `update`, found by running it, and it is not fixed
here.** The download and swap are correct; the restart step assumes it extracted
a file where it left an archive. `update` should either extract before the swap
or invoke the swapped binary rather than a path it never wrote.

**Gate after all of it:** 679 tests, clippy 0, doc 0, three doc gates green.

**Not a test-set consultation.** No LongMemEval number produced or read.
## §80. 2026-11-22 — plan v6: the update fix, and the fake that could not see it

**What this is.** Plan v6 had five items. All five are done. This section
records the one that mattered, the two that were hygiene, and the reason the
first one existed at all.

**1. `update` exec'd a path it had already moved away (`3c08e5f`).** The
2026-11-22 incident in §79 was not bad luck. `Ops::swap` *renames* the new
binary onto the installed path, so the extracted path stops existing — and
`orchestrate` then called `start_daemon(&new_bin)` and `reconnect(&new_bin)`.
The restart could only ever fail. Fixed by making `swap` return the installed
path and using that.

**Why eight tests stayed green through it.** Every `update` test injected an
`Ops` fake whose `swap` recorded a string and moved nothing. A seam that models
the world falsely makes every caller look correct — the same shape as §78's
doctor defect, where the fix landed on a path the CLI never takes. The fake now
really renames, and `start_daemon`/`reconnect` fail if handed a path that no
longer exists.

**Mutation-verified, twice.** Reverting the `orchestrate` fix fails
`orchestrate_runs_the_full_order_when_live` with the live error text. Separately,
removing the port check fails both `an_occupied_port_refuses_before_the_swap` and
the ordering test. Neither assertion was accepted on a green run alone.

**2. `daemon stop` said "nothing running" and meant it (`a6e82f7`).** It exits
0 when the state file names a dead pid, which is correct, and `inspect_at`'s
pidfile-first ordering is deliberate with its reasoning in its own doc comment.
What was missing was the sentence: the message said nothing about the port, so
`orchestrate` read exit 0 as "the port is free". Now the Absent and Gone
messages append a note naming the address and `ss -ltnp` when anything is
listening (read-only `TcpStream::connect`, so the probe cannot disturb the
holder), and `orchestrate` re-checks the port after the stop and **refuses
before the swap** rather than starting a second server that cannot bind.

**3. The module doc's claim was false and is corrected in place (`a6e82f7`).**
It said "the restart closes the stale-serve window the same moment the new bytes
land". The opposite happened: the window opened and stayed open for an hour. The
claim is not restated, and the correction names the evidence rather than
asserting a fix.

**4. Two hygiene items (`92b2ebe`).** The `connect` refusal for a foreign entry
now names both shapes it is comparing — `it is a 'http' entry, and this host
writes 'stdio'` — where before it said only `is not ours`. `connect_claude.rs`
already did this properly; only the shared path was terse. And TODO #31 is
flipped `open` → `done`: its text said `Closed 2026-11-21` while its status
column said `open`. All three of its claims were re-verified against the tree
(`api.rs:1498`, `api.rs:1428`, `main.rs:285`), not against the row's own history.

**Gate after all of it:** 681 tests (was 679; +2 net from the port tests, with
`an_occupied_port_refuses_before_the_swap` replacing nothing), clippy 0, doc 0,
three doc gates green, module table updated for all three files that moved.

**Not a test-set consultation.** No LongMemEval number produced or read.

**What this does not prove.** The `update` fix is verified by unit tests against
a real rename, not by running `update` again on this host. The live path is
exercised next time a release is cut, and that is the honest statement: the
defect that §79 found is fixed in code and tested, not re-observed live.
## §81. 2026-11-22 — plan v7: three documents that described a surface the binary lost

**What this is.** Plan v7 named five items. All are done, one is declined by
decision, and one **premise was wrong and was corrected rather than executed**.
No code changed: this is the first plan in the series whose content is
documentation plus one shell gate.

**1. README's MCP table listed five tools for a six-tool server (`d5821b3`
corrected, this commit finalises).** The table had rows for retain, recall,
reflect, config_get and supersede. `memory_redact` — added 2026-11-20 by TODO
#34 — had no row, while the sentence directly above the table said "six tools".
Confirmed against the live server rather than the source: `tools/list` over
`POST /mcp` returns six.

**2. A second defect hid in the same table, and it was caller-visible.** The
`memory_supersede` row documented its argument as `memory_id`; the server's
schema says `id`. A client that followed the table got
`id is required and must be a string`. Verified live:

```
POST /mcp {"name":"memory_supersede","arguments":{"memory_id":"nope"}}
-> {"isError":true,"text":"`id` is required and must be a string"}
```

This was not in the plan. It was found while reading the table against the
live schema to write the new row, which is the argument for reading the running
product rather than the document.

**3. README's route list omitted three of eleven registered routes.** `hygiene`,
`supersede` and `redact` all exist and were verified **routed** on the live
server — not inferred from registration. supersede for a missing id answers the
domain's 404 naming the bank and the id; redact with a bad body answers 415
from the deserializer. Neither is the frozen router 404, which carries neither
message. The list now names all three and says so explicitly.

**4. INTEGRATION_GAPS' door table was nine days stale and understated symmetry.**
It recorded `redact` and `supersede` as having "no route"; both landed
2026-11-21 (`34237bf`, `ed96bbd`). The table is dated 2026-11-19, so it is a
historical record (AGENTS §7) and **was not rewritten** — a dated correction
block was appended instead, naming what changed and, explicitly, what did not:
`grounding (W5)` still has no HTTP route and no MCP tool, verified by grep.

**5. Plan v3 said `proposal` and had been executed.** v4's body recorded that
v2 and v3 "both now carry supersession headers" — **neither did**. That was
checked and both files had no status line at all. v3's status is corrected, and
the correction records the false claim rather than quietly fixing it.

**6. The gate could not see §1, and now can (`scripts/tool_table_check.sh`).**
`count_claim_check.sh` grades a number in prose and skips every table row by
design, because INTEGRATION_GAPS' comparison table legitimately mixes projects.
That skip is right for a comparison table and wrong for an **enumeration** one.
The new gate asserts two directions — every served tool has a row, every
`memory_*` row names a served tool — plus a third case the plan did not ask for:
each row must name the required arguments the schema actually declares. That
third case is what catches the `memory_id` defect, and without it the gate
would have shipped green over a live caller-facing bug.

**Mutation battery 4/4**, runnable as `tool_table_check.sh --battery` and run
before commit: missing row, unserved row, wrong required arg, unmodified tree.
Each case mutates a copy and restores it, so the working tree is never touched.

**7. The `omp` live config: the plan's premise was wrong, so the action was
cancelled.** Plan v6 §2 and v7 §7 both said the `memory-wire` entry in omp's
`mcpServers` is "dead weight" that "omp ignores". Checked before deleting:

- `memory-wire` **is** in `enabledServers`.
- `POST /mcp/omp` serves **six tools**, verified live.
- bank `omp` holds **4250** memories, reachable only through that door.

Deleting it would have removed omp's only access to its own memory bank. The
entry is **load-bearing, not dead weight**, and it was **not removed**. The
claim is corrected in the plan in place. This is the third time in this series
that a carried-forward claim turned out to be wrong when checked, which is the
argument for checking rather than inheriting.

**Gate:** 681 tests, clippy 0, doc 0, four doc gates green (the fourth is new).

**Not a test-set consultation.** No LongMemEval number produced or read.

**One dependency note.** `cargo test --offline` began failing on
`base64 v0.22.1` / `winapi` mid-session: the local registry cache was missing
packages that a lockfile-complete build still needs. `cargo fetch --locked`
resolved it and the suite ran clean. Recorded because a future agent hitting an
offline build failure should check the cache before suspecting the tree.

## §82. 2026-11-22 — v0.11.1 shipped, and the update path broke again on the second run

**This section is a record of a release that shipped with a defect, found
afterwards by using it.** The release itself is not retracted: what it contains
is verified, and the defect is in a path most users hit only on a retry.

**What v0.11.1 is.** Tagged `2903a5c`, published with the three Linux assets
(musl `static-pie` `DT_NEEDED=0`, gnu 3, aarch64 cross-built). All three
sha256-verified against the published release by downloading it back. Zero
Actions minutes: `ci.yml` and `release.yml` were disabled around the tag push
and re-enabled after, and no run was created for `v0.11.1`.

**What it fixes.** The `update` exec-after-swap defect (`3c08e5f`), the silent
`daemon stop` and the missing post-stop port check (`a6e82f7`), the terse
`connect` refusal (`92b2ebe`), and plan v7's documentation plus its gate
(`5c48e96`).

**The defect, found by running the release twice.** `update` on 0.11.0 failed
for the exec-after-swap reason. The *second* attempt failed for a different
reason:

```
gh release download v0.11.1: .../update-v0.11.1/
memory-wire-linux-x86_64.tar.gz.sha256 already exists (use `--clobber` to
overwrite file or `--skip-existing` to skip file)
```

`dir` is the version's own scratch dir and `gh release download` refuses to
overwrite, so the first run works and every later one fails. Fixed in
`3f99063` with `--clobber`, verified live both ways: the old argv against the
real dirty dir reproduces it, the new argv succeeds.

**Why the release shipped without it.** The fix was written while verifying the
release, after the tag. The lesson is the same one this project keeps learning:
a fix discovered by *using* the thing is discovered after it ships.

**A second, methodological error worth recording.** I first tried to validate
the fix by running the update from a scratch copy of **0.10.0** — a version
that predates the fix, so it reproduced the old bug and told me nothing. Worse,
`update_root()` resolves through `paths::data_dir` and ignores the working
directory, so the scratch copy operated on the **real** data dir: it stopped
the live daemon and removed its state file. Restored immediately (`daemon
start`, pid 2154892, 4250 memories intact, doctor's contradiction gone). Two
rules from this: a test of the fixed code must run the fixed code, and a scratch
HOME is the only way to make a test that touches `data_dir` safe.

**Gate at this section:** 682 tests, clippy 0, doc 0, four doc gates green.

**Not a test-set consultation.** No LongMemEval number produced or read.

**Release decision, stated not taken.** `v0.11.1` is published and contains the
clobber defect (`3f99063` is after the tag). Three options, and the choice is
the owner's:

1. **Cut `v0.11.2`** with the one-line fix. Normal, non-destructive, costs
   another tag and asset set.
2. **Move the `v0.11.1` tag** to `3f99063` and re-upload. Requires a history
   rewrite on a *published* tag — `docs/SECRETS.md` §2 territory, and a tag
   moving is a thing that surprises anyone who already pulled it.
3. **Leave it.** The defect only bites a retry after a failed update, and the
   fix is in `main`. A user on 0.11.1 who retries gets a clear error naming the
   cause and the flag.

Recorded rather than decided: `git tag -f` on a published tag is exactly the
"destructive or non-reversible" class this session is meant to hesitate over,
and the release was already the owner's call to make.

## §83. 2026-11-22 — v0.11.2 deployed: the patch that carried the clobber fix

**Why this release exists.** `v0.11.1` was tagged before `3f99063`
(`--clobber`) landed, so the published 0.11.1 fixes the exec-after-swap defect
but not the retry defect. Three options were recorded in §82: cut a patch
release, move the tag, or leave it. **A patch release was taken** — a tag move
is a history rewrite on a published tag and would surprise anyone who already
pulled it, which is exactly the class of action this repo's rules say to
hesitate over.

**What shipped.** `v0.11.2` at `e7011c8`, three Linux assets, published through
the `gh` REST API. `ci.yml` and `release.yml` were disabled around the tag push
and re-enabled after; **zero runs were created for the tag**, so no Actions
minutes were billed.

| asset | size | `DT_NEEDED` | verification |
|---|---:|---:|---|
| `linux-x86_64` | 4.1M | 3 | runs, prints 0.11.2 |
| `linux-x86_64-musl` | 4.2M | **0** (static-pie) | runs, prints 0.11.2 |
| `linux-aarch64` | 3.6M | 4 | cross-built; ELF header verified, not executed |

All three sha256 sidecars verify **after download from the release**, not just
locally: the published tarballs were fetched back and checked before the
install. The binary inside prints 0.11.2.

**Deployed.** Installed with `install/get-memory-wire.sh --no-connect --bank
omp` (deliberately `--no-connect`, because six host entries already pinned
`omp`: `~/.claude.json`, `~/.codex/config.toml`, `~/.copilot/mcp-config.json`
and `~/.omp/agent/mcp.json` each carry `http://127.0.0.1:8888/mcp/omp`, while
`~/.cursor/mcp.json` and `~/.config/opencode/opencode.json` carry the same pin
as a `--bank omp` argv. There was no reason to rewrite six live entries). Note
that `--bank` is threaded into `connect`, which `--no-connect` skips — so on
this host the flag was inert and the pin was preserved by the *entries*, not by
the installer. The installer named the stale-serve condition itself, which is
worth noting — it said a server was still running the old 0.11.0 inode and gave
the exact stop/start commands. That is the same condition §79 and §82 hit by
hand, now reported by the tool.

Restarted: pid `560976`, `daemon status` `serving`, health `ok`, bank `omp` at
**4250** memories, and all six host entries' `memory-wire` pins survived
untouched — the entry §82 established is load-bearing, kept deliberately.

**One correction to the sentence above, because it was going to be wrong in
print.** The 4250 `omp` memories were not established by this restart. Their
oldest row is `2026-09-29T21:52:07Z`, eight weeks before the install; they are
long-standing data that the restart kept reachable, not a product of the
deployment. `serve` also takes no `--bank` flag at all — `memory-wire serve
--help` lists only `--addr` and `--db` — so the daemon's own default bank is
`ishan-parihar-memory-wire`, which holds **0** memories. The `omp` route works
because `/mcp/omp` pins the bank *from the URL path* (`bank_from_path` in
`src/mcp_http.rs`), which is per-request and does not depend on the daemon's
default. That is why a 0-memory default bank and a 4250-memory served bank
coexist without contradiction, and it is also why the doctor's finding is not
alarmism: the bank a bare hook resolves to (`ishan-parihar-memory-wire`) is
genuinely empty, and that is the pre-existing condition, unchanged by this
release.

Verified end to end rather than inferred: `POST /mcp/omp` and `POST /mcp`
return **different** memories (the first starts `[2026-09-29] When reporting
status…`, the second `[2026-10-07] asked: Proceed with deploying…`), so the
path pin is real and not a label.

**Six published assets, not three.** `v0.11.2` carries six files: the three
Linux tarballs plus their three `.sha256` sidecars. The table above lists the
three tarballs and that is the honest set, but "three assets" undercounts what
`gh` holds; the count to quote is six, and the three tarballs are the ones that
run.

`memory-wire update` on the deployed install reports
`up to date: 0.11.2 is the newest release (17 known)`.

**The clobber fix, verified against the live dirty directory.** The argv now
carries `--clobber`, and running it against
`~/.local/share/memory-wire/update-v0.11.1/` — a directory that genuinely held
files from the failed run — returns 0 and refreshes the tarball. The old argv
against the same directory returned the `already exists` error. Both directions
are real runs, not a test of a copy.

**Gate at this section:** 682 tests, clippy 0, doc 0, four doc gates green.

**Not a test-set consultation.** No LongMemEval number produced or read.

**What remains true from §82.** The 0.11.1 tag still names its own commit and
its assets are unchanged; this release does not rewrite history. Anyone who
already pulled 0.11.1 can move to 0.11.2 normally.
