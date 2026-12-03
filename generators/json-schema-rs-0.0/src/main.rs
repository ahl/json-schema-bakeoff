//! json-schema-rs 0.0 generator for the bakeoff harness.
//!
//!   version                → "json-schema-rs <crate version>"
//!   generate <out_dir>     → stdin: JSON array of {key, draft, schema}; writes
//!                             <out_dir>/<key>.rs (module + __conformance_check)
//!                             and <out_dir>/batch-deps.toml;
//!                             stdout: JSON array of {key, status, message?}
//!
//! Building and running the generated Rust is delegated to `rust-batch`
//! (see generator.toml).
//!
//! `generate` is a supervisor over a worker subprocess (`generate-worker`, a
//! private third verb), as in the typify generators. json-schema-rs walks
//! `$ref`s with no visited set, so a recursive schema never finishes, and some
//! SchemaStore schemas grow without bound in memory. The worker streams one
//! status line per group. The supervisor kills a worker that spends more than
//! `TIMEOUT` on one group or whose memory exceeds `MEMORY_LIMIT`, records that
//! group as a `panic`, and starts a new worker at the next group. A worker that
//! dies on its own has the group it was on recorded the same way. The allocator
//! keeps memory that a large generation freed, and that memory counts toward
//! the limit for later groups in the same worker. A group killed for memory in
//! a worker that has finished other groups is therefore retried in a new
//! worker, and a worker that still holds more than `RECYCLE_MEMORY` after a
//! group is replaced so that retries are rare.

mod generate;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[path = "../../../rust-batch/src/crashguard.inc.rs"]
mod crashguard;

#[derive(Deserialize)]
struct Group {
    key: String,
    /// Suite directory the schema came from (`draft7`, ...). Selects the
    /// dialect; absent or unrecognized is an `error` for the group.
    #[serde(default)]
    draft: Option<String>,
    schema: serde_json::Value,
}

#[derive(Clone, Serialize, Deserialize)]
struct Status {
    key: String,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
}

/// The worker's stdout protocol. Indices are absolute positions in the group
/// list so a restart can't shift the supervisor's cursor.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Msg {
    /// Printed once, as soon as the worker has the group list. Without it the
    /// supervisor can't tell a crash on a group from a worker that never
    /// started (an unreadable group file, a broken executable).
    Ready { start: usize },
    /// The status for the group at `i`.
    Done {
        i: usize,
        #[serde(flatten)]
        status: Status,
    },
}

/// How long one group gets before the supervisor kills its worker.
const TIMEOUT: Duration = Duration::from_secs(60);

/// The most memory a worker may use before the supervisor kills it.
///
/// The same limit as the typify generators, so every Rust row is cut off at
/// the same point. 8 GiB also leaves room for the harness on a 16 GB CI
/// runner. On macOS the measure is the physical footprint, which includes
/// compressed memory; on Linux it is the resident set. Neither platform has
/// another limit: macOS doesn't enforce `RLIMIT_AS`, and an address-space
/// limit on Linux would turn the overrun into an allocation failure with a
/// different message.
const MEMORY_LIMIT: u64 = 8 << 30;

/// A worker holding more than this after finishing a group is replaced.
/// Nearly every group stays far below it.
const RECYCLE_MEMORY: u64 = 1 << 30;

/// How often the supervisor checks a worker's memory and elapsed time.
const POLL: Duration = Duration::from_millis(50);

/// Groups that take longer than this, or use more memory than
/// `NOTE_MEMORY`, are reported on stderr.
const NOTE_TIME: Duration = Duration::from_secs(5);
const NOTE_MEMORY: u64 = 1 << 30;

/// How much of a dead worker's stderr to keep in the panic text.
const STDERR_TAIL: usize = 400;

/// Where the supervisor parks the group list for its workers.
const GROUPS_FILE: &str = ".groups.json";

fn main() -> Result<()> {
    crashguard::install();
    let args: Vec<String> = std::env::args().collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [_, "version"] => {
            println!("{}", generate::VERSION);
            Ok(())
        }
        [_, "generate", out_dir] => supervise(Path::new(out_dir)),
        [_, "generate-worker", out_dir, start] => work(Path::new(out_dir), start.parse()?),
        _ => anyhow::bail!("usage: version | generate <out_dir>"),
    }
}

/// Run the whole group list through worker processes, restarting past any
/// group that kills one, and print the status array the harness expects.
fn supervise(out_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(out_dir)?;
    // What the generated modules' derive needs; rust-batch appends this to
    // the batch crate's manifest.
    std::fs::write(out_dir.join("batch-deps.toml"), generate::BATCH_DEPS)?;

    let mut groups = Vec::new();
    std::io::stdin().lock().read_to_end(&mut groups)?;
    let keys: Vec<String> = serde_json::from_slice::<Vec<Group>>(&groups)
        .context("reading groups from stdin")?
        .into_iter()
        .map(|g| g.key)
        .collect();
    std::fs::write(out_dir.join(GROUPS_FILE), &groups)?;

    let exe = std::env::current_exe().context("locating our own executable")?;
    let mut statuses: Vec<Option<Status>> = vec![None; keys.len()];
    let mut cursor = 0;
    while cursor < keys.len() {
        match run_worker(&exe, out_dir, cursor, &keys, &mut statuses)? {
            End::Reported => break,
            // The worker was killed after it reported the group it was killed
            // for, so no group is blamed.
            End::Resume(next) => cursor = next,
            End::Died(next, death) => {
                statuses[next] = Some(Status {
                    key: keys[next].clone(),
                    status: "panic".to_string(),
                    message: Some(death),
                });
                cursor = next + 1;
            }
        }
    }

    let statuses = statuses
        .into_iter()
        .zip(&keys)
        .map(|(s, key)| s.with_context(|| format!("no worker reported a status for {key}")))
        .collect::<Result<Vec<Status>>>()?;
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(serde_json::to_string(&statuses)?.as_bytes())?;
    stdout.write_all(b"\n")?;
    stdout.flush()?;
    Ok(())
}

/// How a worker run ended.
enum End {
    /// It reported every group through the end of the list.
    Reported,
    /// It reported up to `next` and was killed for a group it had finished,
    /// replaced for the memory it held, or killed for memory on a group that
    /// a fresh worker should retry.
    Resume(usize),
    /// It died or was killed at `next` without reporting it.
    Died(usize, String),
}

/// Why the supervisor killed a worker.
enum Kill {
    Timeout,
    Memory,
    Recycle,
}

/// What a worker has told us so far.
struct Progress {
    /// One past the last group reported: where a restart resumes.
    next: usize,
    /// Has the worker said it got going at all?
    ready: bool,
}

impl Progress {
    fn apply(&mut self, line: &[u8], start: usize, statuses: &mut [Option<Status>]) -> Result<()> {
        let msg: Msg = serde_json::from_slice(line)
            .with_context(|| format!("worker printed {:?}", String::from_utf8_lossy(line)))?;
        match msg {
            Msg::Ready { start: s } => {
                anyhow::ensure!(!self.ready && s == start, "worker started at group {s}, not {start}");
                self.ready = true;
            }
            Msg::Done { i, status } => {
                anyhow::ensure!(self.ready, "worker reported group {i} before it was ready");
                anyhow::ensure!(i == self.next, "worker reported group {i}, not {}", self.next);
                statuses[i] = Some(status);
                self.next = i + 1;
            }
        }
        Ok(())
    }
}

/// Spawn one worker from `start` and fill in the statuses it reports.
fn run_worker(
    exe: &Path,
    out_dir: &Path,
    start: usize,
    keys: &[String],
    statuses: &mut [Option<Status>],
) -> Result<End> {
    let mut child = Command::new(exe)
        .arg("generate-worker")
        .arg(out_dir)
        .arg(start.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("spawning {} generate-worker", exe.display()))?;
    // A protocol error ends the run. The worker goes with it, since it may be
    // on a schema that never finishes.
    let end = watch(&mut child, start, keys, statuses);
    if end.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    end
}

/// Read one worker's reports until it ends or the supervisor kills it.
fn watch(child: &mut Child, start: usize, keys: &[String], statuses: &mut [Option<Status>]) -> Result<End> {
    // Both pipes get their own thread: a worker that filled one while we read
    // the other would deadlock, and reading stdout on a thread lets the main
    // loop check the worker between lines.
    let mut err = child.stderr.take().expect("piped stderr");
    let errors = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = err.read_to_end(&mut s);
        String::from_utf8_lossy(&s).into_owned()
    });
    let out = child.stdout.take().expect("piped stdout");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut out = BufReader::new(out);
        loop {
            let mut line = Vec::new();
            let read = out.read_until(b'\n', &mut line);
            // A line without its newline is one the worker was writing when
            // it was killed. It reports nothing, so we drop it.
            if read.is_ok() && line.last() != Some(&b'\n') {
                break;
            }
            let failed = read.is_err();
            if tx.send(read.map(|_| line)).is_err() || failed {
                break;
            }
        }
    });

    let mut p = Progress { next: start, ready: false };
    let mut since = Instant::now();
    let mut peak = 0;
    let killed = loop {
        let before_poll = p.next;
        match rx.recv_timeout(POLL) {
            Ok(line) => {
                let before = p.next;
                p.apply(&line.context("reading worker stdout")?, start, statuses)?;
                if p.next != before {
                    note(&keys[before], since.elapsed(), peak);
                    since = Instant::now();
                    peak = 0;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break None,
        }
        let memory = footprint(child).unwrap_or(0);
        if p.next != before_poll && memory > RECYCLE_MEMORY {
            break Some(kill(child, Kill::Recycle));
        }
        peak = peak.max(memory);
        if memory > MEMORY_LIMIT {
            break Some(kill(child, Kill::Memory));
        }
        if since.elapsed() > TIMEOUT {
            break Some(kill(child, Kill::Timeout));
        }
    };
    // The group the worker was on when we decided to kill it.
    let blamed = p.next;
    let status = child.wait()?;
    // Anything the worker wrote between the decision and the kill. The reader
    // reaches EOF once the worker is gone.
    for line in rx.iter() {
        p.apply(&line.context("reading worker stdout")?, start, statuses)?;
    }
    let stderr = tail(errors.join().unwrap_or_default().trim(), STDERR_TAIL);
    if p.next == statuses.len() {
        return Ok(End::Reported);
    }
    // A worker that stopped early without ever announcing itself, or that
    // stopped early and exited cleanly, didn't crash on a schema: something
    // is wrong with us (a bad group file, a missing executable). Blaming
    // groups one at a time would quietly turn that into a run full of panics.
    anyhow::ensure!(p.ready, "generate-worker never reported itself ready ({status}): {stderr}");
    let death = match killed {
        // The worker finished the group just before the kill landed, or we
        // replaced it between groups.
        Some(_) if p.next != blamed => return Ok(End::Resume(p.next)),
        Some(Kill::Recycle) => return Ok(End::Resume(p.next)),
        // Memory the worker kept from earlier groups counts toward the limit,
        // so a fresh worker retries the group. A group is recorded as killed
        // for memory only when it alone exceeds the limit.
        Some(Kill::Memory) if blamed > start => return Ok(End::Resume(blamed)),
        // A schema that never finishes can reach either limit first depending
        // on the machine, so both kills record the same message.
        Some(Kill::Timeout | Kill::Memory) => format!(
            "exceeded {} s or {} GiB of memory; the generator process was killed",
            TIMEOUT.as_secs(),
            MEMORY_LIMIT >> 30
        ),
        None => {
            anyhow::ensure!(
                !status.success(),
                "generate-worker stopped at group {} of {} but exited cleanly: {stderr}",
                p.next,
                statuses.len()
            );
            // The runtime's message names the thread by its OS thread id,
            // which differs from run to run, so we replace it.
            if stderr.contains("has overflowed its stack") {
                format!(
                    "stack overflow: json-schema-rs overflowed its {} MiB stack ({status})",
                    generate::STACK_SIZE >> 20
                )
            } else if stderr.is_empty() {
                format!("json-schema-rs crashed the generator process ({status})")
            } else {
                format!("json-schema-rs crashed the generator process ({status}): {stderr}")
            }
        }
    };
    note(&keys[p.next], since.elapsed(), peak);
    Ok(End::Died(p.next, death))
}

fn kill(child: &mut Child, why: Kill) -> Kill {
    let _ = child.kill();
    why
}

/// Report a slow or large group on stderr.
fn note(key: &str, elapsed: Duration, peak: u64) {
    if elapsed > NOTE_TIME || peak > NOTE_MEMORY {
        eprintln!(
            "json-schema-rs-0.0: {key}: {:.1} s, peak {:.1} GiB",
            elapsed.as_secs_f64(),
            peak as f64 / (1u64 << 30) as f64
        );
    }
}

/// The worker's memory use in bytes: physical footprint on macOS.
#[cfg(target_os = "macos")]
fn footprint(child: &Child) -> Option<u64> {
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    let rc = unsafe {
        libc::proc_pid_rusage(
            child.id() as libc::c_int,
            libc::RUSAGE_INFO_V2,
            &mut info as *mut libc::rusage_info_v2 as *mut libc::rusage_info_t,
        )
    };
    (rc == 0).then_some(info.ri_phys_footprint)
}

/// The worker's memory use in bytes: resident set size on Linux.
#[cfg(target_os = "linux")]
fn footprint(child: &Child) -> Option<u64> {
    let statm = std::fs::read_to_string(format!("/proc/{}/statm", child.id())).ok()?;
    let pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    Some(pages * u64::try_from(page).ok()?)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn footprint(_child: &Child) -> Option<u64> {
    None
}

/// The worker: generate groups from `start` onward, writing each module and
/// reporting its status on stdout as it goes.
fn work(out_dir: &Path, start: usize) -> Result<()> {
    let groups: Vec<Group> =
        serde_json::from_slice(&std::fs::read(out_dir.join(GROUPS_FILE)).context("reading the group list")?)?;
    let mut stdout = std::io::stdout().lock();
    // Flush every line: the supervisor reads what arrived to decide who to
    // blame, and a process killed by the crash guard loses its buffers.
    writeln!(stdout, "{}", serde_json::to_string(&Msg::Ready { start })?)?;
    stdout.flush()?;
    for (i, g) in groups.into_iter().enumerate().skip(start) {
        let status = generate_one(out_dir, g)?;
        writeln!(stdout, "{}", serde_json::to_string(&Msg::Done { i, status })?)?;
        stdout.flush()?;
    }
    Ok(())
}

/// Generate one group, writing its module, and return its status.
fn generate_one(out_dir: &Path, g: Group) -> Result<Status> {
    // A draft this integration has no `SpecVersion` for is an error for
    // the group rather than a generation against a guessed dialect.
    let spec = match generate::spec_version(g.draft.as_deref()) {
        Ok(spec) => spec,
        Err(message) => {
            return Ok(Status { key: g.key, status: "error".to_string(), message: Some(message) });
        }
    };
    let status = match generate::generate(&g.schema, spec) {
        generate::GenOutcome::Code { code, root } => {
            // The generated buffer is used verbatim: it opens with a
            // `//!` doc comment and `use` items, both of which are fine
            // at the top of a module file, and it never emits
            // `extern crate` or a path rooted at `crate::`.
            let source = format!(
                "{code}\n\
                 // root type: {root}\n\
                 pub fn __conformance_check(v: ::serde_json::Value) -> ::std::result::Result<(), ::std::string::String> {{\n\
                 \x20   ::serde_json::from_value::<{root}>(v).map(|_| ()).map_err(|e| e.to_string())\n\
                 }}\n"
            );
            std::fs::write(out_dir.join(format!("{}.rs", g.key)), source)?;
            Status { key: g.key, status: "ok".to_string(), message: None }
        }
        generate::GenOutcome::Error(m) => Status { key: g.key, status: "error".to_string(), message: Some(m) },
        generate::GenOutcome::Panic(m) => Status { key: g.key, status: "panic".to_string(), message: Some(m) },
    };
    Ok(status)
}

fn tail(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut start = s.len() - max;
    while start < s.len() && !s.is_char_boundary(start) {
        start += 1;
    }
    format!("... {}", &s[start..])
}
