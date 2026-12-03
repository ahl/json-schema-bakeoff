# JSON Schema codegen bakeoff

Runs the [JSON Schema Test Suite](https://github.com/json-schema-org/JSON-Schema-Test-Suite)
(vendored at `suite/`) through code generators and keeps score: for every
schema group, did the generator produce a type, did it compile, and does
deserializing each test case agree with the suite's `valid` flag?

The scoreboard is [RESULTS.md](RESULTS.md). Each row links to a page with
every failing group and its error. RESULTS.md and the per-tool pages are
generated: `cargo run -- run` rewrites them after storing results, and
`cargo run -- render` rebuilds them from stored results alone.

```sh
git submodule update --init
cargo run -- generators                       # what's under generators/
cargo run -- run                              # every generator
cargo run -- run --generator typify-0.10
cargo run -- run --generator quicktype --target go
cargo run -- run --generator typify-0.10 --filter 'ref.json::relative pointer'
cargo run -- render                           # pages from stored data only
cargo run -- diff results/typify-0.10.0-alpha.2/results.json results/typify-0.10.0-beta.7/results.json
cargo run -- key
```

There are two actions. `run` executes the suite and stores data under
`results/<generator version>/results.json`; `render` turns stored data into
pages. A filtered run prints per-case detail with the path to the generated
code and writes under `target/` so it never touches stored results.
Everything scratch lives in `target/`; delete it freely.
`compound/tests/` holds our own groups, in the suite's format, for the
compositions the suite doesn't test; they're scored in their own tier.
[SchemaStore](https://github.com/SchemaStore/schemastore) (vendored at
`schemastore/`) adds real-world schemas, each with the example files
SchemaStore validates it against, scored in a SchemaStore tier of their own.
`--no-optional`, `--no-compound`, `--no-upcoming` and `--no-schemastore` skip
those tiers (a full run then drops their stored records). Each group (one
schema with its cases) runs once, under the newest dialect it allows (draft4
through draft2020-12); cases for unreleased features run under `v1` and are
scored in the Upcoming tier, which has its own section on the scoreboard.
Results from the old per-draft suite are in `archive/suite-1.041/`.
[DESIGN.md](DESIGN.md) has the generator contract, the layout, the buckets,
and the caching rules. To add a generator, create `generators/<name>/` with
a `generator.toml` and the three commands it names.

## Generators

One directory each under `generators/`; each has a README with the version,
the options chosen, and the quirks found. The scoreboard's "The tools"
section has a paragraph on each tool's design center.

- `typify-0.10`, `typify-0.8`: [typify](https://crates.io/crates/typify), Rust.
  typify 0.3.0 has no generator; its results are in `archive/suite-1.041/`.
  It was measured once with a copy of `typify-0.8` pinned to `=0.3.0` (plus a
  redirect of the tool's stray stdout) and the glue was then removed.
- `quicktype`: [quicktype](https://quicktype.io) via `quicktype-core`, targets
  `rust`, `go`, `typescript`.
- `schemafy-0.6`: [schemafy_lib](https://crates.io/crates/schemafy_lib), Rust.
  Generation runs in a supervised worker because the tool overflows the stack
  on some schemas.
- `json-schema-rs-0.0`: [json-schema-rs](https://crates.io/crates/json-schema-rs)
  0.0.6, Rust, the last release before the type-graph rewrite; it refuses any
  root that isn't an object with `properties`. Kept to show progress.
  Generation runs in a supervised worker because the tool hangs or runs out
  of memory on recursive schemas.
- `json-schema-rs-0.1`: [json-schema-rs](https://github.com/goddtriffin/json-schema-rs),
  Rust. Before 0.1 this directory pinned unreleased main by commit; results
  of those pins, against the per-draft suite, are in the archive. Needs Rust
  1.100 (`cargo +1.100.0`).
- `json-schema-to-zod`: [json-schema-to-zod](https://www.npmjs.com/package/json-schema-to-zod)
  with zod 4, TypeScript. Node runs the emitted code directly; the build step
  is a load probe.
- `typebox`: [TypeBox](https://github.com/sinclairzx81/typebox) via
  schema2typebox, TypeScript, compiled with tsc.
- `go-jsonschema`: [go-jsonschema](https://github.com/omissis/go-jsonschema)
  as a library, Go.
- `ogen`: [ogen](https://ogen.dev), Go. Each schema is wrapped as a component
  of an OpenAPI 3.1 document; the check calls the generated decoder and
  `Validate()`.
- Tried and not scored: [forge](https://github.com/cloudflare/forge)
  (Cloudflare's OpenAPI-to-SDK generator). It emits TypeScript types plus
  codecs that convert values and never reject them, so nothing in its
  output can accept or refuse a test case; a row would score its static
  types with `tsc`, which isn't comparable to the runtime rows. Measured
  once at 33.5% of required groups under both 3.0.3 and 3.1 envelopes.
  Also looked at and skipped: [Konfig](https://github.com/konfig-dev/konfig)
  (sunset December 2024; a Spring service around a fork of openapi-generator,
  whose TypeScript output is types-only and whose Go output is
  openapi-generator's).
- `jsonschema-0.58`, `ajv`: validators, not generators (marked 𝓥 on the
  scoreboard). They calibrate the Rust and Node paths and resolve each case's
  `externalSchemas` from the request payload, as any tool that can take extra
  documents does. jsonschema leaves `format` at
  the library default (asserted through draft 7; 2020-12's required tests
  say it must be annotation-only); ajv ships no formats and ignores it.

## License

MIT; see [LICENSE](LICENSE). The test suite under `suite/` is a submodule
of [json-schema-org/JSON-Schema-Test-Suite](https://github.com/json-schema-org/JSON-Schema-Test-Suite),
under its own MIT license, and SchemaStore under `schemastore/` is a
submodule of [SchemaStore/schemastore](https://github.com/SchemaStore/schemastore),
under its own Apache 2.0 license.
