//! `doctor`: one screen that says whether memory-wire is actually usable, and
//! nothing else. No telemetry, no remote calls beyond the local health probe.

use std::path::{Path, PathBuf};

use crate::paths;
use crate::{http, paths::IO_TIMEOUT};

/// Health of the on-disk store.
#[derive(Debug, PartialEq, Eq)]
pub enum StoreState {
    /// Opened; counts available.
    Ok,
    /// No database file yet — the server has never run.
    Missing,
    /// Present but unreadable or unmigrated.
    Unreadable(String),
}

impl StoreState {
    /// One word plus optional detail.
    pub fn label(&self) -> String {
        match self {
            StoreState::Ok => "ok".to_string(),
            StoreState::Missing => "missing".to_string(),
            StoreState::Unreadable(why) => format!("unreadable: {why}"),
        }
    }
}

/// Health of the HTTP server.
#[derive(Debug, PartialEq, Eq)]
pub enum ServerState {
    /// `/health` answered 2xx.
    Up,
    /// Unreachable or unhealthy; the reason is the transport error or status.
    Down(String),
}

impl ServerState {
    /// One word plus optional detail.
    pub fn label(&self) -> String {
        match self {
            ServerState::Up => "up".to_string(),
            ServerState::Down(why) => format!("down: {why}"),
        }
    }
}

/// Everything `doctor` reports.
#[derive(Debug)]
pub struct Report {
    /// Endpoint probed.
    pub endpoint: String,
    /// Bank a hook in this directory would resolve to.
    pub bank: String,
    /// Database path.
    pub store: PathBuf,
    /// Database size in bytes (0 when missing).
    pub store_bytes: u64,
    /// Store health.
    pub store_state: StoreState,
    /// Bank rows, when readable.
    pub banks: Option<i64>,
    /// Memory rows, when readable.
    pub memories: Option<i64>,
    /// Server health.
    pub server: ServerState,
    /// The bank a pre-0.4.0 build derived here, when it differs from `bank` and
    /// that bank actually **holds memories**. Carries the memories a user
    /// upgrading this build would otherwise appear to have lost.
    pub legacy_bank: Option<String>,
    /// The bank that does hold memories, when the resolved one holds none.
    ///
    /// `doctor` prints `banks N` and `memories M` side by side and never joined
    /// them, so a store with 710 memories in it and a hook resolving to an empty
    /// bank looked exactly like a working install that had nothing to say.
    pub elsewhere: Option<(String, i64)>,
    /// Every bank that holds at least one memory, as `(bank_id, memories)`,
    /// largest first.
    ///
    /// C2's deliverable. `doctor` already knew this: `bank_memory_counts` had
    /// been called and thrown away, reduced to the one "elsewhere" pointer.
    /// The pointer answers "where did they go" for a *user*, but the decision
    /// the empty-bank case actually demands is "which bank should be
    /// authoritative" — and that is a choice between the named banks, so the
    /// screen has to name them. This is a doctor output change and nothing
    /// else: no migration, no rewrite, no automatic move.
    ///
    /// Banks with zero memories are absent by construction (a `GROUP BY` over
    /// `memories` cannot produce a row for a bank with no rows), which is the
    /// right call: `banks` already counts bank rows separately, and a bank that
    /// exists but holds nothing is not one of the choices.
    pub banks_by_memories: Vec<(String, i64)>,
    /// Bank ids baked into the installed harness surfaces, as `(surface, bank)`.
    ///
    /// Populated only by [`collect`]; [`collect_at`] is the store/server half
    /// and stays hermetic so tests never read the real home. The finding the
    /// render makes of them is the split-brain: recall injected under one bank
    /// while the same harness's MCP tools read another, each invisible to the
    /// other.
    pub harness_banks: Vec<(&'static str, String)>,
    /// The finding that the running serve is an **older binary** than the one
    /// this `doctor` runs from, when a daemon state file names its pid.
    ///
    /// The swap-then-forget window: the new binary is installed, the serve
    /// keeps serving from the old inode (Linux lets a running executable stay
    /// alive under its old bytes), and nothing on the screen says so until a
    /// behaviour the new build fixes still reproduces. `None` when the server
    /// is down, when there is no state file (a manually started `serve` cannot
    /// be identified), or when the running and installed bytes are identical.
    pub stale_serve: Option<String>,
    /// Where `bank` came from, which is what a following hook will resolve.
    ///
    /// The empty-bank finding names a fix; without this it names a *cause*
    /// only, and the reader has to know the resolution order to act. A bank
    /// derived from the directory is moved by changing the pin; a bank set in
    /// the environment is moved by unsetting it. Those are different commands
    /// and guessing wrong sends the reader to edit a file that is not involved.
    pub bank_source: paths::BankSource,
}

impl Report {
    /// The screen.
    pub fn render(&self) -> String {
        let count = |v: Option<i64>| v.map_or_else(|| "-".to_string(), |n| n.to_string());
        let mut out = format!(
            "memory-wire doctor\n  \
endpoint   {}\n  \
bank       {}\n  \
store      {}  ({}, {})\n  \
banks      {}\n  \
memories   {}\n  \
server     {}",
            self.endpoint,
            self.bank,
            self.store.display(),
            paths::human_bytes(self.store_bytes),
            self.store_state.label(),
            count(self.banks),
            count(self.memories),
            self.server.label()
        );
        if let Some((other, n)) = &self.elsewhere {
            out.push_str(&format!(
                "\n  \
finding    bank `{}` holds no memories; `{}` holds {n}.\n  \
           A hook here resolves to `{}` and will recall nothing. Reach them with\n  \
           `--bank {other}`, or set MEMORY_WIRE_BANK={other}.",
                self.bank, other, self.bank
            ));
            // The finding above names a flag; this names the *input* that
            // produced the bank, because the flag only helps a reader who
            // already knows which rung resolved it. A bank set in the
            // environment is not moved by reconnecting a host, and a bank
            // derived from the directory is not moved by unsetting a variable
            // that was never set. Without this line the finding is a cause; with
            // it the finding is a fix.
            out.push_str(&format!(
                "\n  \
           `{}` is {}. To move the hooks onto `{other}`: {}.",
                self.bank,
                self.bank_source.label(),
                self.bank_source.fix()
            ));
        }
        // The choice, stated once instead of assembled from three separate
        // findings. Sorted largest-first by `bank_memory_counts`, so the bank a
        // user most likely wants is the first line.
        //
        // The resolved bank is listed even when it holds nothing, because the
        // whole point of this block is a comparison and a bank missing from its
        // own comparison is the confusing case: `bank` is where the hooks point
        // and it cannot appear in a list built from `memories` rows.
        if self.banks_by_memories.len() > 1 {
            out.push_str("\n  \nbanks by memories:");
            let mut shown_resolved = false;
            for (id, n) in &self.banks_by_memories {
                if id == &self.bank {
                    shown_resolved = true;
                }
                let here = if id == &self.bank {
                    "  <- resolved here"
                } else {
                    ""
                };
                out.push_str(&format!("\n    {n:>7}  {id}{here}"));
            }
            if !shown_resolved {
                // Same column as the rows above: 7 wide, two spaces, id.
                out.push_str(&format!(
                    "\n    {:>7}  {}  <- resolved here, holds nothing",
                    0, self.bank
                ));
            }
            out.push_str(
                "\n           Pick one with `--bank <id>`, or set MEMORY_WIRE_BANK. \
Nothing is moved:",
            );
            out.push_str("\n           which bank is authoritative is your call, not this tool's.");
        }
        if let Some(legacy) = &self.legacy_bank {
            out.push_str(&format!(
                "\n  \
warning    this directory now resolves to bank `{}`, but a bank `{}` already \
exists here\n  \
           and is where memories written before the switch were kept. Nothing \
was moved:\n  \
           keep using `--bank {legacy}` (or set MEMORY_WIRE_BANK={legacy}) to \
reach them,\n  \
           or read them back out of bank `{legacy}` and retain them into `{0}` \
yourself.\n  \
            See docs/BANK_IDENTITY.md.",
                self.bank, legacy
            ));
        }
        let distinct: std::collections::BTreeSet<&str> =
            self.harness_banks.iter().map(|(_, b)| b.as_str()).collect();
        if distinct.len() > 1 {
            let surfaces = self
                .harness_banks
                .iter()
                .map(|(s, b)| format!("{s} `{b}`"))
                .collect::<Vec<_>>()
                .join("; ");
            out.push_str(&format!(
                "\n  \
warning    memory-wire surfaces disagree on the bank: {surfaces}.\n  \
           The injected recall and the MCP tools in a harness then read and\n  \
           write different namespaces, each invisible to each other. Reconnect\n  \
           with one explicit bank: `memory-wire connect --bank <id> omp opencode`"
            ));
        }
        if let Some(stale) = &self.stale_serve {
            // Two findings share this slot and need different advice. A stale
            // build wants a restart: the old process really is serving old
            // bytes. A dead pid has no old process to restart -- the state file
            // is the thing that is wrong. Telling an operator to restart a
            // server that is not running is wrong advice for the right symptom.
            // Detected on the wording `stale_serve_at` already emits rather than
            // a second field, so there is one string to keep true.
            let advice = if stale.contains("not running") {
                ""
            } else {
                " The old process keeps serving the old bytes until it is restarted, so \
                 behaviours the new build fixed will keep reproducing until then."
            };
            out.push_str(&format!("\n  \nfinding    {stale}.{advice}"));
        }
        out
    }

    /// The reason `--strict` should exit nonzero, if any.
    pub fn strict_failure(&self) -> Option<String> {
        match (&self.server, &self.store_state) {
            (ServerState::Down(why), _) => Some(format!("server unreachable: {why}")),
            (_, StoreState::Missing) => Some(format!("no store at {}", self.store.display())),
            (_, StoreState::Unreadable(why)) => Some(format!("store unreadable: {why}")),
            _ => None,
        }
    }
}

/// Collect a report for the ambient environment.
pub fn collect() -> Report {
    let mut report = collect_at(
        &paths::endpoint(),
        &paths::resolve_bank(),
        &memory_wire::store::default_db_path(),
    );
    report.bank_source = paths::bank_source_in(&std::env::current_dir().unwrap_or_else(|_| {
        PathBuf::from(".")
    }));
    if let Ok(home) = paths::home() {
        report.harness_banks = harness_banks_at(&home);
    }
    if let Some(b) = std::env::var("MEMORY_WIRE_BANK")
        .ok()
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty())
    {
        report.harness_banks.push(("MEMORY_WIRE_BANK", b));
    }
    // `stale_serve` is filled by `collect_at`, below, which this delegates to.
    // It used to be filled HERE instead -- and `doctor::run`, the function the
    // `doctor` subcommand calls, reaches `collect_at` without passing through
    // `collect`. So the check ran only on paths that never reach the CLI, and
    // `memory-wire doctor` printed no stale-serve finding at all while
    // `daemon status` printed `not running`. Found by running the built binary
    // against this host, not by a test: the unit test called `stale_serve_at`
    // directly and passed. A fix verified only through the function it edits is
    // not verified.
    report
}

/// Collect a report for explicit inputs.
pub fn collect_at(endpoint: &str, bank: &str, store: &Path) -> Report {
    collect_at_with_state(endpoint, bank, store, &paths::daemon_state_path())
}

/// [`collect_at`], with the serve-state file named instead of read from the
/// ambient daemon path.
///
/// The seam exists because the ambient path made the stale-serve check
/// untestable through the entry point, and that is how a defect shipped: the
/// check was added to `collect` and verified by a test that called
/// `stale_serve_at` directly, while `collect_at` -- the function the CLI uses --
/// set the field to `None`. Every test passed. Running the built binary against
/// this host is what found it.
fn collect_at_with_state(
    endpoint: &str,
    bank: &str,
    store: &Path,
    serve_state: &Path,
) -> Report {
    // Fold the WAL in first so the reported size is the store as it will be
    // copied, not the store plus a sidecar a `cp` would miss.
    fold_wal(store);
    let store_bytes = store_bytes(store);
    let (store_state, banks, memories) = match counts(store) {
        Some(Ok((b, m))) => (StoreState::Ok, Some(b), Some(m)),
        // Opened, but a page does not check out: the row counts below it would
        // be read off a store nobody should trust, so they are withheld.
        Some(Err(why)) => (StoreState::Unreadable(why), None, None),
        None if !store.exists() => (StoreState::Missing, None, None),
        None => (
            StoreState::Unreadable("no banks table (store not migrated?)".to_string()),
            None,
            None,
        ),
    };
    let server = probe_server(endpoint);
    let per_bank = bank_memory_counts(store);
    Report {
        endpoint: endpoint.to_string(),
        bank: bank.to_string(),
        store: store.to_path_buf(),
        store_bytes,
        store_state,
        banks,
        memories,
        server,
        legacy_bank: legacy_bank_at(&per_bank, bank),
        elsewhere: elsewhere_at(&per_bank, bank),
        banks_by_memories: per_bank,
        harness_banks: Vec::new(),
        // The stale-serve check, on the path `doctor` actually runs.
        //
        // It used to be `None` here, unconditionally, and the check lived only in
        // `collect` above -- so `memory-wire doctor`, which calls `run` ->
        // `collect_at`, has NEVER reported a stale serve or a dead pid. The
        // 2026-11-21 fix went into `collect`, passed its unit test, and changed
        // nothing on the real command line. Found by running the built binary
        // against this host: `daemon status` said `not running` with dead pid
        // 1371296 while `doctor` printed no finding at all.
        //
        // Two functions computing the same report is the same redundancy class
        // as the two registers; the difference is that this one hid a defect
        // instead of a duplicate.
        //
        // Guarded on the state file naming THIS store. `collect_at` takes an
        // arbitrary store -- that is what makes it testable -- so reading the
        // ambient `serve.json` unconditionally made every test host-dependent:
        // two of them began failing on this machine because the real state file
        // names a dead pid. A serve record for a different DB is not this
        // store's record, and saying so is both the fix and more correct.
        stale_serve: stale_serve_for(serve_state, store),
        bank_source: paths::bank_source_in(&std::env::current_dir().unwrap_or_else(|_| {
            PathBuf::from(".")
        })),
    }
}

/// The `--all-hosts` screen: every host's install state on one table, plus the
/// finding that a wired host's entries point at a binary that is not the one
/// this `doctor` runs from (G6.9 — the moved-or-swapped-binary case, which is
/// silent in the host itself: a hook that execs a stale path still runs, or
/// fails, without ever mentioning the new install).
///
/// Reads and nothing else, on the same rule as `connect --list`.
pub fn hosts_screen(home: &Path, mine: &Path) -> String {
    let mut out = String::from("hosts");
    for host in crate::connect::ALL {
        out.push_str(&format!(
            "\n  {}",
            crate::connect::listing(*host, home, crate::connect::binary_on_path)
        ));
        let Some(exe) = crate::connect::wired_exe(*host, home) else {
            continue;
        };
        if exe == mine.to_string_lossy() {
            continue;
        }
        let same_bytes = std::fs::read(&exe)
            .ok()
            .zip(std::fs::read(mine).ok())
            .is_some_and(|(a, b)| a == b);
        if !same_bytes {
            out.push_str(&format!(
                "\n    finding  entries point at `{exe}` but this binary is `{}`. \
                 Re-run `connect` so the host fires the installed build.",
                mine.display()
            ));
        }
    }
    out
}

/// Ask `endpoint` whether a memory-wire server is answering, at the grade that
/// counts: `/health` must answer **2xx** *and* a body of exactly `ok`.
///
/// A 2xx alone is not proof — any process on this port answers 200 — so the
/// body is what separates our server from a foreign one squatting on the port.
/// `doctor` and `daemon` both call this rather than each carrying a copy, so
/// "is the server up" cannot mean two different things in one binary; that
/// divergence is the bug `a_foreign_two_hundred_should_not_count_as_the_server`
/// is named for.
pub fn probe_server(endpoint: &str) -> ServerState {
    match http::get(&format!("{endpoint}/health"), IO_TIMEOUT) {
        Ok(r) if !r.ok() => ServerState::Down(format!("GET {endpoint}/health -> {}", r.status)),
        Ok(r) if r.body.trim() == "ok" => ServerState::Up,
        Ok(_) => ServerState::Down("unexpected health response".to_string()),
        Err(e) => ServerState::Down(e.to_string()),
    }
}

/// Is the running serve an older build than `mine`?
///
/// Read from the daemon's own state file, the only place the running serve's
/// pid is recorded. The comparison is on **bytes**, not paths: a serve
/// legitimately started from a copy or symlink of the same build is not stale,
/// and a swapped-out inode shows up as a path different from `mine` — with the
/// kernel's `(deleted)` marker — while still holding the old bytes. Both files
/// are a few MiB and this is an interactive command, so reading them is the
/// honest comparison.
///
/// Quiet, with no error, whenever the question cannot be asked: no state file
/// (a manually started `serve` cannot be identified) or an unreadable one.
///
/// **A dead pid is NOT quiet** (corrected 2026-11-21). It used to be: the read
/// of `/proc/<pid>/exe` failed, the `?` returned `None`, and the doctor reported
/// nothing — which meant it went silent in exactly the state where `serve.json`
/// is most wrong. Measured on this host: `daemon status` said `not running:
/// serve.json points at pid 1371296`, `memory-wire doctor` said `Server: up`, and
/// `ServerState`'s dead-pid detail existed but `Report::collect` never called the
/// function that produces it. So the one surface an agent asks "is my memory
/// server healthy" contradicted the other one, and the doctor was the one that
/// lied.
///
/// The dead pid is now reported in its own words. That is deliberately a
/// different finding from "stale build": a dead pid is a *contradiction between
/// two surfaces*, and telling the operator to restart a server that is not
/// running would be wrong advice for the right symptom.
fn stale_serve_at(state: &Path, mine: &Path) -> Option<String> {
    let text = std::fs::read_to_string(state).ok()?;
    let pid = serde_json::from_str::<crate::daemon::ServeState>(&text)
        .ok()?
        .pid;
    let Some(running) = exe_of(pid) else {
        // No executable path for a pid that was read from disk moments ago
        // means the process is gone. Reported, not swallowed.
        return Some(format!(
            "daemon state names serve pid {pid}, but that process is not running \
             (no exe for pid {pid}). `memory-wire doctor` and `daemon status` \
             disagree: the state file is stale. Remove it with `{}` daemon stop, \
             then start the server again",
            mine.display()
        ));
    };
    if running == mine.to_string_lossy() {
        return None;
    }
    let same_bytes = std::fs::read(&running)
        .ok()
        .zip(std::fs::read(mine).ok())
        .is_some_and(|(x, y)| x == y);
    if same_bytes {
        return None;
    }
    let mine = mine.display();
    Some(format!(
        "serve is running an older binary ({running}); this binary is {mine}. Restart it: `{mine} daemon stop && {mine} daemon start`"
    ))
}

/// The stale-serve finding for `store`, or nothing.
///
/// Two conditions, in order: the state file must parse, and it must describe
/// `store`. A serve record for a different DB is not this store's record --
/// without that guard `collect_at` would report the ambient daemon's state
/// against any store a caller passes, which made the doctor tests depend on
/// whatever `serve.json` happened to exist on the machine running them.
fn stale_serve_for(serve_state: &Path, store: &Path) -> Option<String> {
    let state = std::fs::read_to_string(serve_state)
        .ok()
        .and_then(|text| serde_json::from_str::<crate::daemon::ServeState>(&text).ok())?;
    if !state_names_store(&state, store) {
        return None;
    }
    std::env::current_exe()
        .ok()
        .and_then(|mine| stale_serve_at(serve_state, &mine))
}

/// Does this serve record describe `store`?
///
/// Compared on the canonical path when both resolve, and on the raw string when
/// they do not. The raw compare is the one that matters in practice: the state
/// file holds the path the daemon was given, which is what `--db` received, and
/// a test passes a temp path that was never a daemon argument.
fn state_names_store(state: &crate::daemon::ServeState, store: &Path) -> bool {
    let recorded = Path::new(&state.db);
    if recorded == store {
        return true;
    }
    match (
        std::fs::canonicalize(recorded),
        std::fs::canonicalize(store),
    ) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// The executable a live pid is running.
///
/// Linux reads `/proc/<pid>/exe`; the kernel appends ` (deleted)` once the
/// file has been swapped out from under the process — exactly the case
/// [`stale_serve_at`] exists for — so the suffix is stripped rather than read
/// as a different path. `None` for a pid that is gone.
#[cfg(target_os = "linux")]
fn exe_of(pid: i32) -> Option<String> {
    let exe = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let raw = exe.to_string_lossy().into_owned();
    Some(match raw.strip_suffix(" (deleted)") {
        Some(p) => p.to_string(),
        None => raw,
    })
}

/// The executable a live pid is running, on macOS: `proc_pidpath` asks the
/// kernel for the path directly, with no `/proc` and no new dependency —
/// `libc` is already a direct dependency for `daemon`'s `kill(pid, 0)`.
/// `PROC_PIDPATHINFO_MAXSIZE` (4096) is the kernel's own cap, so the buffer
/// can never be too small; a return of 0 or less means the pid is gone, the
/// same `None` the Linux arm reports.
#[cfg(target_os = "macos")]
fn exe_of(pid: i32) -> Option<String> {
    let mut buf = vec![0u8; 4096];
    // Safety: `proc_pidpath` writes at most `buffersize` bytes into `buf` and
    // returns the length written, or <= 0 when the pid does not exist.
    let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    if n <= 0 {
        return None;
    }
    Some(String::from_utf8_lossy(&buf[..n as usize]).into_owned())
}

/// No way to ask the kernel for a pid's executable here, so `None` — which
/// `stale_serve_at` reports as a dead pid. The installer's supported targets
/// are linux and macos; this arm exists so the crate still compiles elsewhere.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn exe_of(_pid: i32) -> Option<String> {
    None
}

/// `(bank_id, memory count)` per bank, read-only, largest first.
///
/// One query, because two findings need it and the store may hold many banks.
/// Empty when the file is missing, unreadable, or has no memories at all — every
/// caller treats that as "nothing to report", never as an error.
fn bank_memory_counts(store: &Path) -> Vec<(String, i64)> {
    if !store.exists() {
        return Vec::new();
    }
    let Ok(conn) =
        rusqlite::Connection::open_with_flags(store, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
    else {
        return Vec::new();
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT bank_id, COUNT(*) FROM memories GROUP BY bank_id ORDER BY COUNT(*) DESC, bank_id",
    ) else {
        return Vec::new();
    };
    stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default()
}

/// The bank this directory used to resolve to, when that differs from the bank it
/// resolves to now **and** that bank still holds memories.
///
/// Read-only, like everything else here: it answers a question rather than
/// repairing anything. Both conditions matter. A different name with no memories
/// behind it is not an orphaned memory, it is just a fresh project; and an old
/// bank that happens to still be the name this directory resolves to is not a
/// migration at all.
///
/// **Memories, not a `banks` row.** The row is the bug this replaces. A `banks`
/// row is created on connect and by `retain`, so its presence says the bank was
/// named at some point — not that anything was ever written. Counting rows in
/// `banks` made this fire on a bank holding nothing and then tell the user their
/// memories "were kept" there. Measured against a real store: the legacy-named
/// bank had 0 rows while 710 memories sat in a third bank, so the warning named
/// the wrong bank and promised a history that had not happened.
fn legacy_bank_at(per_bank: &[(String, i64)], bank: &str) -> Option<String> {
    let legacy = paths::legacy_bank_in(&std::env::current_dir().ok()?);
    if legacy == bank {
        return None;
    }
    per_bank
        .iter()
        .any(|(id, n)| id == &legacy && *n > 0)
        .then_some(legacy)
}

/// The bank that actually holds memories, when the resolved one holds none.
///
/// The finding that answers "where is my corpus?" — a store with 710 memories in
/// it and a hook resolving to an empty bank is a working install that recalls
/// nothing, and nothing on the screen said so. Silent when the resolved bank has
/// memories, and silent when no bank has any, because then there is nothing to
/// point at.
fn elsewhere_at(per_bank: &[(String, i64)], bank: &str) -> Option<(String, i64)> {
    if per_bank.iter().any(|(id, n)| id == bank && *n > 0) {
        return None;
    }
    per_bank.iter().find(|(_, n)| *n > 0).cloned()
}

/// Bank ids baked into the installed harness surfaces, as `(surface, bank)`.
///
/// Only surfaces memory-wire itself installs: the extension/plugin files are
/// ours exactly when the file carries the `DEFAULT_BANK` declaration this
/// crate bakes at `connect --bank` time, and the MCP entries are ours by the
/// server-name key, so neither read can attribute somebody else's file to us.
fn harness_banks_at(home: &Path) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for (surface, rel) in [
        ("omp extension", ".omp/agent/extensions/memory-wire.ts"),
        ("opencode plugin", ".config/opencode/plugins/memory-wire.ts"),
    ] {
        if let Some(bank) = default_bank_at(&home.join(rel)) {
            out.push((surface, bank));
        }
    }
    for (surface, rel, master) in [
        ("omp mcp entry", ".omp/agent/mcp.json", "mcpServers"),
        (
            "opencode mcp entry",
            ".config/opencode/opencode.json",
            "mcp",
        ),
        ("claude-code mcp entry", ".claude.json", "mcpServers"),
        (
            "copilot-cli mcp entry",
            ".copilot/mcp-config.json",
            "mcpServers",
        ),
    ] {
        if let Some(bank) = mcp_bank_at(&home.join(rel), master) {
            out.push((surface, bank));
        }
    }
    out
}

/// The `DEFAULT_BANK` baked into an installed extension/plugin file, or `None`.
///
/// Only our templates carry that declaration, so the string match doubles as
/// the marker check. Reading is `connect`'s, so the writer and this reader can
/// never disagree about the line's shape.
fn default_bank_at(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    crate::connect::bank_from_extension(&text)
}

/// The `--bank` value in our MCP entry of a host config, or `None` — cursor,
/// omp and opencode all spell a local stdio server as a `command`/`args` argv
/// built by `connect`'s `mcp_args`, so both key names are scanned. The
/// URL-based hosts (codex, claude-code) pin the bank as the `/mcp/<bank>` path
/// segment of the URL instead, so that spelling is scanned too. An entry for a
/// *different* server in the same map is untouched: the get is keyed on our
/// marker, not on the file. The argv scan is `connect`'s for the same
/// single-reader reason as `default_bank_at`.
fn mcp_bank_at(path: &Path, master: &str) -> Option<String> {
    let raw = std::fs::read_to_string(path).ok()?;
    let root: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let entry = root.get(master)?.get(crate::connect::MARKER)?;
    crate::connect::bank_in_mcp_entry(entry).or_else(|| {
        entry
            .get("url")
            .and_then(serde_json::Value::as_str)
            .and_then(|u| u.split("/mcp/").nth(1))
            .filter(|b| !b.is_empty())
            .map(String::from)
    })
}

/// On-disk size of the store, SQLite sidecars included.
///
/// A WAL database keeps uncommitted pages in `memory.db-wal` and a shared-memory
/// index in `memory.db-shm`, so the main file alone under-reports what the store
/// actually occupies — the larger the bank, the larger the gap. Every file is
/// measured, never created: `doctor` reports on a store, it does not bring one
/// into existence.
fn store_bytes(store: &Path) -> u64 {
    [None, Some("wal"), Some("shm")]
        .iter()
        .map(|suffix| {
            let mut name = store.as_os_str().to_os_string();
            if let Some(suffix) = suffix {
                name.push(format!("-{suffix}"));
            }
            std::fs::metadata(PathBuf::from(name))
                .map(|m| m.len())
                .unwrap_or(0)
        })
        .sum()
}

/// `(banks, memories)` read-only; `None` when the file is missing or unusable.
///
/// Read-only on purpose: `doctor` must not create the database it is reporting
/// on, and a WAL database that is mid-write still reads. `PRAGMA integrity_check`
/// rides the same handle — it writes nothing, and a store with a damaged page
/// passes a `COUNT(*)` while handing back nonsense, so the check runs before the
/// counts and its verdict is the report. `Err` means "opened, but not sound".
fn counts(store: &Path) -> Option<Result<(i64, i64), String>> {
    if !store.exists() {
        return None;
    }
    let conn =
        rusqlite::Connection::open_with_flags(store, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .ok()?;
    if let Err(why) = integrity(&conn) {
        return Some(Err(why));
    }
    let banks = conn
        .query_row("SELECT COUNT(*) FROM banks", [], |r| r.get::<_, i64>(0))
        .ok()?;
    let memories = conn
        .query_row("SELECT COUNT(*) FROM memories", [], |r| r.get::<_, i64>(0))
        .ok()?;
    Some(Ok((banks, memories)))
}

/// `PRAGMA integrity_check`, verbatim, as `Ok(())` or the driver's own complaint.
///
/// The first row is `ok` on a sound store and the offending page on a damaged
/// one, so nothing is summarised away: the text `doctor` prints is the text
/// SQLite produced. Costs one pass over the file, which is why it lives here and
/// not on every request.
fn integrity(conn: &rusqlite::Connection) -> Result<(), String> {
    let verdict: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if verdict == "ok" {
        Ok(())
    } else {
        Err(format!("integrity_check: {}", first_line(&verdict)))
    }
}

/// The first line of a multi-line SQLite complaint, so the screen stays a screen.
fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or(text).trim()
}

/// Fold the WAL into the main file, best effort.
///
/// The one write `doctor` performs, and it is why a plain `cp` of the store
/// taken right after a `doctor` run is a usable backup. `PASSIVE` never blocks:
/// if a live server holds the write lock, or the file is not a WAL database at
/// all, the statement is a no-op and the error is dropped — a checkpoint that
/// did not run is not a health finding. Skipped entirely when the file is
/// absent, so pointing `--db` at a nonexistent path still creates nothing.
fn fold_wal(store: &Path) {
    if !store.exists() {
        return;
    }
    if let Ok(conn) = rusqlite::Connection::open(store) {
        let _ = conn.busy_timeout(std::time::Duration::from_millis(500));
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE)");
    }
}

/// Print the report; return the process exit code.
pub fn run(strict: bool) -> i32 {
    let report = collect();
    println!("{}", report.render());
    match (strict, report.strict_failure()) {
        (true, Some(why)) => {
            eprintln!("memory-wire doctor: {why}");
            1
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use memory_wire::api::MemoryService;
    use memory_wire::memory::Bank;
    use memory_wire::store::{SqliteStore, Store};

    fn bank(id: &str) -> Bank {
        Bank {
            id: id.into(),
            name: id.into(),
        }
    }

    /// A loopback server that answers one request with a fixed status and body —
    /// the shape of a foreign process squatting on the memory-wire port.
    fn foreign(status: &'static str, body: &'static str) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        std::thread::spawn(move || {
            let Ok((mut sock, _)) = listener.accept() else {
                return;
            };
            let mut raw = [0u8; 1024];
            let _ = sock.read(&mut raw);
            let _ = sock.write_all(
                format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        });
        format!("http://{addr}")
    }

    // The bug this fixes: a 2xx is not a health check. Anything else listening
    // on 8888 answers 200, and `doctor` used to call that "up".
    fn blank_report() -> Report {
        Report {
            endpoint: "http://127.0.0.1:8888".to_string(),
            bank: "memory-wire".to_string(),
            store: PathBuf::from("/tmp/mw-doctor-blank.db"),
            store_bytes: 0,
            store_state: StoreState::Ok,
            banks: Some(1),
            memories: Some(1),
            server: ServerState::Up,
            legacy_bank: None,
            elsewhere: None,
            banks_by_memories: Vec::new(),
            harness_banks: Vec::new(),
            bank_source: paths::BankSource::Default,
            stale_serve: None,
        }
    }

    /// A state file naming a live *foreign* process is the stale-serve
    /// signature: the recorded pid runs a binary that is not this one, which
    /// is exactly what the swap-then-forget window looks like from `/proc`.
    #[test]
    fn a_state_file_naming_a_foreign_process_reports_the_stale_serve() {
        let dir = tmp_home("stale-serve");
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("sleep");
        let state = dir.join("serve.json");
        std::fs::write(
            &state,
            serde_json::json!({"pid": child.id() as i32, "addr": "127.0.0.1:18899", "db": "", "started_at": 0})
                .to_string(),
        )
        .expect("write state");
        let mine = std::env::current_exe().expect("exe");
        let finding = stale_serve_at(&state, &mine).expect("a foreign binary must be reported");
        assert!(finding.contains("older binary"), "{finding}");
        assert!(
            finding.contains("daemon stop"),
            "must name the restart: {finding}"
        );
        let _ = child.kill();
        let _ = child.wait();
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The pid naming this very process is the quiet case: same binary, no
    /// finding — a healthy daemon state file must not render a warning.
    #[test]
    fn a_state_file_naming_this_binary_stays_quiet() {
        let dir = tmp_home("fresh-serve");
        let state = dir.join("serve.json");
        std::fs::write(
            &state,
            serde_json::json!({"pid": std::process::id() as i32, "addr": "127.0.0.1:18899", "db": "", "started_at": 0})
                .to_string(),
        )
        .expect("write state");
        let mine = std::env::current_exe().expect("exe");
        assert_eq!(stale_serve_at(&state, &mine), None);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A state file naming a pid that is **gone** is reported, not swallowed
    /// (2026-11-21). This is the defect the field found: `doctor` said `Server:
    /// up` while `daemon status` said `not running: serve.json points at pid
    /// 1371296`. The old code returned `None` here, so the most-wrong state was
    /// the quietest one. The assertion names the symptom, not just "some
    /// finding", because the operator needs to know the two surfaces disagree.
    #[test]
    fn a_dead_serve_pid_is_reported_as_a_stale_state_file() {
        let dir = tmp_home("dead-serve");
        // A pid that cannot exist: the kernel will not have it mapped.
        let dead = i32::MAX;
        let state = dir.join("serve.json");
        std::fs::write(
            &state,
            serde_json::json!({"pid": dead, "addr": "127.0.0.1:18898", "db": "", "started_at": 0})
                .to_string(),
        )
        .expect("write state");
        let mine = std::env::current_exe().expect("exe");
        let found = stale_serve_at(&state, &mine)
            .unwrap_or_else(|| panic!("pid {dead} is not running and must be reported"));
        assert!(
            found.contains(&dead.to_string()),
            "the finding must name the dead pid, got: {found}"
        );
        assert!(
            found.contains("stale"),
            "the finding must say the state file is stale, got: {found}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The rendered report `memory-wire doctor` actually prints, for a dead pid.
    ///
    /// This test exists because the one above did not catch a real defect. The
    /// 2026-11-21 fix put the dead-pid branch in `stale_serve_at` and called it
    /// from `collect` -- and passed its unit test -- while `collect_at`, the
    /// function `doctor::run` uses, set `stale_serve: None` unconditionally. So
    /// the CLI went on printing nothing, exactly as before the fix. Testing the
    /// function and not the entry point is how a green suite ships a change an
    /// operator never sees.
    ///
    /// Asserted on the render, not on the field, because the second half of that
    /// defect was the shared trailing sentence: "the old process keeps serving
    /// the old bytes" is advice for a stale build and nonsense for a dead pid.
    #[test]
    fn the_collected_report_renders_the_dead_pid_finding() {
        let dir = tmp_home("render-dead");
        let store = dir.join("memory.db");
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        svc.store.put_bank(&bank("fresh")).expect("bank");
        // A state file naming THIS store and a pid the kernel does not have.
        std::fs::write(
            dir.join("serve.json"),
            serde_json::json!({
                "pid": i32::MAX,
                "addr": "127.0.0.1:18897",
                "db": store.to_string_lossy(),
                "started_at": 0
            })
            .to_string(),
        )
        .expect("write state");

        // Through the entry point, not through `stale_serve_at`. That is the
        // whole point: the first version of this test called `stale_serve_at`
        // directly and stayed green when `collect_at` was reverted to
        // `stale_serve: None`, which is exactly the defect it was written for.
        let r = collect_at_with_state(
            "http://127.0.0.1:1",
            "fresh",
            &store,
            &dir.join("serve.json"),
        );
        let rendered = r.render();
        assert!(
            rendered.contains("not running"),
            "the rendered report must name the dead pid: {rendered}"
        );
        assert!(
            !rendered.contains("keeps serving the old bytes"),
            "a dead pid has no old process; that advice belongs to a stale build: {rendered}"
        );

        // And a state file for a DIFFERENT store is not this store's finding.
        std::fs::write(
            dir.join("serve.json"),
            serde_json::json!({
                "pid": i32::MAX,
                "addr": "127.0.0.1:18897",
                "db": "/somewhere/else/memory.db",
                "started_at": 0
            })
            .to_string(),
        )
        .expect("rewrite state");
        let other = collect_at_with_state(
            "http://127.0.0.1:1",
            "fresh",
            &store,
            &dir.join("serve.json"),
        );
        assert!(
            !other.render().contains("not running"),
            "a serve record for another DB is not this store's: {}",
            other.render()
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A *copy* of this build at a different path is not stale: the comparison
    /// is on bytes, so an install under a new path with the same build stays
    /// quiet.
    #[test]
    fn a_byte_identical_copy_at_a_different_path_is_not_stale() {
        let dir = tmp_home("copy-serve");
        let mine = std::env::current_exe().expect("exe");
        let copy = dir.join("memory-wire-copy");
        std::fs::copy(&mine, &copy).expect("copy");
        let state = dir.join("serve.json");
        std::fs::write(
            &state,
            serde_json::json!({"pid": std::process::id() as i32, "addr": "127.0.0.1:18899", "db": "", "started_at": 0})
                .to_string(),
        )
        .expect("write state");
        assert_eq!(
            stale_serve_at(&state, &copy),
            None,
            "same bytes, different path"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    /// `--all-hosts`: a wired host whose entries point at a binary other than
    /// this one renders the G6.9 finding naming the path; the same config
    /// pointed at the running binary renders nothing.
    #[test]
    fn hosts_screen_flags_entries_pointing_at_a_foreign_binary() {
        let home = tmp_home("hosts-stale");
        let rel = ".claude/settings.json";
        std::fs::create_dir_all(home.join(".claude")).expect("mkdir");
        let mine = std::env::current_exe().expect("exe");
        let old = r#"{"hooks":{"Stop":[{"matcher":"","hooks":[{"type":"command","command":"/old/dir/memory-wire hook stop","timeout":5}]}]}}"#.to_string();
        std::fs::write(home.join(rel), &old).expect("write");
        let screen = hosts_screen(&home, &mine);
        assert!(screen.contains("claude-code"), "hosts table: {screen}");
        assert!(
            screen.contains("entries point at `/old/dir/memory-wire`"),
            "{screen}"
        );

        // The same host pointed at *this* binary: no finding.
        let fresh = old.replace("/old/dir/memory-wire", &mine.to_string_lossy());
        std::fs::write(home.join(rel), &fresh).expect("write");
        let clean = hosts_screen(&home, &mine);
        assert!(!clean.contains("finding"), "{clean}");
        std::fs::remove_dir_all(&home).ok();
    }

    /// A byte-identical copy at a different path is not stale — same rule as
    /// the stale-serve check, so a renamed install dir does not render a
    /// finding.
    #[test]
    fn hosts_screen_accepts_a_byte_identical_copy() {
        let home = tmp_home("hosts-copy");
        std::fs::create_dir_all(home.join(".claude")).expect("mkdir");
        let mine = std::env::current_exe().expect("exe");
        let copy = home.join("memory-wire");
        std::fs::copy(&mine, &copy).expect("copy");
        let config = format!(
            r#"{{"hooks":{{"Stop":[{{"matcher":"","hooks":[{{"type":"command","command":"{} hook stop","timeout":5}}]}}]}}}}"#,
            copy.display()
        );
        std::fs::write(home.join(".claude/settings.json"), &config).expect("write");
        let screen = hosts_screen(&home, &mine);
        assert!(!screen.contains("finding"), "{screen}");
        std::fs::remove_dir_all(&home).ok();
    }

    fn tmp_home(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mw-doctor-{tag}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp home");
        dir
    }

    #[test]
    fn harness_bank_surfaces_are_read_from_the_files_connect_wrote() {
        let home = tmp_home("surfaces");
        std::fs::create_dir_all(home.join(".omp/agent/extensions")).expect("mkdir");
        std::fs::write(
            home.join(".omp/agent/extensions/memory-wire.ts"),
            "// memory-wire\nvar DEFAULT_BANK = \"memory-wire\";\n",
        )
        .expect("ext");
        std::fs::create_dir_all(home.join(".config/opencode")).expect("mkdir");
        std::fs::write(
            home.join(".config/opencode/opencode.json"),
            r#"{"mcp":{"memory-wire":{"command":["memory-wire","mcp","--bank","omp"],"type":"local"}}}"#,
        )
        .expect("cfg");
        let banks = harness_banks_at(&home);
        assert_eq!(
            banks,
            vec![
                ("omp extension", "memory-wire".to_string()),
                ("opencode mcp entry", "omp".to_string()),
            ]
        );
        std::fs::remove_dir_all(&home).ok();
    }

    #[test]
    fn a_surface_bank_conflict_should_warn_and_agreement_should_stay_quiet() {
        let mut report = blank_report();
        report.harness_banks = vec![
            ("omp extension", "memory-wire".to_string()),
            ("omp mcp entry", "omp".to_string()),
        ];
        let text = report.render();
        assert!(text.contains("disagree"), "{text}");
        assert!(text.contains("`omp`"), "{text}");
        let mut fine = blank_report();
        fine.harness_banks = vec![
            ("omp extension", "omp".to_string()),
            ("omp mcp entry", "omp".to_string()),
        ];
        assert!(!fine.render().contains("disagree"));
    }

    #[test]
    fn a_foreign_two_hundred_should_not_count_as_the_server() {
        let ep = foreign("200 OK", "<html>some other service</html>");
        let dir = std::env::temp_dir().join(format!("mw-doctor-foreign-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        svc.store.put_bank(&bank("demo")).expect("bank");
        svc.retain("demo", "auth uses jose", None).expect("retain");

        let r = collect_at(&ep, "demo", &store);
        assert_eq!(
            r.server,
            ServerState::Down("unexpected health response".to_string()),
            "{r:?}"
        );
        assert!(r
            .strict_failure()
            .unwrap()
            .contains("unexpected health response"));
        std::fs::remove_dir_all(&dir).ok();
    }

    // The real server's body is `ok`, so it still reports up.
    #[test]
    fn a_body_of_ok_should_still_count_as_the_server() {
        let ep = foreign("200 OK", "ok");
        let r = collect_at(&ep, "demo", Path::new("/nonexistent/memory.db"));
        assert_eq!(r.server, ServerState::Up, "{r:?}");
    }

    // A WAL store spends a good part of its bytes outside the main file, so the
    // report adds the `-wal` and `-shm` sidecars in — and creates none of them.
    #[test]
    fn store_bytes_should_include_the_sqlite_sidecars() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-bytes-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let sidecars = ["memory.db", "memory.db-wal", "memory.db-shm"];
        let present = |names: &[&str; 3]| {
            names
                .iter()
                .map(|n| dir.join(n).exists())
                .collect::<Vec<_>>()
        };
        assert_eq!(store_bytes(&store), 0, "a missing store measures zero");

        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        svc.store.put_bank(&bank("b")).expect("bank");
        svc.retain("b", "auth uses jose", None).expect("retain");

        let before = present(&sidecars);
        let total = store_bytes(&store);
        let files: u64 = sidecars
            .iter()
            .map(|n| std::fs::metadata(dir.join(n)).map(|m| m.len()).unwrap_or(0))
            .sum();
        assert!(total >= files, "{total} vs {files} across {sidecars:?}");
        assert!(total > 0, "{total}");
        assert_eq!(
            before,
            present(&sidecars),
            "measuring must not touch the file set"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn collect_at_should_count_a_real_store() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        for id in ["proj", "other"] {
            svc.store.put_bank(&bank(id)).expect("bank");
        }
        svc.retain("proj", "auth uses jose", None).expect("retain");
        svc.retain("proj", "rate limiting via token bucket", None)
            .expect("retain");

        let r = collect_at("http://127.0.0.1:1", "proj", &store);
        assert_eq!(r.banks, Some(2));
        assert_eq!(r.memories, Some(2));
        assert_eq!(r.store_state, StoreState::Ok);
        assert!(r.store_bytes > 0);
        assert!(matches!(r.server, ServerState::Down(_)));
        assert!(r.strict_failure().is_some(), "server down fails strict");

        let text = r.render();
        assert!(text.starts_with("memory-wire doctor\n"), "{text}");
        for line in [
            "  endpoint   http://127.0.0.1:1",
            "  bank       proj",
            "  banks      2",
            "  memories   2",
        ] {
            assert!(text.contains(line), "missing {line:?} in\n{text}");
        }
        assert!(text.contains("  server     down: "), "{text}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn collect_at_should_report_a_missing_store_without_creating_it() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-missing-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let r = collect_at("http://127.0.0.1:1", "demo", &store);
        assert_eq!(r.store_state, StoreState::Missing);
        assert_eq!(r.banks, None);
        assert_eq!(r.memories, None);
        assert_eq!(r.store_bytes, 0);
        assert!(r.render().contains("banks      -"), "{}", r.render());
        assert!(r.strict_failure().is_some());
        assert!(!store.exists(), "doctor must not create the store");
        std::fs::remove_dir_all(&dir).ok();
    }

    // The failure this is for: a store whose pages do not check out still
    // answers `COUNT(*)`, so a healthy-looking report on a rotten bank is worse
    // than no report. The header is left intact — it has to open for the
    // complaint to be anything other than "unreadable" — and a page past it is
    // overwritten, which is what a bad sector looks like from SQLite's side.
    #[test]
    fn a_store_with_a_damaged_page_should_fail_strict() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-corrupt-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        {
            let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
            svc.store.put_bank(&bank("demo")).expect("bank");
            for n in 0..40 {
                svc.retain(
                    "demo",
                    &format!("memory number {n} of the corrupt fixture"),
                    None,
                )
                .expect("retain");
            }
        } // closed, so the WAL is folded and the file is a single file to damage

        let len = std::fs::metadata(&store).expect("stat").len();
        assert!(len > 4096 * 2, "fixture too small to damage: {len}");
        let mut raw = std::fs::read(&store).expect("read");
        raw[4096..4608].fill(0xFF);
        std::fs::write(&store, &raw).expect("write");

        // A healthy server, so the report reaches the store branch: a down server
        // is reported first and would mask what this test is about.
        let r = collect_at(&foreign("200 OK", "ok"), "demo", &store);
        let StoreState::Unreadable(why) = &r.store_state else {
            panic!("a damaged page must not read as healthy: {r:?}");
        };
        assert!(why.contains("integrity_check"), "{why}");
        let strict = r
            .strict_failure()
            .expect("a damaged store must fail --strict");
        assert!(strict.contains("store unreadable"), "{strict}");
        assert!(
            r.render().contains("unreadable: integrity_check"),
            "{}",
            r.render()
        );
        // Counts off a store nobody should trust are withheld, not reported.
        assert_eq!(r.banks, None);
        assert_eq!(r.memories, None);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn render_should_align_every_field() {
        let r = Report {
            endpoint: "http://127.0.0.1:8888".to_string(),
            bank: "demo".to_string(),
            store: PathBuf::from("/tmp/memory.db"),
            store_bytes: 2048,
            store_state: StoreState::Ok,
            banks: Some(3),
            memories: Some(42),
            server: ServerState::Up,
            legacy_bank: None,
            elsewhere: None,
            banks_by_memories: Vec::new(),
            harness_banks: Vec::new(),
            stale_serve: None,
            bank_source: paths::BankSource::Directory,
        };
        assert_eq!(
            r.render(),
            "memory-wire doctor\n  \
endpoint   http://127.0.0.1:8888\n  \
bank       demo\n  \
store      /tmp/memory.db  (2.0 KiB, ok)\n  \
banks      3\n  \
memories   42\n  \
server     up"
        );
        assert!(r.strict_failure().is_none());

        // Each failure mode on its own: the server is reported first, so the
        // store branch needs a healthy server to be reachable in the report.
        let mut only_store = r;
        only_store.server = ServerState::Up;
        only_store.store_state = StoreState::Missing;
        assert!(only_store.strict_failure().unwrap().contains("no store at"));
        let mut unreadable = only_store;
        unreadable.store_state = StoreState::Unreadable("no banks table".to_string());
        assert!(unreadable.strict_failure().unwrap().contains("unreadable"));
    }

    /// The C2 block. The case it exists for: the resolved bank holds nothing and
    /// the data sits in another, so the screen has to name both rather than make
    /// a user run three commands to find out which is which.
    #[test]
    fn the_bank_breakdown_names_every_bank_and_marks_the_resolved_one() {
        let mut r = Report {
            endpoint: "http://127.0.0.1:8888".to_string(),
            bank: "empty-one".to_string(),
            store: PathBuf::from("/tmp/memory.db"),
            store_bytes: 2048,
            store_state: StoreState::Ok,
            banks: Some(3),
            memories: Some(42),
            server: ServerState::Up,
            legacy_bank: None,
            elsewhere: Some(("full-one".to_string(), 40)),
            banks_by_memories: vec![("full-one".to_string(), 40), ("other".to_string(), 2)],
            harness_banks: Vec::new(),
            stale_serve: None,
            bank_source: paths::BankSource::Directory,
        };
        let text = r.render();
        assert!(text.contains("banks by memories:"), "{text}");
        assert!(text.contains("40  full-one"), "largest first: {text}");
        assert!(text.contains("2  other"), "{text}");
        // The resolved bank has no `memories` row, so it cannot come from the
        // store list — the point of listing it by hand.
        assert!(
            text.contains("0  empty-one  <- resolved here, holds nothing"),
            "the resolved bank is named even though it holds none: {text}"
        );
        // And the ordering: the zero row sorts after the real counts.
        let zero_at = text.find("empty-one  <- resolved").expect("a zero row");
        let full_at = text.find("full-one").expect("the full bank");
        assert!(zero_at > full_at, "zero last: {text}");

        // A single bank is not a choice, so the block stays off the screen.
        r.banks_by_memories = vec![("only".to_string(), 42)];
        r.elsewhere = None;
        assert!(!r.render().contains("banks by memories"), "{}", r.render());
    }

    /// A directory whose bank is now derived from its git remote, where the
    /// basename bank still exists: exactly the upgrade case, and the only one
    /// worth a warning. `collect_at` is pointed at a store that holds the old
    /// bank, and the ambient cwd is this repository — whose remote derives
    /// `memory-wire` while its basename is also `memory-wire`, so the two
    /// collide. A temp directory is used for the *store* and the legacy name is
    /// checked against the real cwd, which is why this asserts on the helper
    /// rather than trying to fake a repository.
    #[test]
    fn a_legacy_bank_under_a_different_name_should_warn_and_change_nothing() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-legacy-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let legacy = paths::legacy_bank_in(&std::env::current_dir().expect("cwd"));
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        svc.store.put_bank(&bank(&legacy)).expect("bank");
        svc.retain(&legacy, "auth uses jose", None).expect("retain");

        // A different current bank, so the rename is the thing being reported.
        let r = collect_at("http://127.0.0.1:1", "derived-name", &store);
        assert_eq!(r.legacy_bank.as_deref(), Some(legacy.as_str()), "{r:?}");
        let text = r.render();
        assert!(text.contains("warning"), "{text}");
        assert!(text.contains("derived-name"), "{text}");
        assert!(text.contains(&format!("`{legacy}`")), "{text}");
        assert!(text.contains("--bank"), "must name the way out: {text}");
        assert!(text.contains("MEMORY_WIRE_BANK"), "{text}");

        // Read-only: the warning is a report, not a repair. Both banks stand.
        let after = MemoryService::new(SqliteStore::open(&store).expect("open"));
        assert_eq!(
            after.bank_stats("derived-name").expect("new bank").memories,
            0,
            "doctor must not move memories"
        );
        assert_eq!(after.bank_stats(&legacy).expect("legacy bank").memories, 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// No legacy bank in the store, and the resolved name unchanged: nothing to
    /// warn about, so the screen stays a screen.
    #[test]
    fn no_legacy_bank_should_leave_the_screen_quiet() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-nowarn-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        svc.store.put_bank(&bank("unrelated")).expect("bank");

        let r = collect_at("http://127.0.0.1:1", "derived-name", &store);
        assert_eq!(r.legacy_bank, None, "{r:?}");
        assert!(!r.render().contains("warning"), "{}", r.render());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The regression for the bug this finding was measured against.
    ///
    /// A `banks` row is created on connect and by `retain`, so the old check
    /// fired on the row's existence and then told the user their memories "were
    /// kept" in a bank that held none. Measured on a real store: the
    /// legacy-named bank had 0 rows while 710 memories sat in a third bank, so
    /// the warning named the wrong bank and promised a history that never
    /// happened.
    #[test]
    fn a_legacy_bank_row_with_no_memories_should_stay_quiet() {
        let dir =
            std::env::temp_dir().join(format!("mw-doctor-emptylegacy-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let legacy = paths::legacy_bank_in(&std::env::current_dir().expect("cwd"));
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        // The bank exists as a row, and holds nothing.
        svc.store.put_bank(&bank(&legacy)).expect("bank");

        let r = collect_at("http://127.0.0.1:1", "derived-name", &store);
        assert_eq!(r.legacy_bank, None, "an empty bank is not an orphan: {r:?}");
        assert!(!r.render().contains("warning"), "{}", r.render());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A store holding memories and a hook resolving to an empty bank is a working
    /// install that recalls nothing, and nothing on the screen said so. This is
    /// the finding that answers "where is my corpus?".
    #[test]
    fn an_empty_resolved_bank_should_point_at_the_bank_that_has_the_memories() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-elsewhere-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        svc.store.put_bank(&bank("omp")).expect("bank");
        for i in 0..3 {
            svc.retain("omp", &format!("corpus memory {i}"), None)
                .expect("retain");
        }

        let r = collect_at("http://127.0.0.1:1", "ishan-parihar-memory-wire", &store);
        assert_eq!(r.elsewhere, Some(("omp".to_string(), 3)), "{r:?}");
        let text = r.render();
        assert!(text.contains("holds no memories"), "{text}");
        assert!(text.contains("`omp` holds 3"), "{text}");
        // Must name both ways out, or the finding is a complaint with no exit.
        assert!(text.contains("--bank omp"), "{text}");
        assert!(text.contains("MEMORY_WIRE_BANK=omp"), "{text}");

        // Read-only, like every other finding here.
        let after = MemoryService::new(SqliteStore::open(&store).expect("open"));
        assert_eq!(
            after
                .bank_stats("ishan-parihar-memory-wire")
                .expect("new bank")
                .memories,
            0,
            "doctor must not move memories"
        );
        assert_eq!(after.bank_stats("omp").expect("omp").memories, 3);
        std::fs::remove_dir_all(&dir).ok();

    }

    /// The finding names a flag; this pins that it also names the *input* that
    /// produced the bank, because the flag only helps a reader who already knows
    /// which rung of `resolve_bank_with` resolved it. A reader told to reconnect
    /// a host when the bank came from `MEMORY_WIRE_BANK` goes and edits a file
    /// that was never involved.
    #[test]
    fn the_empty_bank_finding_names_the_input_that_produced_it() {
        // The ambient source is read from the process environment and the cwd,
        // so this asserts the two halves that are deterministic in a test: the
        // label and the fix are derived from the same enum, and an env-sourced
        // bank gets the env answer rather than the reconnect answer.
        let r = Report {
            bank: "some-bank".to_string(),
            elsewhere: Some(("omp".to_string(), 7)),
            bank_source: paths::BankSource::Env,
            ..Report {
                endpoint: "http://127.0.0.1:1".to_string(),
                bank: String::new(),
                store: std::path::PathBuf::from("/dev/null"),
                store_bytes: 0,
                store_state: StoreState::Missing,
                banks: None,
                memories: None,
                server: ServerState::Down("test".to_string()),
                legacy_bank: None,
                elsewhere: None,
                banks_by_memories: Vec::new(),
                harness_banks: Vec::new(),
                stale_serve: None,
                bank_source: paths::BankSource::Default,
            }
        };
        let text = r.render();
        assert!(text.contains("from MEMORY_WIRE_BANK"), "{text}");
        assert!(
            text.contains("unset MEMORY_WIRE_BANK"),
            "an env-sourced bank must not be told to reconnect: {text}"
        );

        let derived = Report {
            bank_source: paths::BankSource::Remote,
            ..r
        };
        let text = derived.render();
        assert!(text.contains("derived from the origin remote"), "{text}");
        assert!(
            text.contains("connect --bank"),
            "a derived bank must name the pin: {text}"
        );
    }

    /// The finding is only for a bank that is actually empty. A resolved bank with
    /// memories in it is the normal case and must not be second-guessed.
    #[test]
    fn a_resolved_bank_with_memories_should_not_be_second_guessed() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-notempty-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        svc.retain("this-repo", "auth uses jose", None)
            .expect("retain");
        svc.retain("other-repo", "something else entirely", None)
            .expect("retain");

        let r = collect_at("http://127.0.0.1:1", "this-repo", &store);
        assert_eq!(r.elsewhere, None, "{r:?}");
        assert!(!r.render().contains("finding"), "{}", r.render());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// With no memories anywhere there is nothing to point at, so a fresh install
    /// is not greeted by a finding about a corpus it does not have.
    #[test]
    fn an_empty_store_should_not_report_a_missing_corpus() {
        let dir = std::env::temp_dir().join(format!("mw-doctor-nostore-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("tmp");
        let store = dir.join("memory.db");
        let svc = MemoryService::new(SqliteStore::open(&store).expect("open"));
        svc.store.put_bank(&bank("fresh")).expect("bank");

        let r = collect_at("http://127.0.0.1:1", "fresh", &store);
        assert_eq!(r.elsewhere, None, "{r:?}");
        assert!(!r.render().contains("finding"), "{}", r.render());
        std::fs::remove_dir_all(&dir).ok();
    }
}
