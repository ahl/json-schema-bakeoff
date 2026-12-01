//! Result records: what gets written to `results/<version>/results.json`.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Outcome of one schema group under one typify version. Exactly one per
/// group. Ordered worst-to-best so that `max` over cases is meaningful.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bucket {
    /// The generator crashed or hung.
    GenerationPanic,
    /// The generator returned an error (including "I can't represent this schema").
    GenerationError,
    /// Generated code didn't compile.
    CompileFail,
    /// A test case panicked (or aborted the process) during deserialize.
    RuntimePanic,
    /// Some case deserialized successfully but was `valid: false`, and
    /// some other case failed to deserialize but was `valid: true`.
    Mixed,
    /// Deserialize succeeded but `valid: false` (typify too loose).
    FalseAccept,
    /// Deserialize failed but `valid: true` (typify too strict).
    FalseReject,
    /// Every case matched.
    Pass,
}

impl Bucket {
    pub const ALL: [Bucket; 8] = [
        Bucket::Pass,
        Bucket::FalseAccept,
        Bucket::FalseReject,
        Bucket::Mixed,
        Bucket::RuntimePanic,
        Bucket::CompileFail,
        Bucket::GenerationError,
        Bucket::GenerationPanic,
    ];

    pub fn glyph(self) -> &'static str {
        match self {
            Bucket::Pass => "✅",
            Bucket::FalseAccept => "🙈",
            Bucket::FalseReject => "🚧",
            Bucket::Mixed => "🤪",
            Bucket::RuntimePanic => "💀",
            Bucket::CompileFail => "🦀",
            Bucket::GenerationError => "❌",
            Bucket::GenerationPanic => "🤯",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Bucket::Pass => "pass",
            Bucket::FalseAccept => "false_accept",
            Bucket::FalseReject => "false_reject",
            Bucket::Mixed => "mixed",
            Bucket::RuntimePanic => "runtime_panic",
            Bucket::CompileFail => "compile_fail",
            Bucket::GenerationError => "generation_error",
            Bucket::GenerationPanic => "generation_panic",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Bucket::Pass => "every case matched",
            Bucket::FalseAccept => "deserialize succeeded but `valid: false` (too loose)",
            Bucket::FalseReject => "deserialize failed but `valid: true` (too strict)",
            Bucket::Mixed => "both false_accept and false_reject cases in one group",
            Bucket::RuntimePanic => "a test case panicked during deserialize",
            Bucket::CompileFail => "generated code doesn't compile",
            Bucket::GenerationError => "the generator returned an error",
            Bucket::GenerationPanic => "the generator crashed or hung",
        }
    }

    /// The key, as markdown, printed at the top of every summary and run.
    pub fn key_markdown() -> String {
        let mut s = String::from("| | bucket | meaning |\n|---|---|---|\n");
        for b in Bucket::ALL {
            s.push_str(&format!("| {} | `{}` | {} |\n", b.glyph(), b.name(), b.describe()));
        }
        s
    }

    /// The key, as plain text, for terminal output.
    pub fn key_text() -> String {
        Bucket::ALL
            .iter()
            .map(|b| format!("{} {:<17} {}", b.glyph(), b.name(), b.describe()))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Per-case outcome, recorded once the group reaches the run step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseOutcome {
    /// deserialize success/failure agreed with `valid`.
    Match,
    FalseAccept,
    FalseReject,
    /// deserialize panicked (or the runner process aborted on this case).
    Panic,
    /// the group never reached the run step.
    NotRun,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseResult {
    pub description: String,
    pub valid: bool,
    pub outcome: CaseOutcome,
    /// The deserialize error (for a rejected case) or the panic text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupResult {
    /// Unique id: `<file>::<group description>`, e.g.
    /// `allOf.json::allOf with base schema`.
    pub id: String,
    /// Dialect the group ran under: `draft4` ... `draft2020-12`, or `v1`.
    pub draft: String,
    /// Path relative to `suite/validation/tests/`, e.g. `allOf.json` or
    /// `optional/bignum.json`; for our own groups, `compound/` plus the path
    /// relative to `compound/tests/`; for SchemaStore, `schemastore/` plus
    /// the schema's file name.
    pub file: String,
    pub tier: Tier,
    pub group: String,
    /// Hash of everything that determined this record (tool identity,
    /// dialect, tier, schema, external schemas, cases, harness revision).
    /// A rerun reuses the record when the hash matches, so the results file
    /// doubles as the cache.
    #[serde(default)]
    pub hash: String,
    /// When this record was computed (RFC 3339, UTC).
    #[serde(default)]
    pub generated_at: String,
    pub bucket: Bucket,
    /// First error message or panic text, for every non-pass bucket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub cases: Vec<CaseResult>,
}

/// Which part of the test corpus a group comes from. Reported
/// separately everywhere: `Standard` is the pass rate a per-tool page leads
/// with, `Optional` and `Compound` have their own columns, and `Upcoming`
/// and `SchemaStore` have their own sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// The official suite, outside the other tiers.
    Standard,
    /// The official suite's `optional/`, and cases tagged
    /// `format-assertion`.
    Optional,
    /// Our own groups under `compound/`.
    Compound,
    /// The official suite's cases for unreleased features, run as `v1`.
    Upcoming,
    /// SchemaStore's schemas, each with its own instance files.
    #[serde(rename = "schemastore")]
    SchemaStore,
}

impl Tier {
    /// The serialized form: `standard`, `optional`, `compound`, `upcoming`,
    /// `schemastore`.
    pub fn name(self) -> &'static str {
        match self {
            Tier::Standard => "standard",
            Tier::Optional => "optional",
            Tier::Compound => "compound",
            Tier::Upcoming => "upcoming",
            Tier::SchemaStore => "schemastore",
        }
    }
}

impl GroupResult {
    /// Derive the group bucket from per-case outcomes (for groups that
    /// reached the run step).
    pub fn bucket_from_cases(cases: &[CaseResult]) -> Bucket {
        let any = |o: CaseOutcome| cases.iter().any(|c| c.outcome == o);
        if any(CaseOutcome::Panic) {
            Bucket::RuntimePanic
        } else {
            match (any(CaseOutcome::FalseAccept), any(CaseOutcome::FalseReject)) {
                (true, true) => Bucket::Mixed,
                (true, false) => Bucket::FalseAccept,
                (false, true) => Bucket::FalseReject,
                (false, false) => Bucket::Pass,
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Results {
    /// Directory name under `results/`, derived from the typify version,
    /// e.g. `typify-0.10.0-alpha.2`.
    pub version: String,
    /// The tool that produced these results, e.g. `typify 0.10.0-alpha.2`.
    pub typify: String,
    /// The generator's description from its manifest (may be empty).
    #[serde(default)]
    pub description: String,
    /// Language of the generated code (`rust`, `go`, `typescript`, ...).
    #[serde(default)]
    pub language: String,
    /// `generator` or `validator` (a validator checks instances at run
    /// time and generates no types).
    #[serde(default)]
    pub kind: String,
    /// The generator directory name (`quicktype`), shared by its targets.
    #[serde(default)]
    pub generator: String,
    /// Where the tool lives, for a link on the scoreboard (may be empty).
    #[serde(default)]
    pub homepage: String,
    /// Kept out of the scoreboard tables; the page is still rendered.
    /// Set in generator.toml, or by hand in this file (a rerun keeps it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// The newest `generated_at` among the groups.
    pub generated_at: String,
    pub groups: Vec<GroupResult>,
}

/// `results/<slug>/` for an identity string like `typify 0.10.0-alpha.2`
/// or `json-schema-to-zod 2.8.1 (zod 4.6.6)`: runs of anything but
/// alphanumerics, `.` and `-` collapse to one `-`, trimmed at the ends.
pub fn version_slug(typify: &str) -> String {
    let mut out = String::new();
    for c in typify.chars() {
        if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// Short label for a language, for row names like `ajv (js)`.
pub fn language_label(language: &str) -> &str {
    match language {
        "typescript" => "ts",
        "javascript" => "js",
        other => other,
    }
}

/// Order key for scoreboard rows: tool name ascending, then version
/// descending (newest first), so `typify 0.10.0-alpha.3` precedes
/// `typify 0.10.0-alpha.2` precedes `typify 0.8.0` precedes `typify 0.3.0`.
/// Every version-shaped token counts, in order, so `json-schema-to-zod
/// 2.8.1 + zod 4.6.7` precedes `... + zod 4.6.6`. Versions compare by
/// numeric segments; a prerelease sorts before its release, and prereleases
/// compare by dot-separated identifiers (numeric ones numerically), newest
/// first. Build metadata (`+1d1774d`) is ignored.
pub fn row_order(identity: &str) -> (String, Vec<VersionKey>) {
    let mut words = identity.split_whitespace();
    let tool = words.next().unwrap_or("").to_ascii_lowercase();
    let versions = words
        .filter(|w| w.trim_start_matches('v').starts_with(|c: char| c.is_ascii_digit()))
        .map(version_key)
        .collect();
    (tool, versions)
}

/// Descending order key for one version token: negated numeric segments,
/// a prerelease flag, then the prerelease identifiers newest first.
pub type VersionKey = (Vec<i64>, std::cmp::Reverse<Vec<PreId>>);

fn version_key(version: &str) -> VersionKey {
    let version = version.trim_start_matches('v');
    let version = version.split_once('+').map_or(version, |(v, _)| v);
    let (core, pre) = match version.split_once('-') {
        Some((c, p)) => (c, p),
        None => (version, ""),
    };
    let mut nums: Vec<i64> = core.split('.').map(|n| n.parse::<i64>().unwrap_or(0)).collect();
    nums.resize(4, 0);
    // Descending version: negate. A prerelease is older than the release.
    let key: Vec<i64> = nums.iter().map(|n| -n).chain([if pre.is_empty() { 0 } else { 1 }]).collect();
    let pre: Vec<PreId> = if pre.is_empty() {
        Vec::new()
    } else {
        pre.split('.')
            .map(|p| p.parse::<u64>().map_or_else(|_| PreId::Alpha(p.to_string()), PreId::Num))
            .collect()
    };
    (key, std::cmp::Reverse(pre))
}

/// One dot-separated prerelease identifier; numeric sorts before alpha,
/// as in semver.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PreId {
    Num(u64),
    Alpha(String),
}

/// True when `a` and `b` agree on every group they both ran with the same
/// cases: same bucket and the same per-case outcomes, position by
/// position. Error text and timestamps don't count. Groups in only one of
/// them are ignored, and so is a group whose case list differs (the suite
/// changed it between the two runs, so they didn't run the same test). No
/// shared groups at all is not a match.
pub fn same_results(a: &Results, b: &Results) -> bool {
    let theirs: std::collections::HashMap<&str, &GroupResult> =
        b.groups.iter().map(|g| (g.id.as_str(), g)).collect();
    let mut shared = 0;
    for g in &a.groups {
        let Some(h) = theirs.get(g.id.as_str()) else { continue };
        let same_cases = g.cases.len() == h.cases.len()
            && g.cases.iter().zip(&h.cases).all(|(x, y)| x.description == y.description && x.valid == y.valid);
        if !same_cases {
            continue;
        }
        shared += 1;
        if g.bucket != h.bucket || g.cases.iter().zip(&h.cases).any(|(x, y)| x.outcome != y.outcome) {
            return false;
        }
    }
    shared > 0
}

/// A short link label for a homepage URL: `crates.io`, `npm`, `GitHub`,
/// or the host name.
pub fn homepage_label(url: &str) -> String {
    let host = url.trim_start_matches("https://").trim_start_matches("http://").split('/').next().unwrap_or("");
    match host.trim_start_matches("www.") {
        "crates.io" => "crates.io".to_string(),
        "npmjs.com" => "npm".to_string(),
        "github.com" => "GitHub".to_string(),
        "" => "homepage".to_string(),
        other => other.to_string(),
    }
}

/// The identity string without a trailing language token (`quicktype
/// 26.0.0 rust` -> `quicktype 26.0.0`), for display next to a section or
/// suffix that already says the language.
pub fn display_name(identity: &str, language: &str) -> String {
    let lower = identity.to_ascii_lowercase();
    for token in [language.to_ascii_lowercase(), language_label(language).to_ascii_lowercase()] {
        if token.is_empty() {
            continue;
        }
        if let Some(stripped) = lower.strip_suffix(&format!(" {token}")) {
            return identity[..stripped.len()].to_string();
        }
    }
    identity.to_string()
}

impl Results {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let s = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display()))?;
        Ok(serde_json::from_str(&s)?)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}
