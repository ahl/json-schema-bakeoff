//! Emit generated modules into a batch workspace, build it, drop modules
//! that fail, and build a runner over the survivors.
//!
//! Each module (written by the generator) exposes `__conformance_check`,
//! which deserializes a `serde_json::Value` into that group's root type. The
//! modules are split into chunks, and each chunk is a binary crate, a worker
//! whose root declares its modules and holds a static dispatch table. The
//! runner crate (`dispatch.inc.rs`) depends on no chunk: it speaks the
//! harness's protocol and hands each case to its chunk's worker. Every file
//! lives in `src/`, so rustc names a module's file `src/<key>.rs` whichever
//! chunk holds it.
//!
//! Chunks bound rustc's memory. One crate that holds every module of a cold
//! run peaks above 20 GB for some generators; peak memory grows with the
//! number of derives a crate expands, so a chunk is capped by that count
//! (see `weight`). Cargo builds a few chunks at a time, in waves, so the
//! total stays bounded too. Each worker links only its own chunk: one
//! binary over every chunk of json-schema-rs's output takes the linker
//! about 10 GB.
//!
//! Because rustc stops at phase boundaries (parse, name resolution, typeck)
//! we can't learn about every broken module in one go, so we loop: attribute
//! each error to a module by the file name in its spans, drop those modules
//! from their chunk's root, and build again. Only the chunks that lost a
//! module are rebuilt. Two or three passes is typical.

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// One generated module.
#[derive(Debug, Clone)]
pub struct BatchInput {
    /// Module name, a valid Rust identifier unique within the batch
    /// (e.g. `g_0123abcd4567`).
    pub key: String,
    /// Complete module source (items only), including
    /// `pub fn __conformance_check(v: ::serde_json::Value) -> Result<(), String>`.
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileOutcome {
    Ok,
    /// Rendered rustc diagnostic(s) for this module.
    Fail(String),
}

#[derive(Debug)]
pub struct CompiledBatch {
    pub outcomes: BTreeMap<String, CompileOutcome>,
    /// The runner command: the runner binary and the chunk table it reads
    /// (empty if no module survived).
    pub runner: Vec<PathBuf>,
}

/// Name of the per-module entry point every generator must define.
pub const CHECK_FN: &str = "__conformance_check";

/// Turns `SIGABRT` into a plain exit so a crash in the runner doesn't raise
/// the macOS Crash Reporter dialog. Embedded in each chunk's worker.
const CRASHGUARD: &str = include_str!("crashguard.inc.rs");

/// The runner crate's `main.rs`, which hands each case to its chunk's worker.
const DISPATCH: &str = include_str!("dispatch.inc.rs");

/// How many check/build passes we'll spend shaking out broken modules.
const MAX_PASSES: usize = 10;

/// Cap on the stored diagnostic text per module; these end up in
/// `results.json` and a single error can be enormous.
const MAX_DIAG_LEN: usize = 4000;

/// How many rendered errors to keep per module.
const MAX_DIAGS_PER_MODULE: usize = 3;

/// The package that builds the runner.
const RUNNER_PACKAGE: &str = "conformance-batch";

/// How chunks are sized and scheduled.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Cap on the summed `weight` of a chunk's modules. A module heavier
    /// than this is a chunk by itself.
    pub chunk_weight: usize,
    /// How many chunks one cargo invocation builds. A wave also stops at
    /// this many times `chunk_weight`, so a heavy module shares its wave
    /// with less.
    pub chunks_per_wave: usize,
}

/// Measured on SchemaStore output (cold builds, opt-level 0): rustc peaks at
/// 1.4 to 2.4 GB per 1000 derives across typify, quicktype, schemafy and
/// json-schema-rs, plus a few hundred MB for the dependencies' metadata. A
/// chunk of 600 is about 1.5 GB, and a wave of four stays under 8 GB. The
/// largest single module (json-schema-rs, 1564 derives) peaks at 5.2 GB
/// built alone. On full cold runs the compilers peaked at 2.5 to 3.9 GB in
/// total.
pub const LIMITS: Limits = Limits { chunk_weight: 600, chunks_per_wave: 4 };

/// A module's share of a chunk: one per derive attribute, which tracks
/// rustc's peak memory better than bytes or lines do, plus one for the
/// module's own `__conformance_check` instantiation.
fn weight(source: &str) -> usize {
    1 + source.matches("#[derive").count()
}

/// One library crate in the batch workspace.
struct Chunk {
    /// Every module assigned to this chunk, alive or not.
    keys: Vec<String>,
    weight: usize,
}

impl Chunk {
    /// The package and worker name, which carries the batch's runner name.
    /// Cargo hashes a workspace member's path relative to the workspace root,
    /// so two batches' `chunks/000` with the same name would share build
    /// outputs in the shared target dir, and one would run the other's
    /// worker.
    fn package(bin: &str, index: usize) -> String {
        format!("{bin}-chunk-{index:03}")
    }

    /// The crate root in `src/`; no module key can be named this.
    fn root(index: usize) -> String {
        format!("chunk-{index:03}.rs")
    }
}

/// Build the batch at `crate_dir` (created/overwritten) using the shared
/// `target_dir`, and return per-module outcomes plus the runner.
///
/// Inputs that repeat a key with byte-identical code collapse into one
/// module (and one entry in `outcomes`); a key reused for different code
/// is an error.
pub fn compile_batch(crate_dir: &Path, target_dir: &Path, inputs: &[BatchInput], extra_deps: &str) -> Result<CompiledBatch> {
    compile_batch_with(crate_dir, target_dir, inputs, extra_deps, LIMITS)
}

pub fn compile_batch_with(
    crate_dir: &Path,
    target_dir: &Path,
    inputs: &[BatchInput],
    extra_deps: &str,
    limits: Limits,
) -> Result<CompiledBatch> {
    let src = crate_dir.join("src");
    // Keep the crate directory: Cargo.lock lives there, and re-resolving
    // dependencies on every run both costs a network round trip and risks a
    // version bump that invalidates the shared target dir. Files are only
    // rewritten when their contents change, so cargo sees an unchanged chunk
    // as fresh and a repeated build of the same modules reuses every chunk
    // that lost no module.
    std::fs::create_dir_all(&src).with_context(|| format!("creating {}", src.display()))?;
    std::fs::create_dir_all(target_dir).with_context(|| format!("creating {}", target_dir.display()))?;

    // Batches share one target dir, and cargo uplifts every batch's binary
    // to `<target>/debug/<bin name>`, so the name has to be per-batch or
    // concurrent batches overwrite each other's runner.
    let bin = bin_name(crate_dir);

    // Keys are content-derived upstream, so two identical groups (the same
    // schema in two different suite files, say) can share one. That's
    // harmless: they'd compile to the same module and the caller looks
    // results up by key. Only a key reused for *different* code is a bug.
    let mut modules: BTreeMap<&str, &str> = BTreeMap::new();
    for input in inputs {
        anyhow::ensure!(is_ident(&input.key), "module key {:?} is not a plain identifier", input.key);
        // `src/main.rs` is ours; a module claiming it would be silently
        // clobbered by (or clobber) the dispatch table.
        anyhow::ensure!(input.key != "main", "module key \"main\" collides with the batch crate's main.rs");
        match modules.get(input.key.as_str()) {
            Some(first) => anyhow::ensure!(
                *first == input.source,
                "module key {:?} used for two different modules",
                input.key
            ),
            None => {
                modules.insert(&input.key, &input.source);
            }
        }
    }
    if modules.is_empty() {
        return Ok(CompiledBatch { outcomes: BTreeMap::new(), runner: Vec::new() });
    }

    let chunks = plan_chunks(&modules, limits.chunk_weight);
    let chunk_of: BTreeMap<&str, usize> =
        chunks.iter().enumerate().flat_map(|(i, c)| c.keys.iter().map(move |k| (k.as_str(), i))).collect();

    // `src/` holds the modules, each chunk's root (`chunk-NNN.rs`, which no
    // key can collide with) and the runner's `main.rs`. Anything else is
    // left from an earlier batch.
    let mut wanted: BTreeSet<String> = modules.keys().map(|k| format!("{k}.rs")).collect();
    wanted.insert("main.rs".to_string());
    wanted.extend((0..chunks.len()).map(Chunk::root));
    remove_unwanted(&src, &wanted)?;
    let wanted_chunks: BTreeSet<String> = (0..chunks.len()).map(|i| format!("{i:03}")).collect();
    remove_unwanted(&crate_dir.join("chunks"), &wanted_chunks)?;
    for (key, source) in &modules {
        write_if_changed(&src.join(format!("{key}.rs")), source)?;
    }

    write_if_changed(&crate_dir.join("Cargo.toml"), WORKSPACE_TOML)?;
    write_if_changed(&crate_dir.join("runner").join("Cargo.toml"), &runner_toml(&bin))?;
    write_if_changed(&src.join("main.rs"), DISPATCH)?;
    // Cargo names a member's files relative to the workspace root when the
    // target path is absolute and under it, so rustc's spans read
    // `src/<key>.rs`. A relative `../../src` would show up as
    // `chunks/000/../../src/<key>.rs`. Cargo finds the root from its working
    // directory, which the OS reports with symlinks resolved.
    let abs_src = std::fs::canonicalize(&src).with_context(|| format!("resolving {}", src.display()))?;
    for i in 0..chunks.len() {
        let manifest = crate_dir.join("chunks").join(format!("{i:03}")).join("Cargo.toml");
        write_if_changed(&manifest, &chunk_toml(&bin, i, &abs_src, extra_deps))?;
    }

    let keys: BTreeSet<String> = modules.keys().map(|k| k.to_string()).collect();
    let mut alive = keys.clone();
    let mut failures: BTreeMap<String, String> = BTreeMap::new();
    let mut dirty: BTreeSet<usize> = (0..chunks.len()).collect();
    let built = converge(crate_dir, target_dir, &bin, &chunks, &chunk_of, limits, &mut alive, &mut dirty, &mut failures)?;

    // The uplifted binaries live in the shared target dir, which the
    // next build (or a `cargo clean`) is free to churn. Keep a private
    // copy next to the batch's sources.
    let mut runner = Vec::new();
    let bins = crate_dir.join("bins");
    let mut wanted_bins = BTreeSet::new();
    if let Some(built) = built {
        let abs = std::fs::canonicalize(crate_dir).with_context(|| format!("resolving {}", crate_dir.display()))?;
        let mut table: BTreeMap<&str, PathBuf> = BTreeMap::new();
        for (i, exe) in &built.workers {
            let name = Chunk::package(&bin, *i);
            let mine = abs.join("bins").join(&name);
            copy_file(exe, &mine)?;
            for key in chunks[*i].keys.iter().filter(|k| alive.contains(*k)) {
                table.insert(key, mine.clone());
            }
            wanted_bins.insert(name);
        }
        let table_path = abs.join("chunks.json");
        write_if_changed(&table_path, &serde_json::to_string_pretty(&table)?)?;
        let mine = abs.join("runner-bin");
        copy_file(&built.runner, &mine)?;
        runner = vec![mine, table_path];
    }
    remove_unwanted(&bins, &wanted_bins)?;

    let mut outcomes: BTreeMap<String, CompileOutcome> = BTreeMap::new();
    for key in keys {
        let outcome = match failures.remove(&key) {
            Some(text) => CompileOutcome::Fail(text),
            None => {
                debug_assert!(alive.contains(&key));
                CompileOutcome::Ok
            }
        };
        outcomes.insert(key, outcome);
    }

    Ok(CompiledBatch { outcomes, runner })
}

/// Assign modules to chunks in key order, closing a chunk when the next
/// module would take it past `cap`.
fn plan_chunks(modules: &BTreeMap<&str, &str>, cap: usize) -> Vec<Chunk> {
    let mut chunks: Vec<Chunk> = Vec::new();
    for (key, source) in modules {
        let w = weight(source);
        match chunks.last_mut() {
            Some(c) if c.weight + w <= cap => {
                c.keys.push(key.to_string());
                c.weight += w;
            }
            _ => chunks.push(Chunk { keys: vec![key.to_string()], weight: w }),
        }
    }
    chunks
}

/// Group the dirty chunks into waves of at most `chunks_per_wave` chunks and
/// `chunks_per_wave * chunk_weight` weight, in chunk order.
fn waves(chunks: &[Chunk], dirty: &BTreeSet<usize>, limits: Limits) -> Vec<Vec<usize>> {
    let cap = limits.chunks_per_wave * limits.chunk_weight;
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut weight = 0;
    for &i in dirty {
        match out.last_mut() {
            Some(wave) if wave.len() < limits.chunks_per_wave && weight + chunks[i].weight <= cap => {
                wave.push(i);
                weight += chunks[i].weight;
            }
            _ => {
                out.push(vec![i]);
                weight = chunks[i].weight;
            }
        }
    }
    out
}

/// What a converged build produced.
struct Built {
    /// The runner executable.
    runner: PathBuf,
    /// Chunk index -> worker executable, for every chunk with a live module.
    workers: BTreeMap<usize, PathBuf>,
}

/// Build the dirty chunks in waves, removing the modules rustc blames from
/// their chunk's root between passes, then build the runner. Returns `None`
/// if no module survived.
#[allow(clippy::too_many_arguments)]
fn converge(
    crate_dir: &Path,
    target_dir: &Path,
    bin: &str,
    chunks: &[Chunk],
    chunk_of: &BTreeMap<&str, usize>,
    limits: Limits,
    alive: &mut BTreeSet<String>,
    dirty: &mut BTreeSet<usize>,
    failures: &mut BTreeMap<String, String>,
) -> Result<Option<Built>> {
    let src = crate_dir.join("src");
    let mut workers: BTreeMap<usize, PathBuf> = BTreeMap::new();
    let mut last_diag = String::new();
    for _ in 0..MAX_PASSES {
        for &i in dirty.iter() {
            write_chunk_root(&src, i, &chunks[i], alive)?;
            workers.remove(&i);
        }

        let mut module_errors: BTreeMap<String, String> = BTreeMap::new();
        let mut unattributed: Vec<String> = Vec::new();
        for wave in waves(chunks, dirty, limits) {
            let mut args = vec!["build".to_string(), "--keep-going".to_string()];
            for &i in &wave {
                args.push("-p".to_string());
                args.push(Chunk::package(bin, i));
            }
            let pass = cargo_pass(crate_dir, target_dir, &args, alive)?;
            if pass.module_errors.is_empty() && pass.unattributed.is_empty() && !pass.success {
                anyhow::bail!(
                    "cargo {} failed with no error diagnostics (status {}):\n{}",
                    args.join(" "),
                    pass.status,
                    tail(&pass.stderr, 4000)
                );
            }
            for i in wave {
                match pass.executables.get(&Chunk::package(bin, i)) {
                    Some(exe) => {
                        workers.insert(i, exe.clone());
                    }
                    // A chunk that built nothing and lost no module failed
                    // for a reason of its own (the linker, a dependency).
                    None if !chunks[i].keys.iter().any(|k| pass.module_errors.contains_key(k)) => {
                        anyhow::bail!(
                            "cargo {} built no worker for {} and blamed none of its modules:\n{}\n{}",
                            args.join(" "),
                            Chunk::package(bin, i),
                            pass.unattributed.join("\n"),
                            tail(&pass.stderr, 4000)
                        );
                    }
                    None => {}
                }
            }
            module_errors.extend(pass.module_errors);
            unattributed.extend(pass.unattributed);
        }

        if module_errors.is_empty() {
            if !unattributed.is_empty() {
                // Nothing to drop, so this is our bug (bad main.rs, bad
                // Cargo.toml) rather than a bad schema.
                anyhow::bail!(
                    "cargo build reported errors that don't belong to any module:\n{}",
                    unattributed.join("\n")
                );
            }
            if alive.is_empty() {
                return Ok(None);
            }
            // The runner depends on no chunk; its build fails only on our
            // own bug.
            let args: Vec<String> =
                ["build", "-p", RUNNER_PACKAGE, "--bin", bin].iter().map(|s| s.to_string()).collect();
            let pass = cargo_pass(crate_dir, target_dir, &args, alive)?;
            anyhow::ensure!(
                pass.success,
                "cargo {} failed (status {}):\n{}",
                args.join(" "),
                pass.status,
                tail(&pass.stderr, 4000)
            );
            let runner = pass.executables.get(bin).cloned().context("cargo build reported no runner executable")?;
            workers.retain(|i, _| chunks[*i].keys.iter().any(|k| alive.contains(k)));
            for (i, chunk) in chunks.iter().enumerate() {
                anyhow::ensure!(
                    workers.contains_key(&i) || !chunk.keys.iter().any(|k| alive.contains(k)),
                    "cargo build reported no worker executable for {}",
                    Chunk::package(bin, i)
                );
            }
            return Ok(Some(Built { runner, workers }));
        }

        // Keep one diagnostic from the most recent pass: if we run out of
        // passes, that bail is otherwise undebuggable.
        if let Some((key, text)) = module_errors.first_key_value() {
            last_diag = format!("{key}: {}", first_lines(text, 10));
        }
        dirty.clear();
        for (key, text) in module_errors {
            alive.remove(&key);
            dirty.insert(chunk_of[key.as_str()]);
            failures.entry(key).or_insert(text);
        }
        if alive.is_empty() {
            // Nothing left to compile; the caller skips the run.
            return Ok(None);
        }
    }
    anyhow::bail!(
        "cargo build still failing after {MAX_PASSES} passes ({} modules left); last diagnostic:\n{}",
        alive.len(),
        last_diag
    )
}

struct Pass {
    /// Module key -> rendered diagnostics.
    module_errors: BTreeMap<String, String>,
    /// Rendered errors we couldn't blame on a module.
    unattributed: Vec<String>,
    success: bool,
    status: String,
    stderr: String,
    /// Target name -> executable, for every binary built or found fresh.
    executables: BTreeMap<String, PathBuf>,
}

fn cargo_pass(
    crate_dir: &Path,
    target_dir: &Path,
    args: &[String],
    keys: &BTreeSet<String>,
) -> Result<Pass> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.current_dir(crate_dir)
        .args(args)
        .arg("--message-format=json")
        .env("CARGO_TARGET_DIR", target_dir)
        // Our caller may be running under `cargo test`; don't inherit its
        // flags (`-D warnings` in particular) into generated code.
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_BUILD_RUSTFLAGS")
        .env_remove("CARGO_PRIMARY_PACKAGE")
        .env_remove("CARGO_TARGET_DIR_OVERRIDE");
    let out = cmd
        .output()
        .with_context(|| format!("running cargo {} in {}", args.join(" "), crate_dir.display()))?;

    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();

    let mut module_errors: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut unattributed: Vec<String> = Vec::new();
    let mut executables = BTreeMap::new();

    for line in stdout.lines() {
        let line = line.trim();
        if !line.starts_with('{') {
            continue;
        }
        let msg: serde_json::Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        match msg.get("reason").and_then(|r| r.as_str()) {
            Some("compiler-message") => {
                let message = &msg["message"];
                if message.get("level").and_then(|l| l.as_str()) != Some("error") {
                    continue;
                }
                let rendered = message
                    .get("rendered")
                    .and_then(|r| r.as_str())
                    .unwrap_or_else(|| message.get("message").and_then(|m| m.as_str()).unwrap_or("<no rendered error>"))
                    .trim_end()
                    .to_string();
                match attribute(message, keys) {
                    Some(key) => {
                        // rustc drops a repeated diagnostic only when it is
                        // identical, help included, so two that differ only
                        // in what `isolate` removes come through. Keep one.
                        let isolated = isolate(&rendered, &key, keys);
                        let diags = module_errors.entry(key).or_default();
                        if !diags.contains(&isolated) {
                            diags.push(isolated);
                        }
                    }
                    // rustc's trailing "aborting due to N previous errors"
                    // and friends carry no spans and no information; don't
                    // mistake them for harness bugs.
                    None if is_summary_error(message) => {}
                    None => unattributed.push(rendered),
                }
            }
            Some("compiler-artifact") => {
                let name = msg["target"]["name"].as_str();
                if let (Some(name), Some(exe)) = (name, msg.get("executable").and_then(|e| e.as_str())) {
                    executables.insert(name.to_string(), PathBuf::from(exe));
                }
            }
            _ => {}
        }
    }

    let module_errors = module_errors
        .into_iter()
        .map(|(k, diags)| {
            let joined = diags.iter().take(MAX_DIAGS_PER_MODULE).cloned().collect::<Vec<_>>().join("\n");
            (k, truncate(&joined, MAX_DIAG_LEN))
        })
        .collect();

    Ok(Pass {
        module_errors,
        unattributed,
        success: out.status.success(),
        status: out.status.to_string(),
        stderr,
        executables,
    })
}

/// Blame a diagnostic on a module: the first file name it mentions that is
/// one of our module files. Primary spans first, then secondary spans, then
/// child diagnostics, following macro expansions.
fn attribute(message: &serde_json::Value, keys: &BTreeSet<String>) -> Option<String> {
    let mut files = Vec::new();
    collect_files(message, &mut files);
    files.iter().find_map(|f| key_for_file(f, keys))
}

fn collect_files(message: &serde_json::Value, out: &mut Vec<String>) {
    let spans = message.get("spans").and_then(|s| s.as_array());
    if let Some(spans) = spans {
        for primary in [true, false] {
            for span in spans {
                if span.get("is_primary").and_then(|p| p.as_bool()).unwrap_or(false) == primary {
                    collect_span_files(span, out);
                }
            }
        }
    }
    if let Some(children) = message.get("children").and_then(|c| c.as_array()) {
        for child in children {
            collect_files(child, out);
        }
    }
}

fn collect_span_files(span: &serde_json::Value, out: &mut Vec<String>) {
    if let Some(file) = span.get("file_name").and_then(|f| f.as_str()) {
        out.push(file.to_string());
    }
    if let Some(expansion) = span.get("expansion") {
        for field in ["span", "def_site_span"] {
            if let Some(inner) = expansion.get(field).filter(|v| v.is_object()) {
                collect_span_files(inner, out);
            }
        }
    }
}

/// `src/g_abc.rs` (or a longer path ending in it) -> `g_abc`, but only for
/// a `g_abc` we actually wrote: diagnostics routinely point at std and at
/// dependency sources, which also live under some `src/`.
fn key_for_file(file: &str, keys: &BTreeSet<String>) -> Option<String> {
    let path = Path::new(file);
    if path.extension()?.to_str()? != "rs" {
        return None;
    }
    let stem = path.file_stem()?.to_str()?;
    if !keys.contains(stem) {
        return None;
    }
    if path.parent()?.file_name()?.to_str()? != "src" {
        return None;
    }
    Some(stem.to_string())
}

/// rustc's span-less wrap-up errors ("aborting due to 3 previous errors",
/// "could not compile ...").
fn is_summary_error(message: &serde_json::Value) -> bool {
    let text = message.get("message").and_then(|m| m.as_str()).unwrap_or("");
    message.get("code").map(|c| c.is_null()).unwrap_or(true)
        && (text.starts_with("aborting due to")
            || text.starts_with("could not compile")
            || text.starts_with("For more information"))
}

/// Remove what a rendered diagnostic says about the modules that share its
/// crate, so that a module's diagnostic is the same whichever chunk holds
/// it:
///
/// - help and note sections that name another module, such as "consider
///   importing" suggestions (`use crate::g_other::Foo;`) and enum variant
///   suggestions;
/// - "consider importing" sections that end in "and N other candidates",
///   which may count other modules' items;
/// - lists of "the following other types implement trait", which end in a
///   count of every implementing type in scope, the crate's included;
/// - the notes naming the file a long type name was written to, which is
///   named for the crate;
/// - "you might be missing a type parameter", which rustc offers for an
///   unresolved name only when no module has an item to import.
///
/// rustc also qualifies a type with its module (`g_abc::Root`) only when
/// another module of the crate has an item of the same name, so the module's
/// own prefix is removed.
fn isolate(rendered: &str, key: &str, keys: &BTreeSet<String>) -> String {
    let lines: Vec<&str> = rendered.lines().collect();
    let mut out: Vec<&str> = Vec::new();
    let mut dropped_last = false;
    let mut start = 0;
    while start < lines.len() {
        let end = (start + 1..lines.len()).find(|&i| starts_section(lines[i])).unwrap_or(lines.len());
        let section = &lines[start..end];
        // The first section is the error itself.
        dropped_last = start > 0 && depends_on_batch(section, key, keys);
        if !dropped_last {
            out.extend_from_slice(section);
        }
        start = end;
    }
    // rustc separates sections with an empty gutter line, which is left
    // trailing when the last section is dropped.
    if dropped_last {
        while out.last().is_some_and(|l| l.trim() == "|") {
            out.pop();
        }
    }
    strip_module_prefix(&out.join("\n"), key)
}

/// A child diagnostic: `help:` or `note:` at the left margin when it has a
/// source snippet, or after `=` in the gutter when it doesn't.
fn starts_section(line: &str) -> bool {
    line.starts_with("help:")
        || line.starts_with("note:")
        || line.trim_start().starts_with("= help:")
        || line.trim_start().starts_with("= note:")
}

fn depends_on_batch(section: &[&str], key: &str, keys: &BTreeSet<String>) -> bool {
    let first = section[0].trim_start();
    if first.starts_with("= help: the following other types implement trait")
        || first.starts_with("help: you might be missing a type parameter")
        || first.contains("the full name for the type has been written to")
        || first.contains("consider using `--verbose` to print the full type name")
    {
        return true;
    }
    if first.starts_with("help: consider importing") && section.iter().any(|l| l.contains("other candidates")) {
        return true;
    }
    section.iter().any(|line| {
        line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|word| word != key && keys.contains(word))
    })
}

/// `g_abc::Root` -> `Root` for the module's own key, except in a path that
/// starts before it (`crate::g_abc::Root`).
fn strip_module_prefix(text: &str, key: &str) -> String {
    let prefix = format!("{key}::");
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find(&prefix) {
        let before = rest[..i].chars().next_back();
        out.push_str(&rest[..i]);
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':') {
            out.push_str(&prefix);
        }
        rest = &rest[i + prefix.len()..];
    }
    out.push_str(rest);
    out
}

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with(|c: char| c.is_ascii_digit())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A binary name unique to this batch directory, so concurrent batches
/// sharing a target dir don't uplift over each other's executable.
/// A bin name unique to this crate directory. Every batch shares one
/// `CARGO_TARGET_DIR`, and cargo uplifts each bin to `<target>/debug/<name>`
/// and skips the uplift when it thinks the unit is fresh, so two batches
/// with the same bin name would end up running each other's binary. The
/// name is derived from the absolute path so it's stable across runs and
/// distinct across generators.
fn bin_name(crate_dir: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let abs = std::path::absolute(crate_dir).unwrap_or_else(|_| crate_dir.to_path_buf());
    // DefaultHasher::new() uses fixed keys, so this is deterministic.
    let mut h = std::collections::hash_map::DefaultHasher::new();
    abs.hash(&mut h);
    let tag: String = crate_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("runner_{tag}_{:016x}", h.finish())
}

fn first_lines(s: &str, n: usize) -> String {
    let mut out: String = s.lines().take(n).collect::<Vec<_>>().join("\n");
    if s.lines().count() > n {
        out.push_str("\n...");
    }
    out
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n... (truncated)", &s[..end])
}

fn tail(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut start = s.len() - max;
    while start < s.len() && !s.is_char_boundary(start) {
        start += 1;
    }
    format!("... (truncated)\n{}", &s[start..])
}

/// A chunk's crate root: the worker, with a module and a dispatch table
/// entry per live module.
fn write_chunk_root(src: &Path, index: usize, chunk: &Chunk, alive: &BTreeSet<String>) -> Result<()> {
    let live: Vec<&String> = chunk.keys.iter().filter(|k| alive.contains(*k)).collect();
    let mut s = String::from(WORKER_PRELUDE);
    s.push_str("mod crashguard {\n");
    s.push_str(CRASHGUARD);
    s.push_str("}\n\n");
    for key in &live {
        s.push_str(&format!("mod {key};\n"));
    }
    s.push_str("\nstatic MODULES: &[(&str, Check)] = &[\n");
    for key in &live {
        s.push_str(&format!("    (\"{key}\", {key}::{CHECK_FN}),\n"));
    }
    s.push_str("];\n");
    s.push_str(WORKER_BODY);
    write_if_changed(&src.join(Chunk::root(index)), &s)
}

/// Copy `from` to `to`, creating the directory. The old file is removed
/// first: rewriting an executable in place fails on Linux while it runs
/// (ETXTBSY) and gets it killed at its next launch on macOS (the kernel
/// caches its code signature by inode).
fn copy_file(from: &Path, to: &Path) -> Result<()> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    match std::fs::remove_file(to) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(e).with_context(|| format!("removing {}", to.display()));
        }
        _ => {}
    }
    std::fs::copy(from, to).with_context(|| format!("copying {} to {}", from.display(), to.display()))?;
    Ok(())
}

/// Write `contents` unless the file already holds exactly that. Cargo
/// decides freshness by modification time, so an unchanged file keeps its
/// chunk fresh.
fn write_if_changed(path: &Path, contents: &str) -> Result<()> {
    if std::fs::read(path).is_ok_and(|old| old == contents.as_bytes()) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    std::fs::write(path, contents).with_context(|| format!("writing {}", path.display()))
}

/// Remove every entry of `dir` whose name is not in `wanted`.
fn remove_unwanted(dir: &Path, wanted: &BTreeSet<String>) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries {
        let entry = entry?;
        if wanted.contains(entry.file_name().to_string_lossy().as_ref()) {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        }
        .with_context(|| format!("removing {}", path.display()))?;
    }
    Ok(())
}

/// The batch workspace's manifest: the runner and every chunk are members,
/// and profiles can only be set here.
const WORKSPACE_TOML: &str = r#"# Keep this workspace out of any enclosing one.
[workspace]
resolver = "2"
members = ["runner", "chunks/*"]

[profile.dev]
opt-level = 0
debug = false
# With debug = false cargo would default to strip = "debuginfo", which makes
# rustc shell out to rust-objcopy; that's wasted work here and, on a
# toolchain whose llvm-tools are broken, a crash dialog per build.
strip = "none"
incremental = false

[profile.dev.package."*"]
opt-level = 0
debug = false
"#;

/// The dependencies every member declares. `extra_deps` is the generator's
/// `batch-deps.toml` (lines for the `[dependencies]` table), so each
/// generator declares what its own output needs.
fn dependencies(extra_deps: &str) -> String {
    format!(
        r#"[dependencies]
serde = {{ version = "1", features = ["derive"] }}
serde_json = {{ version = "1", features = ["float_roundtrip"] }}
regress = "0.12"
chrono = {{ version = "0.4", features = ["serde"] }}
uuid = {{ version = "1", features = ["serde"] }}
{extra_deps}
"#
    )
}

/// Generated code is noisy by construction; none of it is our problem.
const LINTS: &str = r#"
[lints.rust]
warnings = "allow"
"#;

fn chunk_toml(bin: &str, index: usize, src: &Path, extra_deps: &str) -> String {
    format!(
        r#"[package]
name = "{}"
version = "0.0.0"
edition = "2021"
publish = false

[[bin]]
name = "{}"
path = {}

{}{LINTS}"#,
        Chunk::package(bin, index),
        Chunk::package(bin, index),
        toml_string(&src.join(Chunk::root(index))),
        dependencies(extra_deps)
    )
}

/// A path as a TOML basic string.
fn toml_string(path: &Path) -> String {
    serde_json::to_string(&path.to_string_lossy()).expect("a string serializes")
}

/// The runner reads the case data as raw JSON text and hands it on
/// unparsed, so it needs nothing the chunks' features could change.
fn runner_toml(bin: &str) -> String {
    format!(
        r#"[package]
name = "{RUNNER_PACKAGE}"
version = "0.0.0"
edition = "2021"
publish = false

[[bin]]
name = "{bin}"
path = "../src/main.rs"

[dependencies]
serde = {{ version = "1", features = ["derive"] }}
serde_json = {{ version = "1", features = ["raw_value"] }}
"#
    )
}

const WORKER_PRELUDE: &str = r#"#![allow(warnings)]
//! Generated by rust-batch: one chunk's worker. The batch's runner sends a
//! case per line on stdin, `{"i": <index>, "key": <key>, "data": <data>}`,
//! and the worker answers each with the runner protocol's case line.

type Check = fn(::serde_json::Value) -> ::std::result::Result<(), ::std::string::String>;

"#;

const WORKER_BODY: &str = r#"
static PANIC_MESSAGE: ::std::sync::Mutex<Option<String>> = ::std::sync::Mutex::new(None);

mod watchdog {
    unsafe extern "C" {
        fn getppid() -> i32;
        fn _exit(code: i32) -> !;
    }

    /// Exit once the runner is gone. A worker stuck in a case doesn't read
    /// stdin, so it would outlive a runner the harness killed for timing
    /// out, holding the harness's stderr pipe open.
    pub fn install() {
        let parent = unsafe { getppid() };
        ::std::thread::spawn(move || loop {
            ::std::thread::sleep(::std::time::Duration::from_millis(200));
            if unsafe { getppid() } != parent {
                unsafe { _exit(1) }
            }
        });
    }
}

fn main() {
    crashguard::install();
    watchdog::install();

    // Capture panic messages instead of letting the default hook write to
    // stderr; the harness only reads stdout.
    ::std::panic::set_hook(Box::new(|info| {
        let payload = info
            .payload()
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| info.payload().downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_else(|| "non-string panic payload".to_string());
        let location = info
            .location()
            .map(|l| format!(" at {}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let message = format!("{payload}{location}");
        *PANIC_MESSAGE.lock().unwrap_or_else(|e| e.into_inner()) = Some(message);
    }));

    use ::std::io::{BufRead, Write};
    let stdout = ::std::io::stdout();
    println!("{}", ::serde_json::json!({ "ready": 0 }));
    for line in ::std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let request: ::serde_json::Value = ::serde_json::from_str(&line).expect("parse request");
        let i = request["i"].clone();
        let key = request["key"].as_str().unwrap_or("").to_string();
        let data = request["data"].clone();
        let outcome = match MODULES.iter().find(|(k, _)| *k == key) {
            Some((_, check)) => run_one(*check, data),
            None => ::serde_json::json!({ "panic": "module not compiled" }),
        };
        // The absolute case index goes on the wire so that stray output
        // (anything a generated deserializer prints) can't shift the
        // harness's cursor.
        let line = ::serde_json::json!({ "case": { "i": i, "r": outcome } });
        let mut lock = stdout.lock();
        let _ = writeln!(lock, "{}", ::serde_json::to_string(&line).unwrap());
        let _ = lock.flush();
    }
}

/// Run one check on a fresh thread with a big stack (typify's generated
/// deserializers can recurse deeply). A genuine stack overflow still
/// aborts the process; the harness restarts us past the offending case.
fn run_one(check: Check, data: ::serde_json::Value) -> ::serde_json::Value {
    *PANIC_MESSAGE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let joined = ::std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(move || check(data))))
        .expect("spawn check thread")
        .join();
    match joined {
        Ok(Ok(Ok(()))) => ::serde_json::json!("accept"),
        Ok(Ok(Err(e))) => ::serde_json::json!({ "reject": e }),
        Ok(Err(_)) | Err(_) => {
            let message = PANIC_MESSAGE
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
                .unwrap_or_else(|| "unknown panic".to_string());
            ::serde_json::json!({ "panic": message })
        }
    }
}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::process::Stdio;

    /// A module body plus the check function a generator would append.
    fn module(code: &str, root: &str) -> String {
        format!(
            "{code}\npub fn {CHECK_FN}(v: ::serde_json::Value) -> ::std::result::Result<(), ::std::string::String> {{\n\
             \x20   ::serde_json::from_value::<{root}>(v).map(|_| ()).map_err(|e| e.to_string())\n}}\n"
        )
    }

    fn mk(key: &str, code: &str, root: &str) -> BatchInput {
        BatchInput { key: key.to_string(), source: module(code, root) }
    }

    fn inputs() -> Vec<BatchInput> {
        vec![
            mk("g_ok", "#[derive(::serde::Deserialize)]\npub struct Root {\n    pub a: i64,\n}\n", "Root"),
            mk("g_bad", "pub struct Root {\n    pub a: NoSuchType,\n}\n", "Root"),
            mk("g_builtin", "", "i64"),
            mk(
                "g_panic",
                "pub struct Root;\n\
                 impl<'de> ::serde::Deserialize<'de> for Root {\n\
                 fn deserialize<D: ::serde::Deserializer<'de>>(_: D) -> ::std::result::Result<Self, D::Error> { panic!(\"boom\") }\n\
                 }\n",
                "Root",
            ),
            mk(
                "g_abort",
                "pub struct Root;\n\
                 impl<'de> ::serde::Deserialize<'de> for Root {\n\
                 fn deserialize<D: ::serde::Deserializer<'de>>(_: D) -> ::std::result::Result<Self, D::Error> { ::std::process::abort() }\n\
                 }\n",
                "Root",
            ),
        ]
    }

    /// Drive the runner once from `start`, returning its parsed stdout
    /// lines and whether it exited cleanly.
    fn run_from(runner: &[PathBuf], cases: &Path, start: usize) -> (Vec<serde_json::Value>, bool) {
        let mut child = Command::new(&runner[0])
            .args(&runner[1..])
            .arg(cases)
            .arg(start.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn runner");
        let lines: Vec<serde_json::Value> = std::io::BufReader::new(child.stdout.take().unwrap())
            .lines()
            .map(|l| serde_json::from_str(&l.unwrap()).expect("runner line is JSON"))
            .collect();
        let ok = child.wait().unwrap().success();
        (lines, ok)
    }

    #[test]
    fn batch_compile_and_run() {
        let dir = std::env::temp_dir().join(format!("rust-batch-test-{}", std::process::id()));
        let crate_dir = dir.join("batch");
        let target_dir = dir.join("target");
        let mut inputs = inputs();
        // A content-derived key can repeat when two suite groups are
        // identical; that must collapse rather than break the batch.
        inputs.push(inputs[0].clone());
        let batch = compile_batch(&crate_dir, &target_dir, &inputs, "").expect("compile batch");

        assert_eq!(batch.outcomes.len(), 5);
        assert_eq!(batch.outcomes.get("g_ok"), Some(&CompileOutcome::Ok));
        assert_eq!(batch.outcomes.get("g_builtin"), Some(&CompileOutcome::Ok));
        assert_eq!(batch.outcomes.get("g_panic"), Some(&CompileOutcome::Ok));
        assert_eq!(batch.outcomes.get("g_abort"), Some(&CompileOutcome::Ok));
        match batch.outcomes.get("g_bad") {
            Some(CompileOutcome::Fail(text)) => {
                assert!(text.contains("NoSuchType"), "unexpected diagnostic: {text}");
            }
            other => panic!("expected g_bad to fail to compile, got {other:?}"),
        }
        let runner_bin = batch.runner.clone();
        assert!(runner_bin[0].exists(), "{} does not exist", runner_bin[0].display());

        let case = |key: &str, data: serde_json::Value| serde_json::json!({ "key": key, "data": data });
        let cases = vec![
            case("g_ok", serde_json::json!({ "a": 1 })),
            case("g_ok", serde_json::json!("x")),
            case("g_builtin", serde_json::json!(5)),
            case("g_panic", serde_json::json!(null)),
            case("g_abort", serde_json::json!(null)),
            case("g_ok", serde_json::json!({ "a": 2 })),
        ];
        let cases_path = dir.join("cases.json");
        std::fs::write(&cases_path, serde_json::to_vec(&cases).unwrap()).unwrap();

        // First run: ready, four outcomes, then the abort kills the process
        // (the crash guard turns that into a plain non-zero exit).
        let (lines, ok) = run_from(&runner_bin, &cases_path, 0);
        assert!(!ok, "the abort case should have killed the runner");
        assert_eq!(lines[0], serde_json::json!({ "ready": 0 }));
        let outcome = |i: usize| lines[i + 1]["case"]["r"].clone();
        assert_eq!(lines[1]["case"]["i"], 0);
        assert_eq!(outcome(0), serde_json::json!("accept"));
        assert!(outcome(1).get("reject").is_some(), "{:?}", outcome(1));
        assert_eq!(outcome(2), serde_json::json!("accept"));
        assert!(outcome(3)["panic"].as_str().unwrap().contains("boom"), "{:?}", outcome(3));
        assert_eq!(lines.len(), 5, "no outcome should be printed for the aborting case");

        // Restart after the dead case: the following case still gets a real answer.
        let (lines, ok) = run_from(&runner_bin, &cases_path, 5);
        assert!(ok);
        assert_eq!(lines[0], serde_json::json!({ "ready": 5 }));
        assert_eq!(lines[1]["case"]["i"], 5);
        assert_eq!(lines[1]["case"]["r"], serde_json::json!("accept"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Breakage from three different compiler phases at once: a parse
    /// error, a name-resolution error, and a type error. Each has to be
    /// blamed on its own module and the healthy one has to survive.
    /// (Today's rustc recovers from the parse error and reports all three
    /// in one pass; if it ever stops at a phase boundary instead, the
    /// convergence loop has to pick up the rest on later passes.)
    #[test]
    fn errors_from_different_phases_converge() {
        let dir = std::env::temp_dir().join(format!("rust-batch-phases-{}", std::process::id()));
        let crate_dir = dir.join("batch");
        let target_dir = dir.join("target");
        let mk = |key: &str, code: &str| mk(key, code, "Root");
        let inputs = vec![
            mk("g_ok", "#[derive(::serde::Deserialize)]\npub struct Root {\n    pub a: i64,\n}\n"),
            mk("g_parse", "pub struct Root { pub a: ,,, }\n"),
            mk("g_resolve", "pub struct Root {\n    pub a: NoSuchType,\n}\n"),
            mk(
                "g_typeck",
                "#[derive(::serde::Deserialize)]\npub struct Root {\n    pub a: i64,\n}\n\
                 pub fn oops() -> i64 {\n    \"not an integer\"\n}\n",
            ),
        ];
        let batch = compile_batch(&crate_dir, &target_dir, &inputs, "").expect("compile batch");
        assert_eq!(batch.outcomes.get("g_ok"), Some(&CompileOutcome::Ok));
        for key in ["g_parse", "g_resolve", "g_typeck"] {
            match batch.outcomes.get(key) {
                Some(CompileOutcome::Fail(text)) => {
                    assert!(!text.is_empty(), "{key} failed with no diagnostic")
                }
                other => panic!("expected {key} to fail to compile, got {other:?}"),
            }
        }
        assert!(batch.runner[0].exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// One module per chunk and one chunk for all must agree on every
    /// outcome, diagnostics included, and the runner must reach modules in
    /// every chunk.
    #[test]
    fn chunking_does_not_change_outcomes() {
        let dir = std::env::temp_dir().join(format!("rust-batch-chunks-{}", std::process::id()));
        let target_dir = dir.join("target");
        let inputs = vec![
            mk("g_ok", "#[derive(::serde::Deserialize)]\npub struct Root {\n    pub a: i64,\n}\n", "Root"),
            mk("g_foo", "#[derive(::serde::Deserialize)]\npub struct Foo {\n    pub b: i64,\n}\n", "Foo"),
            mk(
                "g_uses_foo",
                "#[derive(::serde::Deserialize)]\npub struct Root {\n    pub foo: Option<Foo>,\n}\n",
                "Root",
            ),
            mk("g_builtin", "", "i64"),
            // Output without a newline runs into the worker's case line.
            mk(
                "g_noisy",
                "pub struct Root;\n\
                 impl<'de> ::serde::Deserialize<'de> for Root {\n\
                 fn deserialize<D: ::serde::Deserializer<'de>>(_: D) -> ::std::result::Result<Self, D::Error> { print!(\"noise\"); Ok(Root) }\n\
                 }\n",
                "Root",
            ),
        ];
        let one = compile_batch_with(
            &dir.join("one"),
            &target_dir,
            &inputs,
            "",
            Limits { chunk_weight: 1000, chunks_per_wave: 4 },
        )
        .expect("compile one chunk");
        let many = compile_batch_with(
            &dir.join("many"),
            &target_dir,
            &inputs,
            "",
            Limits { chunk_weight: 1, chunks_per_wave: 2 },
        )
        .expect("compile many chunks");
        assert_eq!(one.outcomes, many.outcomes);
        match &many.outcomes["g_uses_foo"] {
            CompileOutcome::Fail(text) => {
                assert!(text.contains("--> src/g_uses_foo.rs"), "unexpected diagnostic: {text}");
                assert!(!text.contains("g_foo"), "diagnostic names a batch-mate: {text}");
            }
            other => panic!("expected g_uses_foo to fail to compile, got {other:?}"),
        }

        let case = |key: &str, data: serde_json::Value| serde_json::json!({ "key": key, "data": data });
        let cases = vec![
            case("g_ok", serde_json::json!({ "a": 1 })),
            case("g_foo", serde_json::json!({ "b": 2 })),
            case("g_builtin", serde_json::json!("x")),
            case("g_noisy", serde_json::json!(null)),
        ];
        let cases_path = dir.join("cases.json");
        std::fs::write(&cases_path, serde_json::to_vec(&cases).unwrap()).unwrap();
        let (lines, ok) = run_from(&many.runner, &cases_path, 0);
        assert!(ok);
        assert_eq!(lines[1]["case"]["r"], serde_json::json!("accept"));
        assert_eq!(lines[2]["case"]["r"], serde_json::json!("accept"));
        assert!(lines[3]["case"]["r"].get("reject").is_some(), "{:?}", lines[3]);
        assert_eq!(lines[4]["case"], serde_json::json!({ "i": 3, "r": "accept" }));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Two batches sharing a target dir each build their own chunks, though
    /// their chunks sit at the same path relative to each workspace.
    #[test]
    fn batches_do_not_share_chunks() {
        let dir = std::env::temp_dir().join(format!("rust-batch-shared-{}", std::process::id()));
        let target_dir = dir.join("target");
        let first = vec![mk("g_first", "", "i64")];
        let second = vec![mk("g_second", "", "bool")];
        let a = compile_batch(&dir.join("a"), &target_dir, &first, "").expect("compile first batch");
        assert_eq!(a.outcomes["g_first"], CompileOutcome::Ok);
        let b = compile_batch(&dir.join("b"), &target_dir, &second, "").expect("compile second batch");
        assert_eq!(b.outcomes["g_second"], CompileOutcome::Ok);

        let cases = vec![serde_json::json!({ "key": "g_second", "data": true })];
        let cases_path = dir.join("cases.json");
        std::fs::write(&cases_path, serde_json::to_vec(&cases).unwrap()).unwrap();
        let (lines, ok) = run_from(&b.runner, &cases_path, 0);
        assert!(ok);
        assert_eq!(lines[1]["case"]["r"], serde_json::json!("accept"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn plan_and_waves() {
        let derives = |n: usize| "#[derive(Debug)]\n".repeat(n);
        let sources = [derives(2), derives(2), derives(9), derives(0), derives(1)];
        let modules: BTreeMap<&str, &str> =
            ["g_a", "g_b", "g_c", "g_d", "g_e"].into_iter().zip(sources.iter().map(String::as_str)).collect();
        let chunks = plan_chunks(&modules, 6);
        let keys: Vec<Vec<&str>> = chunks.iter().map(|c| c.keys.iter().map(String::as_str).collect()).collect();
        assert_eq!(keys, vec![vec!["g_a", "g_b"], vec!["g_c"], vec!["g_d", "g_e"]]);
        assert_eq!(chunks.iter().map(|c| c.weight).collect::<Vec<_>>(), vec![6, 10, 3]);

        let all: BTreeSet<usize> = (0..chunks.len()).collect();
        let limits = Limits { chunk_weight: 6, chunks_per_wave: 2 };
        assert_eq!(waves(&chunks, &all, limits), vec![vec![0], vec![1], vec![2]]);
        let limits = Limits { chunk_weight: 6, chunks_per_wave: 3 };
        assert_eq!(waves(&chunks, &all, limits), vec![vec![0, 1], vec![2]]);
    }

    #[test]
    fn isolate_drops_batch_mates() {
        let keys: BTreeSet<String> = ["g_own", "g_other"].into_iter().map(String::from).collect();
        let rendered = "\
error[E0425]: cannot find type `Foo` in this scope
 --> src/g_own.rs:9:21
  |
9 |     pub foo: Option<Foo>,
  |                     ^^^ not found in this scope
  |
help: consider importing one of these items
  |
3 + use crate::g_other::Foo;
  |
3 + use std::fmt::Foo;
  |";
        assert_eq!(
            isolate(rendered, "g_own", &keys),
            "\
error[E0425]: cannot find type `Foo` in this scope
 --> src/g_own.rs:9:21
  |
9 |     pub foo: Option<Foo>,
  |                     ^^^ not found in this scope"
        );

        let rendered = "\
error[E0277]: the trait bound `g_own::RootClass: serde::Serialize` is not satisfied
  --> src/g_own.rs:3:24
   |
 3 | #[derive(Serialize)]
   |          ^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `Serialize` is not implemented for `g_own::RootClass`
  --> src/g_own.rs:21:1
   |
21 | pub struct RootClass {
   | ^^^^^^^^^^^^^^^^^^^^
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `g_own::RootClass` type
   = help: the following other types implement trait `Serialize`:
             &'a T
             ()
           and 16231 others
   = note: the full name for the type has been written to '/x/y.long-type-1.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `Serialize`
help: consider importing this struct
  |
1 + use std::fmt::Foo;
  |";
        assert_eq!(
            isolate(rendered, "g_own", &keys),
            "\
error[E0277]: the trait bound `RootClass: serde::Serialize` is not satisfied
  --> src/g_own.rs:3:24
   |
 3 | #[derive(Serialize)]
   |          ^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `Serialize` is not implemented for `RootClass`
  --> src/g_own.rs:21:1
   |
21 | pub struct RootClass {
   | ^^^^^^^^^^^^^^^^^^^^
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `RootClass` type
   = note: this error originates in the derive macro `Serialize`
help: consider importing this struct
  |
1 + use std::fmt::Foo;
  |"
        );
    }

    #[test]
    fn file_attribution() {
        let keys: BTreeSet<String> = ["g_abc".to_string()].into_iter().collect();
        assert_eq!(key_for_file("src/g_abc.rs", &keys).as_deref(), Some("g_abc"));
        assert_eq!(key_for_file("/tmp/x/batch/src/g_abc.rs", &keys).as_deref(), Some("g_abc"));
        assert_eq!(key_for_file("src/main.rs", &keys), None);
        assert_eq!(key_for_file("g_abc.rs", &keys), None);
        assert_eq!(key_for_file("src/g_abc.json", &keys), None);
        assert_eq!(key_for_file("/rustc/deadbeef/library/core/src/option.rs", &keys), None);
        assert_eq!(key_for_file("src/g_other.rs", &keys), None);
    }

    #[test]
    fn attribution_prefers_primary_span() {
        let keys: BTreeSet<String> = ["g_a".to_string(), "g_b".to_string()].into_iter().collect();
        let message = serde_json::json!({
            "level": "error",
            "message": "mismatched types",
            "rendered": "error[E0308]: mismatched types",
            "spans": [
                { "file_name": "src/g_a.rs", "is_primary": false },
                { "file_name": "src/g_b.rs", "is_primary": true },
            ],
            "children": [],
        });
        assert_eq!(attribute(&message, &keys).as_deref(), Some("g_b"));

        // Only a macro expansion names a module.
        let message = serde_json::json!({
            "level": "error",
            "message": "the trait bound is not satisfied",
            "rendered": "error[E0277]",
            "spans": [{
                "file_name": "/rustc/x/library/core/src/macros/mod.rs",
                "is_primary": true,
                "expansion": { "span": { "file_name": "src/g_a.rs", "is_primary": true } },
            }],
            "children": [],
        });
        assert_eq!(attribute(&message, &keys).as_deref(), Some("g_a"));

        // Wrap-up errors carry no spans and are not harness bugs.
        let message = serde_json::json!({
            "level": "error",
            "message": "aborting due to 2 previous errors",
            "rendered": "error: aborting due to 2 previous errors",
            "code": null,
            "spans": [],
            "children": [],
        });
        assert_eq!(attribute(&message, &keys), None);
        assert!(is_summary_error(&message));
    }
}
