---
name: check-new-versions
description: Check every generator in the JSON Schema bakeoff for a newer release of the tool it pins, bump each one that has one, rerun it, compare the results with the previous version, and commit. Use when asked to check for new versions, update the tools, bump a generator, or "is there a new release of X".
---

# Check the tools for new versions

Dependabot doesn't watch the tools under test. Adam asks, and this skill is
the whole job: find what's behind, bump it, rerun it, say what moved.

## 1. Find what's behind

| directory | pin | latest release |
|---|---|---|
| `typify-0.10` | `typify` in Cargo.toml / Cargo.lock | `cargo search typify --limit 1` |
| `jsonschema-0.58` | `jsonschema` in Cargo.toml | `cargo search jsonschema --limit 1` |
| `schemafy-0.6` | `schemafy_lib` in Cargo.toml | `cargo search schemafy_lib --limit 1` |
| `json-schema-rs-0.1` | `json-schema-rs` in Cargo.toml | `cargo search json-schema-rs --limit 1` |
| `quicktype` | `quicktype-core` in package.json | `npm view quicktype-core version` |
| `json-schema-to-zod` | `json-schema-to-zod`, `zod` | `npm view <pkg> version` |
| `typebox` | `@sinclair/typebox`, `schema2typebox` | `npm view <pkg> version` |
| `ajv` | `ajv`, `ajv-draft-04` | `npm view <pkg> version` |
| `go-jsonschema` | `github.com/atombender/go-jsonschema` in go.mod | `GOWORK=off go list -m github.com/atombender/go-jsonschema@latest` |
| `ogen` | `github.com/ogen-go/ogen` in go.mod | `GOWORK=off go list -m github.com/ogen-go/ogen@latest` |

Never bump these; each keeps an old release on purpose, to show progress:

- `typify-0.8` (typify 0.8.0)
- `json-schema-rs-0.0` (json-schema-rs 0.0.6)

Releases only: no prereleases unless the directory already pins one, and a
released version always replaces a git sha. `typescript` in the Node
directories is pinned to what each tool's output needs; leave it alone
unless a bump requires it.

Show Adam the table (pinned, latest, behind or not) before bumping.

## 2. Bump in place, or start a directory

A directory is named for the integration's API line, but a bump stays in it
as long as the glue still builds (`jsonschema-0.58` pins 0.60.2). Start a
new directory only when the glue has to change in a way the old version
can't take and the old line is worth keeping as a row (`typify-0.8` beside
`typify-0.10`); that is the `add-generator` skill, and asking first is
right.

## 3. Bump

- Rust: edit the exact pin (`=X.Y.Z`) in Cargo.toml, then
  `cargo update -p <crate>` in the generator directory. Check the crate's
  `rust-version`: a newer toolchain means updating the `cargo +<ver>`
  in `generator.toml` and the toolchain in `.github/workflows/results.yml`.
- Node: set the exact version in package.json and `npm install` in the
  directory so package-lock.json moves with it.
- Go: `GOWORK=off go get <module>@vX.Y.Z && GOWORK=off go mod tidy`. If the
  module raised the `go` directive, the CI Go version in
  `.github/workflows/results.yml` must be at least that.

`version` reads the pin from the lockfile, so nothing else names the
version, except prose: check the generator's README and `generator.toml`
description for version numbers.

## 4. Rerun and compare

One generator at a time (they share `target/`):

```sh
cargo run -- run --generator <dir>
cargo run -- run --generator <dir>    # again: "cache: N hit, 0 to run", tree clean
cargo run -- diff results/<old id>/results.json results/<new id>/results.json
```

The run writes `results/<new id>/` and renders. A new version that matches
the old one on every group supersedes it on the scoreboard automatically;
nothing to delete. A new kind of failure (a hang, a crash dialog, a stdout
leak, a status the glue doesn't map) is the glue's problem until shown
otherwise; look at two changed groups' generated code before reporting.

## 5. Commit and report

- One commit per tool: `<tool> <version>` as the subject, the per-tier
  movement in the body. Commit `generators/<dir>/`, `results/<new id>/`,
  `RESULTS.md`, and any README touched. Don't push.
- Report a table: tool, old to new, per-tier change (Standard, Optional,
  Compound, SchemaStore), and one line on anything notable (a group that
  went from pass to fail, a new panic, a toolchain bump).
