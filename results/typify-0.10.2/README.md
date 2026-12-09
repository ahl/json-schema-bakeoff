# typify 0.10.2

Rust types for serde from JSON Schema, built to generate OpenAPI clients
(progenitor). Its design center is idiomatic Rust: structs, enums, newtypes,
`deny_unknown_fields` when the schema is closed. Validation is whatever the
type system can say; anything else is silently absent, and a construct it
can't model fails at generation rather than producing a wrong type. The 0.10
line is the rewrite on top of typespace.

_generated 2026-12-09T07:13:05Z_

**152 of 540 standard groups pass (28.1%)**

| | bucket | meaning |
|---|---|---|
| ✅ | `pass` | every case matched |
| 🙈 | `false_accept` | deserialize succeeded but `valid: false` (too loose) |
| 🚧 | `false_reject` | deserialize failed but `valid: true` (too strict) |
| 🤪 | `mixed` | both false_accept and false_reject cases in one group |
| 💀 | `runtime_panic` | a test case panicked during deserialize |
| 🦀 | `compile_fail` | generated code doesn't compile |
| ❌ | `generation_error` | the generator returned an error |
| 🤯 | `generation_panic` | the generator crashed or hung |

## Standard

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 152 | 81 | 25 | 5 | 0 | 0 | 72 | 205 | 540 | 28.1% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 687 | 895 | 76.8% | 1664 | 41.3% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| additionalProperties.json | 8 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 9 | 🚧✅✅✅✅✅✅✅✅ |
| allOf.json | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 12 | ✅✅🤯✅✅✅✅✅✅✅✅🤯 |
| anchor-legacy.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 14 | 🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯 |
| anchor.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 9 | 🤯🤯🤯🤯🤯🤯🤯🤯🤯 |
| anyOf.json | 1 | 1 | 1 | 0 | 0 | 0 | 2 | 3 | 8 | 🤯❌🚧🤯🤯🙈❌✅ |
| boolean_schema.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| const.json | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 17 | ✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅ |
| contains.json | 2 | 0 | 0 | 0 | 0 | 0 | 19 | 0 | 21 | ❌❌❌❌❌❌❌✅❌❌❌❌❌❌❌❌✅❌❌❌❌ |
| content.json | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | ✅✅✅✅ |
| default.json | 0 | 1 | 0 | 0 | 0 | 0 | 2 | 0 | 3 | ❌❌🙈 |
| dependentRequired.json | 2 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈✅✅🙈🙈🙈🙈 |
| dependentSchemas.json | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈🙈🙈🙈🙈🙈🙈 |
| dynamicRef.json | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 18 | 21 | 🙈🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🙈🤯🤯🤯🤯🤯🤯🤯🙈 |
| enum.json | 13 | 0 | 2 | 0 | 0 | 0 | 0 | 2 | 17 | ✅🤯✅✅🤯✅✅✅✅✅🚧✅🚧✅✅✅✅ |
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-date.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-duration.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-email.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-hostname.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-idn-email.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-idn-hostname.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-ipv4.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-ipv6.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-iri-reference.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-iri.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-relative-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-unknown.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-uri-reference.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-uri-template.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-uri.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-uuid.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| id-legacy.json | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 28 | 40 | 🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯✅✅✅✅✅✅✅✅🤯🤯🤯🤯✅✅✅✅🤯🤯🤯🤯🤯🤯🤯🤯 |
| id.json | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 19 | 25 | 🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯✅✅✅✅🤯🤯✅✅🤯🤯🤯🤯🤯 |
| if-then-else.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 12 | 🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯 |
| infinite-loop-detection-legacy.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| infinite-loop-detection.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| items.json | 9 | 2 | 6 | 0 | 0 | 0 | 10 | 1 | 28 | 🚧🙈❌✅✅🙈❌🚧❌❌✅✅✅❌✅✅🚧❌🚧✅❌🤯❌🚧❌🚧❌✅ |
| maxItems.json | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 2 | 🤪❌ |
| maxLength.json | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 2 | 🚧❌ |
| maxProperties.json | 0 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 3 | 🤪❌🙈 |
| maximum.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 3 | 5 | 🤯🤯❌❌🤯 |
| minItems.json | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 2 | 🤪❌ |
| minLength.json | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 2 | 🚧❌ |
| minProperties.json | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 2 | 🤪❌ |
| minimum.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 3 | 5 | 🤯❌❌🤯🤯 |
| multipleOf.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 6 | 🤯🤯🤯🤯✅✅ |
| not.json | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 9 | 🤯🤯🤯✅✅✅✅🤯🤯 |
| oneOf.json | 2 | 4 | 0 | 0 | 0 | 0 | 0 | 5 | 11 | 🤯🙈🤯🤯🤯🤯✅🙈🙈🙈✅ |
| pattern.json | 3 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 4 | 🚧✅✅✅ |
| patternProperties.json | 1 | 3 | 2 | 0 | 0 | 0 | 0 | 0 | 6 | 🚧🙈🙈🙈✅🚧 |
| properties.json | 1 | 1 | 2 | 1 | 0 | 0 | 1 | 0 | 6 | 🚧🤪🙈❌✅🚧 |
| propertyNames.json | 4 | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 6 | 🚧✅✅🤯✅✅ |
| recursiveRef.json | 0 | 3 | 0 | 0 | 0 | 0 | 5 | 2 | 10 | 🙈❌❌❌❌🙈🙈🤯🤯❌ |
| ref-legacy.json | 6 | 1 | 0 | 0 | 0 | 0 | 1 | 6 | 14 | ❌🤯✅✅✅✅✅✅🤯🙈🤯🤯🤯🤯 |
| ref.json | 6 | 4 | 0 | 0 | 0 | 0 | 0 | 13 | 23 | 🤯🤯🙈🤯✅🙈✅✅✅✅✅🤯🤯🙈🤯🤯🤯🙈🤯🤯🤯🤯🤯 |
| required.json | 2 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 5 | 🚧✅✅❌🚧 |
| type.json | 11 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 12 | ✅🚧✅✅✅✅✅✅✅✅✅✅ |
| unevaluatedItems.json | 8 | 13 | 2 | 0 | 0 | 0 | 17 | 7 | 47 | ✅🙈🙈✅🙈❌✅❌✅🙈🙈❌🙈❌✅❌✅❌🚧❌🙈❌🤯❌🤯🤯🙈🙈❌🙈❌🤯❌🙈❌🙈❌❌🚧🤯❌✅✅🤯🤯🙈❌ |
| unevaluatedProperties.json | 10 | 28 | 0 | 0 | 0 | 0 | 0 | 7 | 45 | ✅🙈🙈🙈✅✅✅🙈🤯✅✅🙈🙈🙈🤯🤯🤯🙈🙈🙈🙈🤯🙈🙈🙈✅✅🙈🙈🙈🙈🙈🙈🙈🤯🙈🙈✅✅🙈🤯🙈🙈🙈🙈 |
| uniqueItems.json | 2 | 2 | 2 | 0 | 0 | 0 | 4 | 0 | 10 | 🙈✅🙈❌🚧❌✅❌🚧❌ |
| vocabulary.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 4 | 🤯✅🤯✅ |
| **Total** | **152** | **81** | **25** | **5** | **0** | **0** | **72** | **205** | **540** |  |

### Failures

#### 🤯 `generation_panic` (205)

65 distinct first-line errors; most common:

- **63×** `not yet implemented: invalid (or unexpected) schema:`
- **27×** `not implemented: if/then/else schemas are not supported: {`
- **6×** `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- **6×** `not yet implemented: unhandled not schema Object(`
- **5×** `external references are not supported: folderInteger.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`

Per group:

- `allOf.json::allOf simple types (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `allOf.json::allOf combined with anyOf, oneOf (2020-12)` — `assertion failed: any_of.is_none() || one_of.is_none() at <registry>/typify-impl-0.10.2/src/merge.rs:312`
- `anchor-legacy.json::Location-independent identifier (7)` — `expected a '/' in $ref: #foo at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `anchor-legacy.json::Location-independent identifier (id) (4)` — `expected a '/' in $ref: #foo at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (7)` — `external references are not supported: http://localhost:1234/nested.json#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (id) (4)` — `external references are not supported: http://localhost:1234/nested.json#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (7)` — `external references are not supported: https://example.com/schema-with-anchor#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (id) (4)` — `external references are not supported: https://example.com/schema-with-anchor#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::URN base URI with URN and anchor ref (7)` — `external references are not supported: urn:uuid:deadbeef-1234-ff00-00ff-4321feebdaed#something at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::URN base URI with URN and anchor ref (id) (4)` — `external references are not supported: urn:uuid:deadbeef-1234-ff00-00ff-4321feebdaed#something at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::anchor within remote ref (7)` — `external references are not supported: http://localhost:1234/locationIndependentIdentifier.json#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::anchor within remote ref (id) (4)` — `external references are not supported: http://localhost:1234/locationIndependentIdentifier.json#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::Location-independent identifier in remote ref (7)` — `external references are not supported: http://localhost:1234/locationIndependentIdentifier.json#/definitions/refToInteger at <registry>/typify-impl-0.10.2/src/c…`
- `anchor-legacy.json::Location-independent identifier in remote ref (id) (4)` — `external references are not supported: http://localhost:1234/locationIndependentIdentifier.json#/definitions/refToInteger at <registry>/typify-impl-0.10.2/src/c…`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (7)` — `external references are not supported: http://localhost:1234/detached-ref.json#/definitions/foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (id) (4)` — `external references are not supported: http://localhost:1234/detached-ref.json#/definitions/foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor.json::Location-independent identifier (2020-12)` — `expected a '/' in $ref: #foo at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `anchor.json::Location-independent identifier with absolute URI (2020-12)` — `external references are not supported: http://localhost:1234/bar#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor.json::Location-independent identifier with base URI change in subschema (2020-12)` — `external references are not supported: http://localhost:1234/nested.json#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor.json::same $anchor with different base uri (2020-12)` — `external references are not supported: child1#my_anchor at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor.json::Reference an anchor with a non-relative URI (2020-12)` — `external references are not supported: https://example.com/schema-with-anchor#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor.json::URN base URI with URN and anchor ref (2020-12)` — `external references are not supported: urn:uuid:deadbeef-1234-ff00-00ff-4321feebdaed#something at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor.json::anchor within remote ref (2020-12)` — `external references are not supported: http://localhost:1234/locationIndependentIdentifier.json#foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anchor.json::Location-independent identifier in remote ref (2020-12)` — `external references are not supported: http://localhost:1234/locationIndependentIdentifier.json#/$defs/refToInteger at <registry>/typify-impl-0.10.2/src/convert…`
- `anchor.json::$ref to $ref finds detached $anchor (2020-12)` — `external references are not supported: http://localhost:1234/detached-ref.json#/$defs/foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `anyOf.json::anyOf (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `anyOf.json::anyOf with boolean schemas, some true (2020-12)` — `internal error: entered unreachable code at <registry>/typify-impl-0.10.2/src/enums.rs:76`
- `anyOf.json::anyOf with boolean schemas, all false (2020-12)` — `not yet implemented at <registry>/typify-impl-0.10.2/src/enums.rs:80`
- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (2020) (2020-12)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (2020) (2020-12)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (2020) (2020-12)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (2020) (2020-12)` — `not implemented: if/then/else schemas are not supported: {`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (2020) (2020-12)` — `external references are not supported: tree.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (2020) (2020-12)` — `external references are not supported: extendible-dynamic-ref.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (2020) (2020-12)` — `expected a '/' in $ref: extendible-dynamic-ref.json at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (2020) (2020-12)` — `expected a '/' in $ref: extendible-dynamic-ref.json at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (2020) (2020-12)` — `external references are not supported: http://localhost:1234/detached-dynamicref.json#/$defs/foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (2020) (2020-12)` — `external references are not supported: item at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (2020) (2020-12)` — `external references are not supported: first#/$defs/stuff at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::A $ref to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (2020-12)` — `expected a '/' in $ref: #items at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `dynamicRef.json::A $dynamicRef without anchor in fragment behaves identical to $ref (2020-12)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::A $dynamicRef without a matching $dynamicAnchor in the same schema resource behaves like a normal $ref to $anchor (2020-12)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::A $dynamicRef with a non-matching $dynamicAnchor in the same schema resource behaves like a normal $ref to $anchor (2020-12)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::A $dynamicRef that initially resolves to a schema with a matching $dynamicAnchor resolves to the first $dynamicAnchor in the dynamic scope (2020-12)` — `external references are not supported: bar at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::A $dynamicRef that initially resolves to a schema without a matching $dynamicAnchor behaves like a normal $ref to $anchor (2020-12)` — `external references are not supported: bar at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::multiple dynamic paths to the $dynamicRef keyword (2020) (2020-12)` — `external references are not supported: genericList at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `enum.json::heterogeneous enum validation (2020-12)` — `multiple implied types for an un-typed enum {Boolean, Object, Array, Number, String} [Number(6), String("foo"), Array [], Bool(true), Object {"foo": Number(12)}…`
- `enum.json::enum with escaped characters (2020-12)` — `Failed to make unique variant names for [foo`
- `format-date-time.json::validation of non-string date-time values (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-date-time.json::date-time annotation (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- … and 155 more

#### ❌ `generation_error` (72)

15 distinct first-line errors; most common:

- **42×** `invalid schema for Root: unhandled array validation ArrayValidation {`
- **7×** `'Root' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- **4×** `schema did not parse as schemars::schema::RootSchema: invalid type: floating point '2.0', expected u32`
- **2×** `in 'Root', the Rust name 'foo_bar' is used by more than one property`
- **2×** `invalid schema for Root_Variant0: unhandled array validation ArrayValidation {`

Per group:

- `anyOf.json::anyOf with base schema (2020-12)` — `'Root' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `anyOf.json::anyOf with one empty schema (2020-12)` — `'Root' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `contains.json::contains keyword validation (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::contains keyword with const keyword (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::contains keyword with boolean schema true (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::contains keyword with boolean schema false (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::items + contains (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::contains with false if subschema (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::contains with null instance elements (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::minContains=1 with contains (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::minContains=2 with contains (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::minContains=2 with contains with a decimal value (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::maxContains = minContains (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::maxContains < minContains (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::minContains = 0 (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::minContains = 0 with no maxContains (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::minContains = 0 with maxContains (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::maxContains with contains (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::maxContains with contains, value with a decimal (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::minContains < maxContains (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `contains.json::maxContains = 0 with minContains = 0 (2020-12)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `default.json::invalid type for default (2020-12)` — `value does not conform to the given schema`
- `default.json::invalid string value for default (2020-12)` — `the value '"bad"' does not fit the type '2': shorter than 4 characters`
- `items.json::an array of schemas for items (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `items.json::items as array with boolean schemas (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `items.json::items and subitems (2019) (2019-09)` — `invalid schema for item: unhandled array validation ArrayValidation {`
- `items.json::items and subitems (7) (7)` — `invalid schema for item: unhandled array validation ArrayValidation {`
- `items.json::array-form items with null instance elements (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `items.json::array of items with no additional items permitted (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `items.json::additional items are allowed by default (2019) (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `items.json::additionalItems does not look in applicators, invalid case (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `items.json::items validation adjusts the starting index for additionalItems (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `items.json::additionalItems with heterogeneous array (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- `maxItems.json::maxItems validation with a decimal (2020-12)` — `schema did not parse as schemars::schema::RootSchema: invalid type: floating point '2.0', expected u32`
- `maxLength.json::maxLength validation with a decimal (2020-12)` — `schema did not parse as schemars::schema::RootSchema: invalid type: floating point '2.0', expected u32`
- `maxProperties.json::maxProperties validation with a decimal (2020-12)` — `schema did not parse as schemars::schema::RootSchema: invalid type: floating point '2.0', expected u32`
- `maximum.json::maximum validation (explicit false exclusivity) (4)` — `schema did not parse as schemars::schema::RootSchema: invalid type: boolean 'false', expected f64`
- `maximum.json::exclusiveMaximum validation (boolean form) (4)` — `schema did not parse as schemars::schema::RootSchema: invalid type: boolean 'true', expected f64`
- `minItems.json::minItems validation with a decimal (2020-12)` — `schema did not parse as schemars::schema::RootSchema: invalid type: floating point '1.0', expected u32`
- `minLength.json::minLength validation with a decimal (2020-12)` — `schema did not parse as schemars::schema::RootSchema: invalid type: floating point '2.0', expected u32`
- `minProperties.json::minProperties validation with a decimal (2020-12)` — `schema did not parse as schemars::schema::RootSchema: invalid type: floating point '1.0', expected u32`
- `minimum.json::minimum validation (explicit false exclusivity) (4)` — `schema did not parse as schemars::schema::RootSchema: invalid type: boolean 'false', expected f64`
- `minimum.json::exclusiveMinimum validation (boolean form) (4)` — `schema did not parse as schemars::schema::RootSchema: invalid type: boolean 'true', expected f64`
- `properties.json::properties with escaped characters (2020-12)` — `in 'Root', the Rust name 'foo_bar' is used by more than one property`
- `recursiveRef.json::$recursiveRef without using nesting (2019-09)` — `'Root' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `recursiveRef.json::$recursiveRef with nesting (2019-09)` — `'Root' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `recursiveRef.json::$recursiveRef with $recursiveAnchor: false works like $ref (2019-09)` — `'Root' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `recursiveRef.json::$recursiveRef with no $recursiveAnchor works like $ref (2019-09)` — `'Root' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `recursiveRef.json::$ref with $recursiveAnchor (2019-09)` — `invalid schema for /schemas/unevaluated-items-are-allowed: unhandled array validation ArrayValidation {`
- `ref-legacy.json::relative pointer ref to array (2019-09)` — `invalid schema for Root: unhandled array validation ArrayValidation {`
- … and 22 more

#### 🤪 `mixed` (5)

- `maxItems.json::maxItems validation (2020-12)` — `accepted 'too long is invalid' though valid: false`
  - cases: too long is invalid (accepted), ignores non-arrays (rejected)
- `maxProperties.json::maxProperties validation (2020-12)` — `accepted 'too long is invalid' though valid: false`
  - cases: too long is invalid (accepted), ignores arrays (rejected), ignores strings (rejected), ignores other non-objects (rejected)
- `minItems.json::minItems validation (2020-12)` — `accepted 'too short is invalid' though valid: false`
  - cases: too short is invalid (accepted), ignores non-arrays (rejected)
- `minProperties.json::minProperties validation (2020-12)` — `accepted 'too short is invalid' though valid: false`
  - cases: too short is invalid (accepted), ignores arrays (rejected), ignores strings (rejected), ignores other non-objects (rejected), ignores null (rejected), ignores booleans (rejected)
- `properties.json::properties, patternProperties, additionalProperties interaction (2020-12)` — `accepted 'property invalidates property' though valid: false`
  - cases: property invalidates property (accepted), patternProperty invalidates property (accepted), patternProperty validates nonproperty (rejected)

#### 🚧 `false_reject` (25)

20 distinct first-line errors; most common:

- **2×** `[false, true] from items array is valid: invalid type: boolean 'false', expected string or map`
- **2×** `ignores arrays: invalid length 0, expected struct Root with 2 elements`
- **2×** `ignores arrays: invalid length 0, expected struct Root with 3 elements`
- **2×** `ignores arrays: invalid type: sequence, expected a map`
- **2×** `ignores non-arrays: invalid type: map, expected a sequence`

Per group:

- `additionalProperties.json::additionalProperties being false does not allow other properties (2020-12)` — `ignores arrays: invalid length 3, expected fewer elements in array`
  - cases: ignores arrays (rejected), ignores strings (rejected), ignores other non-objects (rejected), patternProperties are not additional properties (rejected)
- `anyOf.json::anyOf with boolean schemas, all true (2020-12)` — `any value is valid: invalid type: string "foo", expected struct Root`
  - cases: any value is valid (rejected)
- `enum.json::enum with [0] does not match [false] (2020-12)` — `[0.0] is valid: invalid value`
  - cases: [0.0] is valid (rejected)
- `enum.json::enum with [1] does not match [true] (2020-12)` — `[1.0] is valid: invalid value`
  - cases: [1.0] is valid (rejected)
- `items.json::a schema given for items (2020-12)` — `ignores non-arrays: invalid type: map, expected a sequence`
  - cases: ignores non-arrays (rejected), JavaScript pseudo-array is valid (rejected)
- `items.json::items and subitems (2020-12)` — `valid items: invalid type: sequence, expected string or map`
  - cases: valid items (rejected), fewer items is valid (rejected)
- `items.json::prefixItems with no additional items permitted (2020-12)` — `fewer number of items present (1): invalid type: integer '1', expected string or map`
  - cases: fewer number of items present (1) (rejected), fewer number of items present (2) (rejected), equal number of items present (rejected)
- `items.json::additionalItems as false without items (2019-09)` — `ignores non-arrays: invalid type: map, expected a sequence`
  - cases: ignores non-arrays (rejected)
- `items.json::prefixItems validation adjusts the starting index for items (2020-12)` — `valid items: invalid type: string "x", expected i64`
  - cases: valid items (rejected)
- `items.json::prefixItems with heterogeneous array (2020-12)` — `valid instance: invalid type: null, expected string or map`
  - cases: valid instance (rejected)
- `maxLength.json::maxLength validation (2020-12)` — `ignores non-strings: invalid type: integer '100', expected a string`
  - cases: ignores non-strings (rejected)
- `minLength.json::minLength validation (2020-12)` — `ignores non-strings: invalid type: integer '1', expected a string`
  - cases: ignores non-strings (rejected)
- `pattern.json::pattern validation (2020-12)` — `ignores booleans: invalid type: boolean 'true', expected a string`
  - cases: ignores booleans (rejected), ignores integers (rejected), ignores floats (rejected), ignores objects (rejected), ignores arrays (rejected), ignores null (rejected)
- `patternProperties.json::patternProperties validates properties matching a regex (2020-12)` — `ignores arrays: invalid type: sequence, expected a map`
  - cases: ignores arrays (rejected), ignores strings (rejected), ignores other non-objects (rejected)
- `patternProperties.json::patternProperties with Unicode property escape (2020-12)` — `Non-letter property name does not match pattern: doesn't match pattern "^\p{Letter}+$"`
  - cases: Non-letter property name does not match pattern (rejected)
- `properties.json::object properties validation (2020-12)` — `ignores arrays: invalid length 0, expected struct Root with 2 elements`
  - cases: ignores arrays (rejected), ignores other non-objects (rejected)
- `properties.json::properties whose names are Javascript object property names (2020-12)` — `ignores arrays: invalid length 0, expected struct Root with 3 elements`
  - cases: ignores arrays (rejected), ignores other non-objects (rejected)
- `propertyNames.json::propertyNames validation (2020-12)` — `ignores arrays: invalid type: sequence, expected a map`
  - cases: ignores arrays (rejected), ignores strings (rejected), ignores other non-objects (rejected), ignores null (rejected), ignores booleans (rejected)
- `required.json::required validation (2020-12)` — `ignores arrays: invalid length 0, expected struct Root with 2 elements`
  - cases: ignores arrays (rejected), ignores strings (rejected), ignores other non-objects (rejected), ignores null (rejected), ignores boolean (rejected)
- `required.json::required properties whose names are Javascript object property names (2020-12)` — `ignores arrays: invalid length 0, expected struct Root with 3 elements`
  - cases: ignores arrays (rejected), ignores other non-objects (rejected)
- `type.json::integer type matches integers (6) (2020-12)` — `a float with zero fractional part is an integer: invalid type: floating point '1.0', expected i64`
  - cases: a float with zero fractional part is an integer (rejected)
- `unevaluatedItems.json::unevaluatedItems with anyOf (prefixItems) (2020-12)` — `when one schema matches and has no unevaluated items: invalid type: sequence, expected struct Root`
  - cases: when one schema matches and has no unevaluated items (rejected), when two schemas match and has no unevaluated items (rejected)
- `unevaluatedItems.json::unevaluatedItems depends on multiple nested contains (2020-12)` — `5 not evaluated, passes unevaluatedItems: invalid type: sequence, expected string or map`
  - cases: 5 not evaluated, passes unevaluatedItems (rejected)
- `uniqueItems.json::uniqueItems with prefixItems and items=false (2020-12)` — `[false, true] from items array is valid: invalid type: boolean 'false', expected string or map`
  - cases: [false, true] from items array is valid (rejected), [true, false] from items array is valid (rejected)
- `uniqueItems.json::uniqueItems=false with prefixItems and items=false (2020-12)` — `[false, true] from items array is valid: invalid type: boolean 'false', expected string or map`
  - cases: [false, true] from items array is valid (rejected), [true, false] from items array is valid (rejected), [false, false] from items array is valid (rejected), [true, true] from items array is valid (rejected)

#### 🙈 `false_accept` (81)

47 distinct first-line errors; most common:

- **9×** `accepted 'with unevaluated properties' though valid: false`
- **7×** `accepted 'with unevaluated items' though valid: false`
- **4×** `accepted 'missing dependency' though valid: false`
- **3×** `accepted 'always fails' though valid: false`
- **3×** `accepted 'with an unevaluated property that exists at another location' though valid: false`

Per group:

- `anyOf.json::anyOf complex types (2020-12)` — `accepted 'neither anyOf valid (complex)' though valid: false`
  - cases: neither anyOf valid (complex) (accepted)
- `default.json::the default keyword does not do anything if the property is missing (2020-12)` — `accepted 'an explicit property value is checked against maximum (failing)' though valid: false`
  - cases: an explicit property value is checked against maximum (failing) (accepted)
- `dependentRequired.json::single dependency (2020-12)` — `accepted 'missing dependency' though valid: false`
  - cases: missing dependency (accepted)
- `dependentRequired.json::single dependency (dependencies) (7)` — `accepted 'missing dependency' though valid: false`
  - cases: missing dependency (accepted)
- `dependentRequired.json::multiple dependents required (2020-12)` — `accepted 'missing dependency' though valid: false`
  - cases: missing dependency (accepted), missing other dependency (accepted), missing both dependencies (accepted)
- `dependentRequired.json::multiple dependents required (dependencies) (7)` — `accepted 'missing dependency' though valid: false`
  - cases: missing dependency (accepted), missing other dependency (accepted), missing both dependencies (accepted)
- `dependentRequired.json::dependencies with escaped characters (2020-12)` — `accepted 'CRLF missing dependent' though valid: false`
  - cases: CRLF missing dependent (accepted), quoted quotes missing dependent (accepted)
- `dependentRequired.json::dependencies with escaped characters (dependencies) (7)` — `accepted 'CRLF missing dependent' though valid: false`
  - cases: CRLF missing dependent (accepted), quoted quotes missing dependent (accepted)
- `dependentSchemas.json::single dependency (2020-12)` — `accepted 'wrong type' though valid: false`
  - cases: wrong type (accepted), wrong type other (accepted), wrong type both (accepted)
- `dependentSchemas.json::single dependency (dependencies) (7)` — `accepted 'wrong type' though valid: false`
  - cases: wrong type (accepted), wrong type other (accepted), wrong type both (accepted)
- `dependentSchemas.json::boolean subschemas (2020-12)` — `accepted 'object with property having schema false is invalid' though valid: false`
  - cases: object with property having schema false is invalid (accepted), object with both properties is invalid (accepted)
- `dependentSchemas.json::boolean subschemas (dependencies) (7)` — `accepted 'object with property having schema false is invalid' though valid: false`
  - cases: object with property having schema false is invalid (accepted), object with both properties is invalid (accepted)
- `dependentSchemas.json::dependents with escaped characters (2020-12)` — `accepted 'quoted quote' though valid: false`
  - cases: quoted quote (accepted), quoted tab invalid under dependent schema (accepted), quoted quote invalid under dependent schema (accepted)
- `dependentSchemas.json::dependents with escaped characters (dependencies) (7)` — `accepted 'invalid object 1' though valid: false`
  - cases: invalid object 1 (accepted), invalid object 2 (accepted), invalid object 3 (accepted), invalid object 4 (accepted)
- `dependentSchemas.json::dependent subschema incompatible with root (2020-12)` — `accepted 'matches root' though valid: false`
  - cases: matches root (accepted), matches both (accepted)
- `dependentSchemas.json::dependent subschema incompatible with root (dependencies) (7)` — `accepted 'matches root' though valid: false`
  - cases: matches root (accepted), matches both (accepted)
- `dynamicRef.json::A $dynamicRef to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (2020) (2020-12)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::A $dynamicRef to an $anchor in the same schema resource behaves like a normal $ref to an $anchor (2020-12)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::$dynamicRef points to a boolean schema (2020-12)` — `accepted 'follow $dynamicRef to a false schema' though valid: false`
  - cases: follow $dynamicRef to a false schema (accepted)
- `items.json::a schema given for prefixItems (2020-12)` — `accepted 'wrong types' though valid: false`
  - cases: wrong types (accepted)
- `items.json::prefixItems with boolean schemas (2020-12)` — `accepted 'array with two items is invalid' though valid: false`
  - cases: array with two items is invalid (accepted)
- `maxProperties.json::maxProperties = 0 means the object is empty (2020-12)` — `accepted 'one property is invalid' though valid: false`
  - cases: one property is invalid (accepted)
- `oneOf.json::oneOf with base schema (2020-12)` — `accepted 'both oneOf valid' though valid: false`
  - cases: both oneOf valid (accepted)
- `oneOf.json::oneOf with empty schema (2020-12)` — `accepted 'both valid - invalid' though valid: false`
  - cases: both valid - invalid (accepted)
- `oneOf.json::oneOf with required (2020-12)` — `accepted 'both valid - invalid' though valid: false`
  - cases: both valid - invalid (accepted)
- `oneOf.json::oneOf with missing optional property (2020-12)` — `accepted 'both oneOf valid' though valid: false`
  - cases: both oneOf valid (accepted)
- `patternProperties.json::multiple simultaneous patternProperties are validated (2020-12)` — `accepted 'an invalid due to one is invalid' though valid: false`
  - cases: an invalid due to one is invalid (accepted), an invalid due to the other is invalid (accepted), an invalid due to both is invalid (accepted)
- `patternProperties.json::regexes are not anchored by default and are case sensitive (2020-12)` — `accepted 'recognized members are accounted for' though valid: false`
  - cases: recognized members are accounted for (accepted), regexes are case sensitive, 2 (accepted)
- `patternProperties.json::patternProperties with boolean schemas (2020-12)` — `accepted 'object with property matching schema false is invalid' though valid: false`
  - cases: object with property matching schema false is invalid (accepted), object with both properties is invalid (accepted), object with a property matching both true and false is invalid (accepted)
- `properties.json::properties with boolean schema (2020-12)` — `accepted 'only 'false' property present is invalid' though valid: false`
  - cases: only 'false' property present is invalid (accepted), both properties present is invalid (accepted)
- `recursiveRef.json::$recursiveRef without $recursiveAnchor works like $ref (2019-09)` — `accepted 'recursive mismatch' though valid: false`
  - cases: recursive mismatch (accepted)
- `recursiveRef.json::$recursiveRef with no $recursiveAnchor in the initial target schema resource (2019-09)` — `accepted 'leaf node does not match: recursion uses the inner schema' though valid: false`
  - cases: leaf node does not match: recursion uses the inner schema (accepted)
- `recursiveRef.json::$recursiveRef with no $recursiveAnchor in the outer schema resource (2019-09)` — `accepted 'leaf node does not match: recursion only uses inner schema' though valid: false`
  - cases: leaf node does not match: recursion only uses inner schema (accepted)
- `ref-legacy.json::empty tokens in $ref json-pointer (7)` — `accepted 'non-number is invalid' though valid: false`
  - cases: non-number is invalid (accepted)
- `ref.json::relative pointer ref to array (2020-12)` — `accepted 'mismatch array' though valid: false`
  - cases: mismatch array (accepted)
- `ref.json::ref applies alongside sibling keywords (2020-12)` — `accepted 'ref valid, maxItems invalid' though valid: false`
  - cases: ref valid, maxItems invalid (accepted)
- `ref.json::ref creates new scope when adjacent to keywords (2020-12)` — `accepted 'referenced subschema doesn't see annotations from properties' though valid: false`
  - cases: referenced subschema doesn't see annotations from properties (accepted)
- `ref.json::empty tokens in $ref json-pointer (2020-12)` — `accepted 'non-number is invalid' though valid: false`
  - cases: non-number is invalid (accepted)
- `unevaluatedItems.json::unevaluatedItems false (2020-12)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)
- `unevaluatedItems.json::unevaluatedItems as schema (2020-12)` — `accepted 'with invalid unevaluated items' though valid: false`
  - cases: with invalid unevaluated items (accepted)
- `unevaluatedItems.json::unevaluatedItems with tuple (prefixItems) (2020-12)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)
- `unevaluatedItems.json::unevaluatedItems with ignored additionalItems (2019-09)` — `accepted 'invalid under unevaluatedItems' though valid: false`
  - cases: invalid under unevaluatedItems (accepted)
- `unevaluatedItems.json::unevaluatedItems with nested tuple (prefixItems) (2020-12)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)
- `unevaluatedItems.json::unevaluatedItems with ignored applicator additionalItems (2019-09)` — `accepted 'invalid under unevaluatedItems' though valid: false`
  - cases: invalid under unevaluatedItems (accepted)
- `unevaluatedItems.json::unevaluatedItems with oneOf (prefixItems) (2020-12)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)
- `unevaluatedItems.json::unevaluatedItems with boolean schemas (2020-12)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)
- `unevaluatedItems.json::unevaluatedItems with $ref (prefixItems) (2020-12)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)
- `unevaluatedItems.json::unevaluatedItems before $ref (prefixItems) (2020-12)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)
- `unevaluatedItems.json::unevaluatedItems can't see inside cousins (prefixItems) (2020-12)` — `accepted 'always fails' though valid: false`
  - cases: always fails (accepted)
- `unevaluatedItems.json::item is evaluated in an uncle schema to unevaluatedItems (prefixItems) (2020-12)` — `accepted 'uncle keyword evaluation is not significant' though valid: false`
  - cases: uncle keyword evaluation is not significant (accepted)
- … and 31 more

## Optional

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 28 | 12 | 1 | 0 | 0 | 0 | 2 | 55 | 98 | 28.6% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 125 | 153 | 81.7% | 1006 | 12.4% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-date.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-duration.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-email.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-hostname.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 3 | 🤯🤯🤯 |
| format-idn-email.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-idn-hostname.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| format-ipv4.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-ipv6.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-iri-reference.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-iri.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-relative-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-uri-reference.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-uri-template.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-uri.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-uuid.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| optional/bignum.json | 3 | 3 | 1 | 0 | 0 | 0 | 2 | 5 | 14 | 🚧✅✅🤯❌🤯🤯❌🤯🙈🙈✅🙈🤯 |
| optional/content.json | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 🙈🙈🙈 |
| optional/cross-draft.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 4 | 🤯🤯🤯🤯 |
| optional/dependencies-compatibility.json | 1 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 🙈✅🙈🙈🙈🙈🙈 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| optional/ecmascript-regex.json | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 20 | ✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅ |
| optional/float-overflow.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| optional/format-assertion.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 🤯🤯 |
| optional/format-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 6 | 🤯🤯🤯🤯🤯🤯 |
| optional/format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| optional/non-bmp-regex.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| optional/non-schemas.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 13 | 🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯 |
| optional/zero-terminated-floats.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| **Total** | **28** | **12** | **1** | **0** | **0** | **0** | **2** | **55** | **98** |  |

### Failures

#### 🤯 `generation_panic` (55)

13 distinct first-line errors; most common:

- **37×** `not yet implemented: invalid (or unexpected) schema:`
- **3×** `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/util.rs:588`
- **3×** `expected a '/' in $ref: #my_anchor at <registry>/typify-impl-0.10.2/src/util.rs:565`
- **2×** `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/convert.rs:426`
- **2×** `external references are not supported: https://localhost:1234/unknownKeyword/my_identifier.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`

Per group:

- `format-date-time.json::validation of date-time strings (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-date.json::validation of date strings (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-duration.json::validation of duration strings (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-email.json::validation of e-mail addresses (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-email.json::validation of e-mail addresses against the RFC 5321 Mailbox rule (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-hostname.json::validation of host names (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-hostname.json::validation of host names without IDNA rules (6)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-hostname.json::validation of A-label (punycode) host names (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-idn-email.json::validation of an internationalized e-mail addresses (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-idn-hostname.json::validation of internationalized host names (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-idn-hostname.json::validation of separators in internationalized host names (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-ipv4.json::validation of IP addresses (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-ipv6.json::validation of IPv6 addresses (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-iri-reference.json::validation of IRI References (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-iri.json::validation of IRIs (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-json-pointer.json::validation of JSON-pointers (JSON String Representation) (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-regex.json::validation of regular expressions (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-relative-json-pointer.json::validation of Relative JSON Pointers (RJP) (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-time.json::validation of time strings (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-uri-reference.json::validation of URI References (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-uri-template.json::validation of URI-Templates (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-uri.json::validation of URIs (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-uuid.json::uuid format (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/bignum.json::maximum integer comparison (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/bignum.json::float comparison with high precision (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/bignum.json::minimum integer comparison (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/bignum.json::float comparison with high precision on negative numbers (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/bignum.json::multipleOf with integers above 2^53 (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2019) (7)` — `unresolved reference: http://localhost:1234/draft2019-09/dependentRequired.json at <registry>/typify-impl-0.10.2/src/merge.rs:125`
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2020) (2019-09)` — `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/convert.rs:426`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (7) (2020-12)` — `unresolved reference: http://localhost:1234/draft7/ignore-dependentRequired.json at <registry>/typify-impl-0.10.2/src/merge.rs:125`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (2019) (2020-12)` — `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/convert.rs:426`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (2020) (2020-12)` — `external references are not supported: item at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `optional/format-assertion.json::schema that uses custom metaschema with format-assertion: false (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/format-assertion.json::schema that uses custom metaschema with format-assertion: true (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/format-regex.json::\a is not an ECMA 262 control escape (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/format-regex.json::Python-specific regular expression syntax is not valid ECMA 262 (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/format-regex.json::global inline flag groups are not valid ECMA 262 (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/format-regex.json::ECMA 262 named groups and backreferences are valid (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/format-regex.json::ECMA 262 lookbehind is valid, including variable width (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/format-regex.json::ECMA 262 character classes and escapes (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/format-time.json::validation of time strings (2020-12)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/$defs) (2020-12)` — `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/util.rs:588`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/definitions) (7)` — `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/util.rs:588`
- `optional/non-schemas.json::$id inside an enum is not a real identifier (id/definitions) (4)` — `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/util.rs:588`
- `optional/non-schemas.json::$id inside an unknown keyword is not a real identifier ($defs) (2020-12)` — `external references are not supported: https://localhost:1234/unknownKeyword/my_identifier.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `optional/non-schemas.json::$id inside an unknown keyword is not a real identifier (7)` — `external references are not supported: https://localhost:1234/unknownKeyword/my_identifier.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($anchor) (2020-12)` — `expected a '/' in $ref: #my_anchor at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($id) (7)` — `expected a '/' in $ref: #my_anchor at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier (id) (4)` — `expected a '/' in $ref: #my_anchor at <registry>/typify-impl-0.10.2/src/util.rs:565`
- … and 5 more

#### ❌ `generation_error` (2)

- `optional/bignum.json::float comparison with high precision (boolean) (4)` — `schema did not parse as schemars::schema::RootSchema: invalid type: boolean 'true', expected f64`
- `optional/bignum.json::float comparison with high precision on negative numbers (boolean) (4)` — `schema did not parse as schemars::schema::RootSchema: invalid type: boolean 'true', expected f64`

#### 🚧 `false_reject` (1)

- `optional/bignum.json::integer (2020-12)` — `a bignum is an integer: invalid type: floating point '1.2345678910111214e+52', expected i64`
  - cases: a bignum is an integer (rejected), a negative bignum is an integer (rejected)

#### 🙈 `false_accept` (12)

10 distinct first-line errors; most common:

- **2×** `accepted 'a slightly smaller decimal is invalid' though valid: false`
- **2×** `accepted 'missing dependency' though valid: false`
- **1×** `accepted 'CRLF missing dependent' though valid: false`
- **1×** `accepted 'a validly-encoded invalid JSON document' though valid: false`
- **1×** `accepted 'an invalid JSON document' though valid: false`

Per group:

- `optional/bignum.json::enum comparison with high precision (2020-12)` — `accepted 'a slightly smaller decimal is invalid' though valid: false`
  - cases: a slightly smaller decimal is invalid (accepted), a slightly larger decimal is invalid (accepted)
- `optional/bignum.json::const comparison with high precision (2020-12)` — `accepted 'a slightly smaller decimal is invalid' though valid: false`
  - cases: a slightly smaller decimal is invalid (accepted), a slightly larger decimal is invalid (accepted)
- `optional/bignum.json::uniqueItems comparison with high precision (2020-12)` — `accepted 'the same high-precision decimal is not unique' though valid: false`
  - cases: the same high-precision decimal is not unique (accepted), trailing zeroes do not make decimals unique (accepted), arrays containing the same decimal are not unique (accepted), objects containing the same decimal are not unique (accepted)
- `optional/content.json::validation of string-encoded content based on media type (7)` — `accepted 'an invalid JSON document' though valid: false`
  - cases: an invalid JSON document (accepted)
- `optional/content.json::validation of binary string-encoding (7)` — `accepted 'an invalid base64 string (% is not a valid character)' though valid: false`
  - cases: an invalid base64 string (% is not a valid character) (accepted)
- `optional/content.json::validation of binary-encoded media type documents (7)` — `accepted 'a validly-encoded invalid JSON document' though valid: false`
  - cases: a validly-encoded invalid JSON document (accepted), an invalid base64 string that is valid JSON (accepted)
- `optional/dependencies-compatibility.json::single dependency (2020-12)` — `accepted 'missing dependency' though valid: false`
  - cases: missing dependency (accepted)
- `optional/dependencies-compatibility.json::multiple dependents required (2020-12)` — `accepted 'missing dependency' though valid: false`
  - cases: missing dependency (accepted), missing other dependency (accepted), missing both dependencies (accepted)
- `optional/dependencies-compatibility.json::dependencies with escaped characters (2020-12)` — `accepted 'CRLF missing dependent' though valid: false`
  - cases: CRLF missing dependent (accepted), quoted quotes missing dependent (accepted)
- `optional/dependencies-compatibility.json::single schema dependency (2020-12)` — `accepted 'wrong type' though valid: false`
  - cases: wrong type (accepted), wrong type other (accepted), wrong type both (accepted)
- `optional/dependencies-compatibility.json::boolean subschemas (2020-12)` — `accepted 'object with property having schema false is invalid' though valid: false`
  - cases: object with property having schema false is invalid (accepted), object with both properties is invalid (accepted)
- `optional/dependencies-compatibility.json::schema dependencies with escaped characters (2020-12)` — `accepted 'quoted quote' though valid: false`
  - cases: quoted quote (accepted), quoted tab invalid under dependent schema (accepted), quoted quote invalid under dependent schema (accepted)

## Compound

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 5 | 20.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 28 | 34 | 82.4% | 34 | 82.4% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| compound/externally-tagged-union.json | 1 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 5 | 🚧🚧✅🙈🙈 |
| **Total** | **1** | **2** | **2** | **0** | **0** | **0** | **0** | **0** | **5** |  |

### Failures

#### 🚧 `false_reject` (2)

- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads inline (2020-12)` — `circle plus an unrelated key is valid: invalid value: map, expected map with a single key`
  - cases: circle plus an unrelated key is valid (rejected), an unrelated key before the variant key is valid (rejected)
- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads by $ref (2020-12)` — `circle plus an unrelated key is valid: invalid value: map, expected map with a single key`
  - cases: circle plus an unrelated key is valid (rejected), an unrelated key before the variant key is valid (rejected)

#### 🙈 `false_accept` (2)

- `compound/externally-tagged-union.json::oneOf mixing a unit variant and a data variant (2020-12)` — `accepted 'the unit variant in map form with null is invalid' though valid: false`
  - cases: the unit variant in map form with null is invalid (accepted)
- `compound/externally-tagged-union.json::a string enum sent the map form of a unit variant (2020-12)` — `accepted 'a member in map form with null is invalid' though valid: false`
  - cases: a member in map form with null is invalid (accepted)

## Upcoming

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3 | 5 | 0 | 0 | 0 | 0 | 0 | 17 | 25 | 12.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 25 | 36 | 69.4% | 90 | 27.8% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| dynamicRef.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 11 | 12 | 🙈🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯 |
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| proposals/propertyDependencies/additionalProperties.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| proposals/propertyDependencies/dynamicRef.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 🤯🙈 |
| proposals/propertyDependencies/propertyDependencies.json | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅🙈 |
| proposals/propertyDependencies/unevaluatedProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| unevaluatedItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| unevaluatedProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| **Total** | **3** | **5** | **0** | **0** | **0** | **0** | **0** | **17** | **25** |  |

### Failures

#### 🤯 `generation_panic` (17)

11 distinct first-line errors; most common:

- **3×** `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- **2×** `expected a '/' in $ref: extendible-dynamic-ref.json at <registry>/typify-impl-0.10.2/src/util.rs:565`
- **2×** `external references are not supported: ./baseSchema at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- **2×** `external references are not supported: item at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- **2×** `not yet implemented: invalid (or unexpected) schema:`

Per group:

- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (v1)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (v1)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (v1)` — `external references are not supported: list at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (v1)` — `external references are not supported: inner_scope at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (v1)` — `external references are not supported: tree.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (v1)` — `external references are not supported: extendible-dynamic-ref.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (v1)` — `expected a '/' in $ref: extendible-dynamic-ref.json at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (v1)` — `expected a '/' in $ref: extendible-dynamic-ref.json at <registry>/typify-impl-0.10.2/src/util.rs:565`
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (v1)` — `external references are not supported: http://localhost:1234/detached-dynamicref.json#/$defs/foo at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (v1)` — `external references are not supported: item at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (v1)` — `external references are not supported: first#/$defs/stuff at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `format-date-time.json::validation of date-time strings with RFC 9557 suffixes (v1)` — `not yet implemented: invalid (or unexpected) schema:`
- `format-time.json::leap seconds are not valid times (v1)` — `not yet implemented: invalid (or unexpected) schema:`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (v1)` — `external references are not supported: item at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `proposals/propertyDependencies/dynamicRef.json::multiple dynamic paths to the $dynamicRef keyword (v1)` — `external references are not supported: genericList at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `unevaluatedItems.json::unevaluatedItems with $dynamicRef (v1)` — `external references are not supported: ./baseSchema at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (v1)` — `external references are not supported: ./baseSchema at <registry>/typify-impl-0.10.2/src/convert.rs:1464`

#### 🙈 `false_accept` (5)

- `dynamicRef.json::A $dynamicRef to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (v1)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `proposals/propertyDependencies/dynamicRef.json::$dynamicAnchor inside propertyDependencies (v1)` — `accepted 'expected strings - additional property as not string is invalid' though valid: false`
  - cases: expected strings - additional property as not string is invalid (accepted), expected integers - additional property as not integer is invalid (accepted)
- `proposals/propertyDependencies/propertyDependencies.json::multiple options selects the right one (v1)` — `accepted 'bar with more than 2 properties is invalid' though valid: false`
  - cases: bar with more than 2 properties is invalid (accepted), bar with fewer than 2 properties is invalid (accepted), baz with other properties is invalid (accepted), quux is disallowed (accepted)
- `proposals/propertyDependencies/unevaluatedProperties.json::unevaluatedProperties can see inside propertyDependencies (v1)` — `accepted 'disallows bar if foo != foo1' though valid: false`
  - cases: disallows bar if foo != foo1 (accepted), disallows bar if foo is absent (accepted)
- `proposals/propertyDependencies/unevaluatedProperties.json::propertyDependencies with unevaluatedProperties (v1)` — `accepted 'unevaluatedProperties doesn't consider propertyDependencies' though valid: false`
  - cases: unevaluatedProperties doesn't consider propertyDependencies (accepted), unevaluatedProperties doesn't see buz when foo2 is absent (accepted)

## SchemaStore

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 372 | 18 | 11 | 0 | 0 | 1 | 105 | 264 | 771 | 48.2% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 1203 | 1264 | 95.2% | 3970 | 30.3% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| schemastore/a* | 59 | 3 | 5 | 0 | 0 | 0 | 10 | 47 | 124 | 🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯✅✅✅✅✅✅🤯🤯✅✅🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯✅✅✅✅✅🤯🤯🤯✅❌✅❌✅✅✅✅✅✅🤯✅✅✅✅✅✅✅✅✅✅✅✅❌❌❌🙈❌✅✅✅✅✅🤯✅🙈✅✅✅✅✅🤯🤯❌❌❌🤯✅🤯✅✅🤯❌🚧✅🙈✅✅✅✅🤯🤯✅🚧✅🤯🤯🤯🤯🚧✅🚧🤯🤯🤯🤯✅🚧✅✅✅ |
| schemastore/b* | 20 | 1 | 1 | 0 | 0 | 0 | 5 | 10 | 37 | ❌🤯✅✅✅🤯✅🤯🤯🤯❌✅🙈✅✅✅✅✅✅✅✅🤯🤯🤯❌✅✅🤯🚧✅🤯✅✅✅✅❌❌ |
| schemastore/c* | 27 | 0 | 0 | 0 | 0 | 0 | 14 | 16 | 57 | ❌🤯✅❌✅🤯✅✅✅🤯🤯❌✅✅🤯✅🤯🤯🤯🤯✅🤯✅❌✅❌❌❌✅🤯❌❌✅🤯✅🤯✅✅✅✅✅❌✅🤯❌✅❌🤯✅✅✅✅❌❌✅🤯✅ |
| schemastore/d* | 35 | 0 | 1 | 0 | 0 | 0 | 2 | 8 | 46 | ✅✅🤯🤯🤯🚧✅✅🤯✅❌✅✅✅✅✅✅✅✅✅❌✅✅✅✅🤯✅✅✅🤯✅✅🤯✅✅✅✅✅✅✅✅🤯✅✅✅✅ |
| schemastore/e* | 17 | 0 | 1 | 0 | 0 | 0 | 7 | 53 | 78 | ✅✅❌✅🚧🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯✅✅✅🤯🤯🤯✅✅✅🤯🤯🤯🤯🤯🤯✅✅✅🤯✅❌✅✅❌✅✅❌❌❌❌🤯🤯🤯🤯 |
| schemastore/f* | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 10 | ✅🤯🤯✅🤯✅🤯🤯🤯🤯 |
| schemastore/g* | 17 | 3 | 1 | 0 | 0 | 0 | 1 | 17 | 39 | ✅✅🤯🤯✅🤯🤯✅✅❌✅✅🤯🤯✅✅✅🙈✅🤯🤯🙈✅✅🤯🤯🤯🚧🤯🙈✅✅🤯🤯🤯🤯🤯✅✅ |
| schemastore/h* | 14 | 1 | 0 | 0 | 0 | 0 | 4 | 3 | 22 | ✅✅❌❌✅✅✅✅✅🤯🙈✅🤯✅✅❌✅✅✅🤯✅❌ |
| schemastore/i* | 3 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 5 | ✅✅❌✅🤯 |
| schemastore/j* | 8 | 2 | 0 | 0 | 0 | 0 | 3 | 7 | 20 | ✅🤯🤯❌🤯✅✅✅✅✅❌❌🤯🤯✅✅🤯🤯🙈🙈 |
| schemastore/k* | 3 | 0 | 0 | 0 | 0 | 0 | 6 | 4 | 13 | 🤯🤯🤯❌❌❌❌❌✅✅❌🤯✅ |
| schemastore/l* | 12 | 1 | 0 | 0 | 0 | 0 | 9 | 1 | 23 | ✅❌❌✅✅✅❌✅❌❌❌❌✅✅❌❌🙈🤯✅✅✅✅✅ |
| schemastore/m* | 20 | 4 | 1 | 0 | 0 | 1 | 2 | 18 | 46 | 🙈🙈🙈✅✅✅🤯🤯🤯✅✅✅🙈✅🤯🤯✅🤯✅✅🤯🤯✅🤯🤯✅🤯🤯❌✅🤯✅✅✅✅🤯🤯✅✅🦀🤯❌🚧🤯🤯✅ |
| schemastore/n* | 8 | 0 | 0 | 0 | 0 | 0 | 1 | 6 | 15 | ✅🤯✅🤯🤯🤯🤯🤯❌✅✅✅✅✅✅ |
| schemastore/o* | 13 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 15 | ✅✅✅✅✅✅✅✅✅🤯🙈✅✅✅✅ |
| schemastore/p* | 22 | 0 | 0 | 0 | 0 | 0 | 13 | 14 | 49 | 🤯✅✅✅✅✅✅❌🤯✅❌✅❌🤯✅✅❌✅✅❌🤯🤯🤯✅✅✅🤯🤯❌✅❌🤯✅🤯❌🤯❌❌✅❌✅🤯❌✅✅✅🤯❌🤯 |
| schemastore/q* | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 4 | ✅❌❌✅ |
| schemastore/r* | 10 | 1 | 0 | 0 | 0 | 0 | 2 | 7 | 20 | ✅✅🤯✅🤯🤯✅🤯🤯✅🤯✅🙈✅✅❌✅❌✅🤯 |
| schemastore/s* | 37 | 1 | 0 | 0 | 0 | 0 | 8 | 10 | 56 | ✅❌✅✅❌✅✅✅✅✅✅✅✅✅✅✅✅✅❌✅🤯🤯🤯🤯✅🙈✅✅✅❌🤯✅🤯✅🤯❌✅✅✅✅🤯❌✅✅🤯✅✅✅✅✅🤯✅❌✅❌✅ |
| schemastore/t* | 21 | 0 | 0 | 0 | 0 | 0 | 6 | 18 | 45 | ✅✅❌❌✅✅🤯🤯🤯✅🤯✅❌✅🤯✅✅✅✅✅🤯✅✅🤯🤯🤯✅✅❌🤯🤯🤯❌🤯✅✅🤯✅❌✅✅🤯🤯🤯🤯 |
| schemastore/u* | 4 | 0 | 1 | 0 | 0 | 0 | 1 | 3 | 9 | ✅🚧🤯✅✅✅🤯❌🤯 |
| schemastore/v* | 8 | 0 | 0 | 0 | 0 | 0 | 3 | 4 | 15 | ✅✅🤯❌❌✅🤯🤯🤯✅✅✅✅❌✅ |
| schemastore/w* | 6 | 0 | 0 | 0 | 0 | 0 | 3 | 3 | 12 | 🤯✅🤯🤯✅✅✅❌❌❌✅✅ |
| schemastore/x* | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| schemastore/y* | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 4 | ✅🤯✅🤯 |
| schemastore/z* | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 4 | 6 | 🤯🤯🤯❌🤯❌ |
| **Total** | **372** | **18** | **11** | **0** | **0** | **1** | **105** | **264** | **771** |  |

### Failures

#### 🤯 `generation_panic` (264)

94 distinct first-line errors; most common:

- **79×** `not implemented: if/then/else schemas are not supported: {`
- **55×** `not yet implemented: unhandled not schema Object(`
- **7×** `$ref # is missing at <registry>/typify-impl-0.10.2/src/convert.rs:1470`
- **6×** `assertion failed: any_of.is_none() || one_of.is_none() at <registry>/typify-impl-0.10.2/src/merge.rs:312`
- **5×** `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/convert.rs:426`

Per group:

- `schemastore/abc-clinical-demand-forecast-1.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `assertion failed: any_of.is_none() || one_of.is_none() at <registry>/typify-impl-0.10.2/src/merge.rs:312`
- `schemastore/abc-clinical-demand-forecast-2.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `assertion failed: any_of.is_none() || one_of.is_none() at <registry>/typify-impl-0.10.2/src/merge.rs:312`
- `schemastore/abc-clinical-demand-forecast-3.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `assertion failed: any_of.is_none() || one_of.is_none() at <registry>/typify-impl-0.10.2/src/merge.rs:312`
- `schemastore/abc-clinical-demand-forecast-4.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `assertion failed: any_of.is_none() || one_of.is_none() at <registry>/typify-impl-0.10.2/src/merge.rs:312`
- `schemastore/abc-clinical-demand-forecast-5.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-clinical-demand-forecast-5.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-clinical-demand-forecast-5.2.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-clinical-demand-forecast-5.3.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-clinical-demand-forecast-6.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-clinical-demand-forecast-6.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-inventory-module-data-5.3.0.json::ABCInventoryModuleData JSON Schema (7)` — `$ref #/definitions/ABCBuildTransactionUserInputs/properties/dateOfExpiry is missing at <registry>/typify-impl-0.10.2/src/convert.rs:1470`
- `schemastore/abc-inventory-module-data-5.4.0.json::ABCInventoryModuleData JSON Schema (7)` — `$ref #/definitions/ABCBuildTransactionUserInputs/properties/dateOfExpiry is missing at <registry>/typify-impl-0.10.2/src/convert.rs:1470`
- `schemastore/abc-supply-plan-10.0.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-10.1.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-11.0.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-11.1.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-11.2.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-11.3.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-11.4.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-12.0.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-13.0.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-14.0.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-14.1.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-14.2.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-14.3.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-14.4.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-14.5.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-7.0.0.json::ABCSupplyPlan JSON Schema (7)` — `assertion failed: any_of.is_none() || one_of.is_none() at <registry>/typify-impl-0.10.2/src/merge.rs:312`
- `schemastore/abc-supply-plan-8.0.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/abc-supply-plan-9.0.0.json::ABCSupplyPlan JSON Schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/aiproj-1.0.json::aiproj (7)` — `assertion failed: any_of.is_none() || one_of.is_none() at <registry>/typify-impl-0.10.2/src/merge.rs:312`
- `schemastore/allstar-config.json::allstar.yaml (7)` — `Failed to make unique variant names for [Etc/GMT+0,Etc/GMT+1,Etc/GMT+10,Etc/GMT+11,Etc/GMT+12,Etc/GMT+2,Etc/GMT+3,Etc/GMT+4,Etc/GMT+5,Etc/GMT+6,Etc/GMT+7,Etc/GM…`
- `schemastore/anywork-ac-1.0.json::AnyWork Automation config (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/anywork-ac-1.1.json::AnyWork Automation Configuration schema (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/appsettings.json::JSON schema ASP.NET Core's appsettings.json file (7)` — `$ref #/definitions/Serilog/definitions/MethodCallReference is missing at <registry>/typify-impl-0.10.2/src/convert.rs:1470`
- `schemastore/appveyor.json::JSON schema for AppVeyor CI configuration files (7)` — `not yet implemented: invalid (or unexpected) schema:`
- `schemastore/asconfig-schema.json::JSON schema for asconfig.json (7)` — `called 'Option::unwrap()' on a 'None' value at <registry>/typify-impl-0.10.2/src/util.rs:588`
- `schemastore/aurora-2.0.json::Aurora Agile Meta Framework (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/ava.json::AVA Config Schema (7)` — `multiple implied types for an un-typed enum {Boolean, String} [Bool(false), String("tsc")] at <registry>/typify-impl-0.10.2/src/convert.rs:2143`
- `schemastore/azure-deviceupdate-import-manifest-4.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 4.0 (7)` — `external references are not supported: azure-deviceupdate-manifest-definitions-4.0.json#/definitions/filename at <registry>/typify-impl-0.10.2/src/convert.rs:14…`
- `schemastore/azure-deviceupdate-import-manifest-5.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 5.0 (7)` — `external references are not supported: azure-deviceupdate-manifest-definitions-5.0.json#/definitions/filename at <registry>/typify-impl-0.10.2/src/convert.rs:14…`
- `schemastore/azure-deviceupdate-update-manifest-4.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `external references are not supported: azure-deviceupdate-manifest-definitions-4.0.json#/definitions/compatibility at <registry>/typify-impl-0.10.2/src/convert.…`
- `schemastore/azure-deviceupdate-update-manifest-5.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `external references are not supported: azure-deviceupdate-manifest-definitions-5.0.json#/definitions/compatibility at <registry>/typify-impl-0.10.2/src/convert.…`
- `schemastore/azure-iot-edge-deployment-template-1.0.json::JSON schema for Azure IoT Edge Deployment Template version 1.0 (7)` — `external references are not supported: azure-iot-edge-deployment-1.0.json#/definitions/env at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `schemastore/azure-iot-edge-deployment-template-2.0.json::JSON schema for Azure IoT Edge Deployment Template version 2.0 (7)` — `external references are not supported: azure-iot-edge-deployment-2.0.json#/definitions/env at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- `schemastore/azure-iot-edge-deployment-template-3.0.json::JSON schema for Azure IoT Edge Deployment Template version 3.0 (Edge Agent schema v1.1 + Edge Hub schema v1.1 ) (7)` — `external references are not supported: azure-iot-edgeagent-deployment-1.1.json#/definitions/moduleSettings/properties/image at <registry>/typify-impl-0.10.2/src…`
- `schemastore/azure-iot-edge-deployment-template-4.0.json::JSON schema for Azure IoT Edge Deployment Template version 4.0 (Edge Agent schema v1.1 + Edge Hub schema v1.2 ) (7)` — `external references are not supported: azure-iot-edgeagent-deployment-1.1.json#/definitions/moduleSettings/properties/image at <registry>/typify-impl-0.10.2/src…`
- `schemastore/bamboo-spec.json::Bamboo CI Specification (7)` — `$ref #/definitions/job/definitions/artifact is missing at <registry>/typify-impl-0.10.2/src/convert.rs:1470`
- `schemastore/bigquery-table.json::bigquery-table (7)` — `not implemented: if/then/else schemas are not supported: {`
- `schemastore/bitrise.json::bitrise (7)` — `external references are not supported: bitrise-step.json at <registry>/typify-impl-0.10.2/src/convert.rs:1464`
- … and 214 more

#### ❌ `generation_error` (105)

90 distinct first-line errors; most common:

- **12×** `value does not conform to the given schema`
- **3×** `schema did not parse as schemars::schema::RootSchema: data did not match any variant of untagged enum Schema`
- **2×** `'EnumValues' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- **2×** `the value '3600' does not fit the type '1385': expected a string`
- **1×** `'AJsonSchemaForLernaJsonFilesCommandVersionCreateRelease' flattens the property 'subtype_1', whose type does not serialize as an object; serde can flatten only …`

Per group:

- `schemastore/accelerator.json::accelerator (7)` — `the newtype struct 'AcceleratorOptionVariant0DataTypeVariant2' states allow list constraints with nothing in them`
- `schemastore/actionlint.json::actionlint configuration (7)` — `the types with ids '1' and '3' are both named 'PathConfig'`
- `schemastore/airlock-microgateway-3.0.json::airlock-microgateway-3.0 (7)` — `value does not conform to the given schema`
- `schemastore/airlock-microgateway-3.1.json::airlock-microgateway-3.1 (7)` — `value does not conform to the given schema`
- `schemastore/airlock-microgateway-3.2.json::airlock-microgateway-3.2 (7)` — `value does not conform to the given schema`
- `schemastore/all-contributors.json::All Contributors configuration file (7)` — `'ArrayOfContributionsMadeByTheContributorItem' flattens the property 'subtype_1', whose type does not serialize as an object; serde can flatten only a struct, a…`
- `schemastore/apibuilder.json::API Builder Schema (7)` — `the types with ids '1' and '27' are both named 'Annotation'`
- `schemastore/app-config.json::Application Configuration Schema (7)` — `schema did not parse as schemars::schema::RootSchema: data did not match any variant of untagged enum Schema`
- `schemastore/apple-app-site-association.json::Apple Universal Links Config (7)` — `in 'Component', the Rust name 'x' is used by more than one property`
- `schemastore/asmdef.json::Unity Assembly Definition (7)` — `the value '"false"' does not fit the type '17': expected a boolean`
- `schemastore/babelrc.json::JSON schema for Babel 6+ configuration files (7)` — `invalid schema for OptionsPluginsItem_Array: unhandled array validation ArrayValidation {`
- `schemastore/bosh-bpm-config.json::bosh-bpm-config (7)` — `the value '"false"' does not fit the type '51': expected a boolean`
- `schemastore/buf.plugin.json::buf.plugin.yaml (7)` — `value does not conform to the given schema`
- `schemastore/bxci.schema-2.x.json::bxci.schema-2.x (7)` — `value does not conform to the given schema`
- `schemastore/bxci.schema-3.x.json::bxci.schema-3.x (7)` — `value does not conform to the given schema`
- `schemastore/cargo-config.json::cargo configuration (7)` — `in 'DepSpecObject', the Rust name 'default_features' is used by more than one property`
- `schemastore/cargo.json::Cargo.toml (7)` — `in 'DetailedDependencyVariant0', the Rust name 'default_features' is used by more than one property`
- `schemastore/chezmoi.json::chezmoi configuration (7)` — `'AddSecrets' flattens the property 'subtype_1', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `schemastore/claude-code-keybindings.json::Claude Code Keybindings (7)` — `'BindingValue' flattens the property 'subtype_1', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `schemastore/claude-code-marketplace.json::Claude Code Plugin Marketplace (7)` — `'ClaudeCodePluginMarketplacePluginsItemCommandsSubtype0' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a…`
- `schemastore/claude-code-plugin-manifest.json::Claude Code Plugin Manifest (7)` — `'ClaudeCodePluginManifestCommandsSubtype0' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an en…`
- `schemastore/claude-code-settings.json::Claude Code Settings (7)` — `'ClaudeCodeSettingsPolicyHelperRefreshIntervalMs' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct…`
- `schemastore/cloud-sdk-pipeline-config-schema.json::SAP Cloud SDK pipeline_config JSON schema (7)` — `the value '"true"' does not fit the type '211': expected a boolean`
- `schemastore/cloudbuild.json::Google Cloud Build build config file (7)` — `in 'GoModulesVariant0', the Rust name 'repository_project_id' is used by more than one property`
- `schemastore/commitlintrc.json::commitlintrc (7)` — `invalid schema for Rule_Variant0: unhandled array validation ArrayValidation {`
- `schemastore/compilerdefaults.json::compilerdefaults (7)` — `the value '"none"' does not fit the type '39': variant none not found in enum`
- `schemastore/component-detection-manifest.json::Component Detection manifest (7)` — `the types with ids '11' and '138' are both named 'Other'`
- `schemastore/crucible-code-schema.json::crucible configuration (7)` — `'CrucibleConfigurationEnvExtraKey' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a…`
- `schemastore/cryproj.json::CryProj schema (7)` — `the value '""' does not fit the type '1': variant  not found in enum`
- `schemastore/deployed.json::deployed cli (7)` — `invalid schema for DeployedCliPluginItem_Variant1: unhandled array validation ArrayValidation {`
- `schemastore/docfx.json::DocFx configuration file (7)` — `'FileMappingContent' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `schemastore/elm.json::elm (7)` — `'PackageLicense' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map`
- `schemastore/esquio.json::JSON schema for Esquio configuration files (7)` — `the types with ids '1' and '7' are both named 'Esquio'`
- `schemastore/evidence-bundle.json::EvidenceBundle (2020-12)` — `the value '""' does not fit the type '46': shorter than 1 characters`
- `schemastore/expo-42.0.0.json::JSON schema for Expo SDK 42 app manifest (7)` — `invalid schema for JsonSchemaForExpoSdk42AppManifestExpoPluginsItemSubtype1: unhandled array validation ArrayValidation {`
- `schemastore/expo-46.0.0.json::JSON schema for Expo SDK 46 app manifest (7)` — `invalid schema for JsonSchemaForExpoSdk46AppManifestExpoPluginsItemSubtype1: unhandled array validation ArrayValidation {`
- `schemastore/expo-52.0.0.json::expo-52.0.0 (7)` — `invalid schema for JsonSchemaForExpoSdk52AppManifestPluginsItemSubtype1: unhandled array validation ArrayValidation {`
- `schemastore/expo-53.0.0.json::JSON schema for Expo SDK 53 app manifest (7)` — `invalid schema for JsonSchemaForExpoSdk53AppManifestExpoPluginsItemSubtype1: unhandled array validation ArrayValidation {`
- `schemastore/gematik-tiger.json::Tiger environment configuration (7)` — `the types with ids '9' and '139' are both named 'StoreTypeNullable'`
- `schemastore/haijun-code-marketplace.json::haijun-code-marketplace (7)` — `'RootPluginsItemCommandsSubtype0' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an enum, or a …`
- `schemastore/haijun-code-plugin-manifest.json::Haijun Code Plugin Manifest (7)` — `'HaijunCodePluginManifestCommandsSubtype0' flattens the property 'subtype_0', whose type does not serialize as an object; serde can flatten only a struct, an en…`
- `schemastore/host.json::JSON schema for Azure Functions host.json files (7)` — `the types with ids '6' and '88' are both named 'FunctionTimeout'`
- `schemastore/hws-config.json::Hardware Sentry configuration file (7)` — `value does not conform to the given schema`
- `schemastore/imgbotconfig.json::JSON Schema for configuration for ImgBot (7)` — `the value '""' does not fit the type '8': does not match the pattern '^/?([^/]+/)*[^/]+/?$'`
- `schemastore/jest.json::jest (7)` — `invalid schema for RootCoverageReportersItem_Array: unhandled array validation ArrayValidation {`
- `schemastore/jsconfig.json::JSON schema for a JavaScript project using TypeScript tooling (7)` — `'CompilerOptionsDefinitionCompilerOptionsJsxImportSource' flattens the property 'subtype_1', whose type does not serialize as an object; serde can flatten only …`
- `schemastore/jscpd.json::jscpd (7)` — `in 'Root', the Rust name 'baseline_from_ref' is used by more than one property`
- `schemastore/kestra-0.18.0.json::kestra-0.18.0 (7)` — `the value '3600' does not fit the type '1385': expected a string`
- `schemastore/kestra-0.18.1.json::kestra-0.18.1 (7)` — `the value '3600' does not fit the type '1385': expected a string`
- `schemastore/kestra-0.18.2.json::kestra-0.18.2 (7)` — `the value '3600' does not fit the type '1389': expected a string`
- … and 55 more

#### 🦀 `compile_fail` (1)

- `schemastore/monade-stack-config.json::Monade CLI Stack Configuration (7)` — `error[E0433]: cannot find 'MonadeCliStackConfigurationNginxInner' in 'super'`

#### 🚧 `false_reject` (11)

11 distinct first-line errors; most common:

- **1×** `test/aspire-8.0/AzureContainerApps.json: data did not match any variant of untagged enum RootResourcesValue`
- **1×** `test/aws-cdk-appconfig-featureflags-1.0.0/aws-example.json: data did not match any variant of untagged enum AttributeDefinitionConstraints`
- **1×** `test/azure-devops-extension-manifest-1.0/azure-devops-extension-manifest-sample.json: missing field 'path'`
- **1×** `test/azure-iot-edge-deployment-2.0/deployment.json: unknown field 'createOptions', expected 'image'`
- **1×** `test/azure-iot-edgeagent-deployment-1.1/deployment.json: unknown field 'createOptions', expected 'image'`

Per group:

- `schemastore/aspire-8.0.json::aspire-8.0 (7)` — `test/aspire-8.0/AzureContainerApps.json: data did not match any variant of untagged enum RootResourcesValue`
  - cases: test/aspire-8.0/AzureContainerApps.json (rejected), test/aspire-8.0/WithDockerfile.2.json (rejected), test/aspire-8.0/withdockerfile.json (rejected)
- `schemastore/aws-cdk-appconfig-featureflags-1.0.0.json::aws-cdk-appconfig-featureflags-1.0.0 (7)` — `test/aws-cdk-appconfig-featureflags-1.0.0/aws-example.json: data did not match any variant of untagged enum AttributeDefinitionConstraints`
  - cases: test/aws-cdk-appconfig-featureflags-1.0.0/aws-example.json (rejected)
- `schemastore/azure-devops-extension-manifest-1.0.json::azure-devops-extension-manifest-1.0 (7)` — `test/azure-devops-extension-manifest-1.0/azure-devops-extension-manifest-sample.json: missing field 'path'`
  - cases: test/azure-devops-extension-manifest-1.0/azure-devops-extension-manifest-sample.json (rejected)
- `schemastore/azure-iot-edge-deployment-2.0.json::JSON schema for Azure IoT Edge Deployment version 2.0 (7)` — `test/azure-iot-edge-deployment-2.0/deployment.json: unknown field 'createOptions', expected 'image'`
  - cases: test/azure-iot-edge-deployment-2.0/deployment.json (rejected)
- `schemastore/azure-iot-edgeagent-deployment-1.1.json::JSON schema for Azure IoT EdgeAgent Deployment version 1.1 (7)` — `test/azure-iot-edgeagent-deployment-1.1/deployment.json: unknown field 'createOptions', expected 'image'`
  - cases: test/azure-iot-edgeagent-deployment-1.1/deployment.json (rejected)
- `schemastore/bun-lock.json::Bun.lock file (7)` — `test/bun-lock/lockfile-v2.json: data did not match any variant of untagged enum BunLockFilePackageArray`
  - cases: test/bun-lock/lockfile-v2.json (rejected)
- `schemastore/debugsettings.json::JSON schema for the ASP.NET DebugSettings.json files. (7)` — `test/debugsettings/none.json: data did not match any variant of untagged enum Profile`
  - cases: test/debugsettings/none.json (rejected)
- `schemastore/emmet.json::Emmet Snippets (7)` — `test/emmet/emmet.json: unknown field 'css', expected 'variables'`
  - cases: test/emmet/emmet.json (rejected)
- `schemastore/glamour-style.json::Glamour style (7)` — `test/glamour-style/glamour-style.json: unknown field '_metadata', expected one of 'block_quote', 'code', 'code_block', 'definition_description', 'definition_lis…`
  - cases: test/glamour-style/glamour-style.json (rejected)
- `schemastore/mprocs-0.6.4.json::mprocs Configuration Schema (7)` — `test/mprocs-0.6.4/0004.yml: data did not match any variant of untagged enum ProcessConfiguration`
  - cases: test/mprocs-0.6.4/0004.yml (rejected)
- `schemastore/uds-bundle.json::uds-bundle (4)` — `test/uds-bundle/uds-bundle-exported-vars.yaml: invalid type: string "${COLOR}", expected a map`
  - cases: test/uds-bundle/uds-bundle-exported-vars.yaml (rejected), test/uds-bundle/uds-bundle-helm-overrides.yaml (rejected)

#### 🙈 `false_accept` (18)

18 distinct first-line errors; most common:

- **1×** `accepted 'negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json' though valid: false`
- **1×** `accepted 'negative_test/allstar-scorecard/invalid-sarif-type.yaml' though valid: false`
- **1×** `accepted 'negative_test/attw/incompatible-source.json' though valid: false`
- **1×** `accepted 'negative_test/bosh-deploy-config/exclude-only.yaml' though valid: false`
- **1×** `accepted 'negative_test/github-funding/custom-array-bad-format.json' though valid: false`

Per group:

- `schemastore/algovoi-compliance-receipt-v1.json::AlgoVoi Compliance Receipt v1 (7)` — `accepted 'negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json' though valid: false`
  - cases: negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json (accepted)
- `schemastore/allstar-scorecard.json::Allstar Scorecard policy configuration (7)` — `accepted 'negative_test/allstar-scorecard/invalid-sarif-type.yaml' though valid: false`
  - cases: negative_test/allstar-scorecard/invalid-sarif-type.yaml (accepted)
- `schemastore/attw.json::attw configuration (7)` — `accepted 'negative_test/attw/incompatible-source.json' though valid: false`
  - cases: negative_test/attw/incompatible-source.json (accepted)
- `schemastore/bosh-deploy-config.json::bosh-deploy-config (7)` — `accepted 'negative_test/bosh-deploy-config/exclude-only.yaml' though valid: false`
  - cases: negative_test/bosh-deploy-config/exclude-only.yaml (accepted), negative_test/bosh-deploy-config/include-and-exclude.yaml (accepted), negative_test/bosh-deploy-config/include-only.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-and-exclude.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-and-include.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-only.yaml (accepted), … and 1 more
- `schemastore/github-funding.json::GitHub Funding (7)` — `accepted 'negative_test/github-funding/custom-array-bad-format.json' though valid: false`
  - cases: negative_test/github-funding/custom-array-bad-format.json (accepted), negative_test/github-funding/custom-array-not-unique.json (accepted), negative_test/github-funding/custom-array-too-long.json (accepted), negative_test/github-funding/custom-array-too-short.json (accepted), negative_test/github-funding/custom-string-bad-format.json (accepted), negative_test/github-funding/github-array-empty-array.json (accepted), … and 2 more
- `schemastore/github-prompt.json::GitHub Models prompt file (7)` — `accepted 'negative_test/github-prompt/empty-messages.json' though valid: false`
  - cases: negative_test/github-prompt/empty-messages.json (accepted)
- `schemastore/global.json::JSON schema for the .NET global configuration file (7)` — `accepted 'negative_test/global/rollforward-requires-version.json' though valid: false`
  - cases: negative_test/global/rollforward-requires-version.json (accepted)
- `schemastore/hatch.json::Hatch (7)` — `accepted 'negative_test/hatch/both-dev-mode-dirs-and-exact.toml' though valid: false`
  - cases: negative_test/hatch/both-dev-mode-dirs-and-exact.toml (accepted), negative_test/hatch/both-vcs-and-static.toml (accepted), negative_test/hatch/try-redefining-pypi.toml (accepted)
- `schemastore/jsontron-0.1.json::Jsontron 0.1 (2020-12)` — `accepted 'negative_test/jsontron-0.1/rules-empty-array.json' though valid: false`
  - cases: negative_test/jsontron-0.1/rules-empty-array.json (accepted)
- `schemastore/jsontron-0.2.json::Jsontron 0.2 (2020-12)` — `accepted 'negative_test/jsontron-0.2/rules-empty-array.json' though valid: false`
  - cases: negative_test/jsontron-0.2/rules-empty-array.json (accepted)
- `schemastore/litertlm_manifest.json::litertlm deployment manifest (7)` — `accepted 'negative_test/litertlm_manifest/empty-backends.json' though valid: false`
  - cases: negative_test/litertlm_manifest/empty-backends.json (accepted)
- `schemastore/madge.json::Madge configuration (7)` — `accepted 'negative_test/madge/dependency-filter-wrong-value.json' though valid: false`
  - cases: negative_test/madge/dependency-filter-wrong-value.json (accepted), negative_test/madge/exclude-regexp-invalid.json (accepted)
- `schemastore/maestro-flow.json::Maestro Flow (7)` — `accepted 'negative_test/maestro-flow/invalid-multi-key-command.yaml' though valid: false`
  - cases: negative_test/maestro-flow/invalid-multi-key-command.yaml (accepted)
- `schemastore/mail-servers-config.json::Mail Servers Configuration (7)` — `accepted 'negative_test/mail-servers-config/empty-object.json' though valid: false`
  - cases: negative_test/mail-servers-config/empty-object.json (accepted)
- `schemastore/mikrotik-mcp.json::MikroTik MCP configuration (7)` — `accepted 'negative_test/mikrotik-mcp/invalid-address.json' though valid: false`
  - cases: negative_test/mikrotik-mcp/invalid-address.json (accepted), negative_test/mikrotik-mcp/invalid-approval-risk.json (accepted), negative_test/mikrotik-mcp/invalid-boolean.json (accepted), negative_test/mikrotik-mcp/invalid-credential-reference.json (accepted), negative_test/mikrotik-mcp/invalid-devices.json (accepted), negative_test/mikrotik-mcp/invalid-digest-hour.json (accepted), … and 6 more
- `schemastore/opensrm.json::OpenSRM (7)` — `accepted 'negative_test/opensrm/invalid-target.yaml' though valid: false`
  - cases: negative_test/opensrm/invalid-target.yaml (accepted)
- `schemastore/revola.json::Revola Configuration (7)` — `accepted 'negative_test/revola/preset.json' though valid: false`
  - cases: negative_test/revola/preset.json (accepted)
- `schemastore/sergen.json::Serenity Code Generator (sergen) Configuration (7)` — `accepted 'negative_test/sergen/unique-app-setting-files.json' though valid: false`
  - cases: negative_test/sergen/unique-app-setting-files.json (accepted), negative_test/sergen/unique-include-foreign-fields.json (accepted), negative_test/sergen/unique-remove-foreign-fields.json (accepted)

