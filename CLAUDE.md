# JSON Schema codegen bakeoff

A scoreboard for JSON Schema code generators (and two validators as
reference rows), scored against the official JSON Schema Test Suite. The
repo started as a typify-only conformance harness; it is now a place to keep
evaluation glue for any generator, in any language, without re-running
stored results when a new tool is added. Adam reads `RESULTS.md`.

Don't change any tool's source here; the point is to measure tools as
shipped, with their default behavior. Don't make a row look better by
enabling stricter modes or stripping output a tool really produces.

## Two actions

- `cargo run -- run [--generator <name>] [--target <t>] [--filter <s>]
  [--no-optional] [--no-compound] [--no-upcoming] [--no-schemastore]
  [--no-cache] [--out <path>]`
  executes the suite and stores `results/<tool version>/results.json`, then
  renders. A filtered run prints per-case detail and writes under `target/`.
- `cargo run -- render` regenerates every `results/*/README.md` and
  `RESULTS.md` from stored data. Nothing else writes to `results/`.

`cargo run -- diff A B` compares two results files; `cargo run -- key`
prints the bucket glyphs; `cargo run -- generators` lists what's installed.

## Layout and contract

`DESIGN.md` is the contract: the generator directory shape
(`generators/<name>/generator.toml` with `version`, `generate`, `build` commands
run as subprocesses), the runner protocol, the buckets, the record cache (hash
of harness revision, tool identity, generator sources, group, dialect, tier,
schema, external schemas, cases), and the policies (the request's
`externalSchemas` go to any tool with a facility for additional documents,
validators included, and nothing is fetched from disk or network; a tool with
no such facility is left to fail on the reference; `format` at library defaults
(asserting it fails required 2020-12 tests); dialect passed as `draft`).

The suite is `suite/validation/tests/`. Each group runs once, under the
newest dialect its `compatibility` allows (draft4 through draft2020-12, or
`v1` for unreleased features). Tiers: Standard (the headline number),
Optional, Compound, Upcoming, SchemaStore. Ids are `<file>::<description>`.
Our own groups are `compound/tests/<path>.json`. `schemastore/` (a
submodule) gives one group per SchemaStore schema with example files, under
the dialect its `$schema` names; DESIGN.md's "SchemaStore tier" has the
rules. Results against the old per-draft suite are in `archive/suite-1.041/`
and are never regenerated.

`harness/` orchestrates. `rust-batch/` is the shared build step for Rust
output: a workspace of chunk crates, built a few at a time so rustc's
memory stays bounded, each a worker behind one runner. Everything scratch
is under `target/`; Adam deletes it freely.

To add a tool, use the `add-generator` skill (`.claude/skills/add-generator/`):
it is the checklist plus every trap found so far. Every generator so far had
at least one real bug found by a second agent reviewing it against that
checklist; keep doing that.

## Conventions that are settled

- Buckets, worst to best: 🤯 generation_panic, ❌ generation_error,
  🦀 compile_fail, 💀 runtime_panic, 🤪 mixed, 🚧 false_reject,
  🙈 false_accept, ✅ pass. A tool that succeeds but emits no root type is
  `compile_fail`, not `generation_error`.
- `RESULTS.md`: Rust section then Other languages, each with one headline table
  (Standard, Optional, Compound, SchemaStore, Generated), then one Upcoming
  section shared by both language sections; rows are "name (lang)" outside Rust;
  validator rows carry 𝓥 linking to a Notes footnote; "The tools" has one
  paragraph per tool with a homepage link; no bucket key and no regeneration
  instructions there (the key is on each per-tool page; the README has the
  commands). Rows sort by tool name, then newest version first (git pins of one
  version: the one first measured last goes first). Manifest `hidden = true`
  keeps a row off the tables. So does being superseded: an older version whose
  results match a newer one from the same generator directory and language on
  every group both ran (listed in Notes).
- Per-tool pages show all eight bucket columns in every table; the
  per-group glyph column is "Per group". One section per tier present.
- Descriptions in `generator.toml` are short and in Adam's voice (the
  `writing-like-ahl` skill); manifest metadata doesn't feed the record hash.
- Results are keyed by the exact tool version; bumping a pin starts a new
  directory and old results stay. A results directory may outlive its
  generator. Pin a released version over a git sha; once a tool pinned by
  sha cuts a release, move to the release and delete the sha rows.
- Generator pins are bumped by hand, when Adam asks, with the
  `check-new-versions` skill; Dependabot doesn't watch the tools under test.
- `.github/`: Dependabot bumps the `suite` submodule weekly, `schemastore`
  quarterly, and the harness's own dependencies; `results.yml` plans which
  generators a PR changed, reruns each as its own matrix job, and one final
  job renders and commits the results; `ci.yml` checks that stored results
  are current. Needs a `RESULTS_TOKEN` secret on GitHub.

## Working style

Delegate builds and reviews to agents and pick the model per task: opus for
anything with protocol or correctness subtlety, sonnet for mechanical or
well-specified work. Commit as you go. Keep the full-suite run fast (today
about ten seconds per generator cached, a few minutes cold).
