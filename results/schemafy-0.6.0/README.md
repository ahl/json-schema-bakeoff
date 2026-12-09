# schemafy 0.6.0

The original Rust JSON Schema → serde generator, usually used through the
`schemafy!` macro. Its design center is a hand-written draft-4 schema you own:
walk `properties` and `definitions`, name a struct or alias for each, and
get out of the way. It models structure only, so validation keywords vanish
and anything that isn't a plain object graph panics. The last release
(0.6.0) is from October 2021.

_generated 2026-12-09T07:12:58Z_

**126 of 540 standard groups pass (23.3%)**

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
| 126 | 205 | 3 | 3 | 0 | 43 | 53 | 107 | 540 | 23.3% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 778 | 1149 | 67.7% | 1664 | 46.8% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| additionalProperties.json | 2 | 6 | 0 | 1 | 0 | 0 | 0 | 0 | 9 | 🤪🙈🙈🙈✅🙈✅🙈🙈 |
| allOf.json | 3 | 6 | 0 | 0 | 0 | 0 | 3 | 0 | 12 | ✅🙈🙈❌❌❌✅✅🙈🙈🙈🙈 |
| anchor-legacy.json | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 9 | 14 | 🤯🦀🤯🦀🤯🦀🦀🦀🤯🤯🤯🤯🤯🤯 |
| anchor.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 8 | 9 | 🤯🤯🤯🤯🤯🦀🤯🤯🤯 |
| anyOf.json | 1 | 4 | 0 | 0 | 0 | 0 | 3 | 0 | 8 | 🙈🙈❌❌❌🙈✅🙈 |
| boolean_schema.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| const.json | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 17 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| contains.json | 5 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 🙈🙈🙈🙈🙈🙈✅✅🙈🙈🙈🙈🙈✅✅🙈✅🙈🙈🙈🙈 |
| content.json | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | ✅✅✅✅ |
| default.json | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅🙈 |
| dependentRequired.json | 2 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈✅✅🙈🙈🙈🙈 |
| dependentSchemas.json | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈🙈🙈🙈🙈🙈🙈 |
| dynamicRef.json | 0 | 5 | 0 | 0 | 0 | 2 | 0 | 14 | 21 | 🙈🤯🤯🤯🙈🤯🤯🤯🤯🤯🦀🤯🙈🦀🤯🤯🤯🤯🤯🙈🙈 |
| enum.json | 3 | 2 | 0 | 0 | 0 | 1 | 0 | 11 | 17 | 🤯🤯🤯🙈🦀🤯🤯🤯🤯🤯🤯🤯🤯✅🙈✅✅ |
| format-date-time.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-date.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-duration.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-email.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-hostname.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-idn-email.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-idn-hostname.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-ipv4.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-ipv6.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-iri-reference.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-iri.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-json-pointer.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-regex.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-relative-json-pointer.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-time.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-unknown.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| format-uri-reference.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-uri-template.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-uri.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| format-uuid.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| id-legacy.json | 12 | 3 | 0 | 0 | 0 | 11 | 0 | 14 | 40 | 🙈🦀🦀🦀🦀🤯🦀🤯🤯🤯🤯🤯🦀🦀🦀🦀✅✅✅✅✅✅✅✅✅✅🤯🦀🙈✅🙈✅🤯🦀🤯🤯🤯🤯🤯🤯 |
| id.json | 0 | 1 | 0 | 0 | 0 | 11 | 0 | 13 | 25 | 🙈🦀🦀🤯🤯🤯🤯🤯🤯🦀🦀🦀🦀🦀🦀🦀🦀🤯🤯🤯🤯🦀🤯🤯🤯 |
| if-then-else.json | 4 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | ✅✅✅🙈🙈🙈✅🙈🙈🙈🙈🙈 |
| infinite-loop-detection-legacy.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| infinite-loop-detection.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| items.json | 9 | 12 | 0 | 0 | 0 | 1 | 6 | 0 | 28 | 🙈🙈🙈❌❌🙈❌❌🦀🙈✅✅✅✅🙈✅❌🙈✅✅✅🙈🙈🙈🙈❌🙈✅ |
| maxItems.json | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 🙈❌ |
| maxLength.json | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 🙈❌ |
| maxProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 3 | 🙈❌🙈 |
| maximum.json | 0 | 4 | 0 | 0 | 0 | 0 | 1 | 0 | 5 | 🙈🙈🙈🙈❌ |
| minItems.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minLength.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minimum.json | 0 | 4 | 0 | 0 | 0 | 0 | 1 | 0 | 5 | 🙈🙈🙈🙈❌ |
| multipleOf.json | 2 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈🙈✅✅ |
| not.json | 1 | 5 | 0 | 0 | 0 | 0 | 3 | 0 | 9 | 🙈🙈🙈🙈🙈❌❌✅❌ |
| oneOf.json | 0 | 7 | 0 | 0 | 0 | 0 | 4 | 0 | 11 | 🙈🙈❌❌❌❌🙈🙈🙈🙈🙈 |
| pattern.json | 1 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈✅🙈🙈 |
| patternProperties.json | 1 | 4 | 0 | 0 | 0 | 0 | 1 | 0 | 6 | 🙈🙈🙈❌✅🙈 |
| properties.json | 1 | 1 | 1 | 1 | 0 | 1 | 1 | 0 | 6 | 🚧🙈❌🦀✅🤪 |
| propertyNames.json | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈✅🙈🙈🙈 |
| recursiveRef.json | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 5 | 10 | 🙈🤯🤯🤯🤯🙈🙈🙈🙈🤯 |
| ref-legacy.json | 3 | 1 | 0 | 0 | 0 | 3 | 2 | 5 | 14 | 🙈🦀✅✅✅🤯❌❌🦀🤯🤯🤯🦀🤯 |
| ref.json | 1 | 1 | 0 | 1 | 0 | 6 | 0 | 14 | 23 | 🤪🦀🙈🦀🤯🦀✅🦀🤯🤯🤯🤯🦀🤯🤯🤯🤯🤯🤯🤯🤯🦀🤯 |
| required.json | 2 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 5 | 🚧✅✅🙈🙈 |
| type.json | 7 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 12 | ✅🚧✅✅✅✅✅🙈✅🙈🙈🙈 |
| unevaluatedItems.json | 8 | 22 | 0 | 0 | 0 | 0 | 12 | 5 | 47 | ✅🙈🙈✅🙈🙈❌✅🙈🙈🙈❌🙈❌❌✅✅✅🙈❌🙈❌🙈❌🙈🙈❌🤯🤯🤯🤯🤯❌🙈❌🙈❌🙈🙈🙈🙈✅✅🙈🙈🙈❌ |
| unevaluatedProperties.json | 6 | 23 | 0 | 0 | 0 | 0 | 7 | 9 | 45 | ✅🙈🙈🙈🙈✅✅🙈🤯🤯🤯🙈🙈🙈🙈🙈🙈🙈❌🤯🤯🤯🤯❌❌🤯✅🤯🙈🙈🙈🙈❌❌🙈❌❌✅✅🙈🙈🙈🙈🙈🙈 |
| uniqueItems.json | 3 | 5 | 0 | 0 | 0 | 0 | 2 | 0 | 10 | 🙈✅🙈🙈❌🙈✅✅❌🙈 |
| vocabulary.json | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 4 | ❌✅❌✅ |
| **Total** | **126** | **205** | **3** | **3** | **0** | **43** | **53** | **107** | **540** |  |

### Failures

#### 🤯 `generation_panic` (107)

64 distinct first-line errors; most common:

- **6×** `Expected definition: '#/$defs/bar' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **5×** `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **5×** `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- **4×** `Expected definition: '#/$defs/myobject' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **3×** `Expected definition: 'extendible-dynamic-ref.json' extendible-dynamic-ref.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`

Per group:

- `anchor-legacy.json::Location-independent identifier (7)` — `Expected definition: '#foo' #foo at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (7)` — `Expected definition: 'http://localhost:1234/nested.json#foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (7)` — `Expected definition: 'https://example.com/schema-with-anchor#foo' https: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor-legacy.json::anchor within remote ref (7)` — `Expected definition: 'http://localhost:1234/locationIndependentIdentifier.json#foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor-legacy.json::anchor within remote ref (id) (4)` — `Expected definition: 'http://localhost:1234/locationIndependentIdentifier.json#foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor-legacy.json::Location-independent identifier in remote ref (7)` — `Expected definition: 'http://localhost:1234/locationIndependentIdentifier.json#/definitions/refToInteger' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor-legacy.json::Location-independent identifier in remote ref (id) (4)` — `Expected definition: 'http://localhost:1234/locationIndependentIdentifier.json#/definitions/refToInteger' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (7)` — `Expected definition: 'http://localhost:1234/detached-ref.json#/definitions/foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (id) (4)` — `Expected definition: 'http://localhost:1234/detached-ref.json#/definitions/foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor.json::Location-independent identifier (2020-12)` — `Expected definition: '#foo' #foo at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor.json::Location-independent identifier with absolute URI (2020-12)` — `Expected definition: 'http://localhost:1234/bar#foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor.json::Location-independent identifier with base URI change in subschema (2020-12)` — `Expected definition: 'http://localhost:1234/nested.json#foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor.json::same $anchor with different base uri (2020-12)` — `Expected definition: 'child1#my_anchor' child1#my_anchor at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor.json::Reference an anchor with a non-relative URI (2020-12)` — `Expected definition: 'https://example.com/schema-with-anchor#foo' https: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor.json::anchor within remote ref (2020-12)` — `Expected definition: 'http://localhost:1234/locationIndependentIdentifier.json#foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor.json::Location-independent identifier in remote ref (2020-12)` — `Expected definition: 'http://localhost:1234/locationIndependentIdentifier.json#/$defs/refToInteger' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `anchor.json::$ref to $ref finds detached $anchor (2020-12)` — `Expected definition: 'http://localhost:1234/detached-ref.json#/$defs/foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (2020) (2020-12)` — `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (2020) (2020-12)` — `Expected definition: 'intermediate-scope' intermediate-scope at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (2020) (2020-12)` — `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (2020) (2020-12)` — `Expected definition: 'tree.json' tree.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (2020) (2020-12)` — `Expected definition: 'extendible-dynamic-ref.json' extendible-dynamic-ref.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (2020) (2020-12)` — `Expected definition: 'extendible-dynamic-ref.json' extendible-dynamic-ref.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (2020) (2020-12)` — `Expected definition: 'extendible-dynamic-ref.json' extendible-dynamic-ref.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (2020) (2020-12)` — `Expected definition: 'http://localhost:1234/detached-dynamicref.json#/$defs/foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (2020) (2020-12)` — `Expected definition: 'first#/$defs/stuff' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::A $dynamicRef without anchor in fragment behaves identical to $ref (2020-12)` — `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::A $dynamicRef without a matching $dynamicAnchor in the same schema resource behaves like a normal $ref to $anchor (2020-12)` — `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::A $dynamicRef with a non-matching $dynamicAnchor in the same schema resource behaves like a normal $ref to $anchor (2020-12)` — `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::A $dynamicRef that initially resolves to a schema with a matching $dynamicAnchor resolves to the first $dynamicAnchor in the dynamic scope (2020-12)` — `Expected definition: 'extended' extended at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::A $dynamicRef that initially resolves to a schema without a matching $dynamicAnchor behaves like a normal $ref to $anchor (2020-12)` — `Expected definition: 'extended' extended at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `enum.json::simple enum validation (2020-12)` — `Expected string for enum got '1' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::heterogeneous enum validation (2020-12)` — `Expected string for enum got '6' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::heterogeneous enum-with-null validation (2020-12)` — `Expected string for enum got '6' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::enum with false does not match 0 (2020-12)` — `Expected string for enum got 'false' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::enum with [false] does not match [0] (2020-12)` — `Expected string for enum got '[false]' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::enum with true does not match 1 (2020-12)` — `Expected string for enum got 'true' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::enum with [true] does not match [1] (2020-12)` — `Expected string for enum got '[true]' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::enum with 0 does not match false (2020-12)` — `Expected string for enum got '0' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::enum with [0] does not match [false] (2020-12)` — `Expected string for enum got '[0]' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::enum with 1 does not match true (2020-12)` — `Expected string for enum got '1' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `enum.json::enum with [1] does not match [true] (2020-12)` — `Expected string for enum got '[1]' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `id-legacy.json::$ref prevents a sibling $id from changing the base uri (7)` — `Expected definition: 'foo.json' foo.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `id-legacy.json::refs with relative uris and defs (7)` — `Expected definition: 'schema-relative-uri-defs2.json' schema-relative-uri-defs2.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `id-legacy.json::refs with relative uris and defs (id) (4)` — `Expected definition: 'schema-relative-uri-defs2.json' schema-relative-uri-defs2.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `id-legacy.json::relative refs with absolute uris and defs (7)` — `Expected definition: 'schema-refs-absolute-uris-defs2.json' schema-refs-absolute-uris-defs2.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `id-legacy.json::relative refs with absolute uris and defs (id) (4)` — `Expected definition: 'schema-refs-absolute-uris-defs2.json' schema-refs-absolute-uris-defs2.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `id-legacy.json::$id must be resolved against nearest parent, not just immediate parent (7)` — `Expected definition: 'http://example.com/b/d.json' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `id-legacy.json::ref with absolute-path-reference (7)` — `Expected definition: '/absref/foobar.json'  at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `id-legacy.json::URN ref with nested pointer ref (7)` — `Expected definition: '#/definitions/bar' bar at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- … and 57 more

#### ❌ `generation_error` (53)

7 distinct first-line errors; most common:

- **29×** `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- **10×** `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- **6×** `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected one or many`
- **3×** `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected one or many`
- **3×** `schema did not parse as schemafy_lib::Schema: invalid type: floating point '2.0', expected i64`

Per group:

- `allOf.json::allOf with boolean schemas, all true (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `allOf.json::allOf with boolean schemas, some false (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `allOf.json::allOf with boolean schemas, all false (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `anyOf.json::anyOf with boolean schemas, all true (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `anyOf.json::anyOf with boolean schemas, some true (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `anyOf.json::anyOf with boolean schemas, all false (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `boolean_schema.json::boolean schema 'true' (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `boolean_schema.json::boolean schema 'false' (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `items.json::items with boolean schema (true) (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected one or many`
- `items.json::items with boolean schema (false) (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected one or many`
- `items.json::items as array with boolean schemas (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `items.json::items and subitems (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected one or many`
- `items.json::prefixItems with no additional items permitted (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected one or many`
- `items.json::prefixItems with heterogeneous array (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected one or many`
- `maxItems.json::maxItems validation with a decimal (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: floating point '2.0', expected i64`
- `maxLength.json::maxLength validation with a decimal (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: floating point '2.0', expected i64`
- `maxProperties.json::maxProperties validation with a decimal (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: floating point '2.0', expected i64`
- `maximum.json::exclusiveMaximum validation (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: floating point '3.0', expected a boolean`
- `minimum.json::exclusiveMinimum validation (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: floating point '1.1', expected a boolean`
- `not.json::forbid everything with boolean schema true (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `not.json::allow everything with boolean schema false (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `not.json::collect annotations inside a 'not', even if collection is disabled (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `oneOf.json::oneOf with boolean schemas, all true (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `oneOf.json::oneOf with boolean schemas, one true (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `oneOf.json::oneOf with boolean schemas, more than one true (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `oneOf.json::oneOf with boolean schemas, all false (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `patternProperties.json::patternProperties with boolean schemas (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `properties.json::properties with boolean schema (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `ref-legacy.json::$ref to boolean schema true (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `ref-legacy.json::$ref to boolean schema false (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `unevaluatedItems.json::unevaluatedItems with items and prefixItems (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected one or many`
- `unevaluatedItems.json::unevaluatedItems with nested tuple (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::unevaluatedItems with nested items (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::unevaluatedItems with nested prefixItems and items (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected one or many`
- `unevaluatedItems.json::unevaluatedItems with anyOf (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::unevaluatedItems with oneOf (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::unevaluatedItems with not (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::unevaluatedItems with boolean schemas (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::unevaluatedItems with $recursiveRef (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::unevaluatedItems can't see inside cousins (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::item is evaluated in an uncle schema to unevaluatedItems (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedItems.json::Evaluated items collection needs to consider instance location (2019-09)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedProperties.json::unevaluatedProperties with boolean schemas (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedProperties.json::unevaluatedProperties can't see inside cousins (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedProperties.json::unevaluatedProperties can't see inside cousins (reverse order) (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedProperties.json::in-place applicator siblings, allOf has unevaluated (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedProperties.json::in-place applicator siblings, anyOf has unevaluated (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedProperties.json::unevaluatedProperties + ref inside allOf / oneOf (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `unevaluatedProperties.json::dynamic evaluation inside nested refs (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `uniqueItems.json::uniqueItems with prefixItems and items=false (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected one or many`
- … and 3 more

#### 🦀 `compile_fail` (43)

22 distinct first-line errors; most common:

- **6×** `error[E0425]: cannot find type 'Bar' in this scope`
- **4×** `error[E0425]: cannot find type 'Baz' in this scope`
- **4×** `error[E0425]: cannot find type 'FolderIntegerJson' in this scope`
- **4×** `error[E0425]: cannot find type 'Foo' in this scope`
- **3×** `error[E0425]: cannot find type 'Something' in this scope`

Per group:

- `anchor-legacy.json::Location-independent identifier (id) (4)` — `error[E0425]: cannot find type 'Foo' in this scope`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (id) (4)` — `error[E0425]: cannot find type 'Foo' in this scope`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (id) (4)` — `error[E0425]: cannot find type 'Foo' in this scope`
- `anchor-legacy.json::URN base URI with URN and anchor ref (7)` — `error[E0425]: cannot find type 'Something' in this scope`
- `anchor-legacy.json::URN base URI with URN and anchor ref (id) (4)` — `error[E0425]: cannot find type 'Something' in this scope`
- `anchor.json::URN base URI with URN and anchor ref (2020-12)` — `error[E0425]: cannot find type 'Something' in this scope`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (2020) (2020-12)` — `error[E0425]: cannot find type 'Item' in this scope`
- `dynamicRef.json::A $ref to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (2020-12)` — `error[E0425]: cannot find type 'Items' in this scope`
- `enum.json::enum with escaped characters (2020-12)` — `error[E0428]: the name 'FooBar' is defined multiple times`
- `id-legacy.json::base URI change - change folder (7)` — `error[E0425]: cannot find type 'FolderIntegerJson' in this scope`
- `id-legacy.json::base URI change - change folder (id) (4)` — `error[E0425]: cannot find type 'FolderIntegerJson' in this scope`
- `id-legacy.json::base URI change - change folder in subschema (7)` — `error[E0425]: cannot find type 'FolderIntegerJson' in this scope`
- `id-legacy.json::base URI change - change folder in subschema (id) (4)` — `error[E0425]: cannot find type 'FolderIntegerJson' in this scope`
- `id-legacy.json::$ref prevents a sibling id from changing the base uri (4)` — `error[E0425]: cannot find type 'FooJson' in this scope`
- `id-legacy.json::id must be resolved against nearest parent, not just immediate parent (4)` — `error[E0425]: cannot find type 'DJson' in this scope`
- `id-legacy.json::simple URN base URI with $ref via the URN (id) (4)` — `error[E0425]: cannot find type 'UrnUuidDeadbeef1234FfffFfff4321Feebdaed' in this scope`
- `id-legacy.json::simple tag URI base URI with $ref via the tag URI (id) (4)` — `error[E0425]: cannot find type 'Baz' in this scope`
- `id-legacy.json::simple base URI using an arbitrary URI scheme with $ref to that URI (id) (4)` — `error[E0425]: cannot find type 'Baz' in this scope`
- `id-legacy.json::ref with absolute-path-reference (id) (4)` — `error[E0425]: cannot find type 'FoobarJson' in this scope`
- `id-legacy.json::URN ref with nested pointer ref (id) (4)` — `error[E0425]: cannot find type 'UrnUuidDeadbeef4321FfffFfff1234Feebdaed' in this scope`
- `id.json::base URI change - change folder (2020-12)` — `error[E0107]: missing generics for enum 'std::option::Option'`
- `id.json::base URI change - change folder in subschema (2020-12)` — `error[E0425]: cannot find type 'Bar' in this scope`
- `id.json::simple URN base URI with $ref via the URN (2020-12)` — `error[E0425]: cannot find type 'UrnUuidDeadbeef1234FfffFfff4321Feebdaed' in this scope`
- `id.json::simple tag URI base URI with $ref via the tag URI (2020-12)` — `error[E0425]: cannot find type 'Baz' in this scope`
- `id.json::simple base URI using an arbitrary URI scheme with $ref to that URI (2020-12)` — `error[E0425]: cannot find type 'Baz' in this scope`
- `id.json::simple URN base URI with JSON pointer (2020-12)` — `error[E0425]: cannot find type 'Bar' in this scope`
- `id.json::URN base URI with NSS (2020-12)` — `error[E0425]: cannot find type 'Bar' in this scope`
- `id.json::URN base URI with r-component (2020-12)` — `error[E0425]: cannot find type 'Bar' in this scope`
- `id.json::URN base URI with q-component (2020-12)` — `error[E0425]: cannot find type 'Bar' in this scope`
- `id.json::URN base URI with URN and JSON pointer ref (2020-12)` — `error[E0425]: cannot find type 'Bar' in this scope`
- `id.json::retrieved nested refs resolve relative to their URI not $id (2020-12)` — `error[E0425]: cannot find type 'FooRefStringJson' in this scope`
- `infinite-loop-detection.json::evaluating the same schema location against the same data location twice is not a sign of an infinite loop (2020-12)` — `error[E0425]: cannot find type 'Int' in this scope`
- `items.json::items and subitems (2019) (2019-09)` — `error[E0425]: cannot find type 'Item' in this scope`
- `properties.json::properties with escaped characters (2020-12)` — `error[E0124]: field 'foo_bar' is already declared`
- `ref-legacy.json::escaped pointer ref (7)` — `error[E0425]: cannot find type 'Percent25Field' in this scope`
- `ref-legacy.json::refs with quote (7)` — `error[E0425]: cannot find type 'Foo22Bar' in this scope`
- `ref-legacy.json::root ref in remote ref (7)` — `error[E0425]: cannot find type 'OrNull' in this scope`
- `ref.json::relative pointer ref to object (2020-12)` — `error[E0425]: cannot find type 'Foo' in this scope`
- `ref.json::escaped pointer ref (2020-12)` — `error[E0425]: cannot find type 'Percent25Field' in this scope`
- `ref.json::ref applies alongside sibling keywords (2020-12)` — `error[E0425]: cannot find type 'Reffed' in this scope`
- `ref.json::property named $ref, containing an actual $ref (2020-12)` — `error[E0425]: cannot find type 'IsString' in this scope`
- `ref.json::refs with quote (2020-12)` — `error[E0425]: cannot find type 'Foo22Bar' in this scope`
- `ref.json::root ref in remote ref (2020-12)` — `error[E0425]: cannot find type 'OrNull' in this scope`

#### 🤪 `mixed` (3)

- `additionalProperties.json::additionalProperties being false does not allow other properties (2020-12)` — `accepted 'an additional property is invalid' though valid: false`
  - cases: an additional property is invalid (accepted), ignores arrays (rejected), ignores strings (rejected), ignores other non-objects (rejected)
- `properties.json::properties whose names are Javascript object property names (2020-12)` — `ignores arrays: invalid length 0, expected struct Root with 3 elements`
  - cases: ignores arrays (rejected), ignores other non-objects (rejected), toString not valid (accepted)
- `ref.json::root pointer ref (2020-12)` — `match: invalid type: boolean 'false', expected struct Root`
  - cases: match (rejected), recursive match (rejected), mismatch (accepted), recursive mismatch (accepted)

#### 🚧 `false_reject` (3)

- `properties.json::object properties validation (2020-12)` — `ignores arrays: invalid length 0, expected struct Root with 2 elements`
  - cases: ignores arrays (rejected), ignores other non-objects (rejected)
- `required.json::required validation (2020-12)` — `ignores arrays: invalid length 0, expected struct Root with 2 elements`
  - cases: ignores arrays (rejected), ignores strings (rejected), ignores other non-objects (rejected), ignores null (rejected), ignores boolean (rejected)
- `type.json::integer type matches integers (6) (2020-12)` — `a float with zero fractional part is an integer: invalid type: floating point '1.0', expected i64`
  - cases: a float with zero fractional part is an integer (rejected)

#### 🙈 `false_accept` (205)

139 distinct first-line errors; most common:

- **6×** `accepted 'too short is invalid' though valid: false`
- **6×** `accepted 'with unevaluated items' though valid: false`
- **6×** `accepted 'with unevaluated properties' though valid: false`
- **5×** `accepted 'empty data' though valid: false`
- **4×** `accepted 'missing dependency' though valid: false`

Per group:

- `additionalProperties.json::non-ASCII pattern with additionalProperties (2020-12)` — `accepted 'not matching the pattern is invalid' though valid: false`
  - cases: not matching the pattern is invalid (accepted)
- `additionalProperties.json::additionalProperties with schema (2020-12)` — `accepted 'an additional invalid property is invalid' though valid: false`
  - cases: an additional invalid property is invalid (accepted)
- `additionalProperties.json::additionalProperties can exist by itself (2020-12)` — `accepted 'an additional invalid property is invalid' though valid: false`
  - cases: an additional invalid property is invalid (accepted)
- `additionalProperties.json::additionalProperties does not look in applicators (2020-12)` — `accepted 'properties defined in allOf are not examined' though valid: false`
  - cases: properties defined in allOf are not examined (accepted)
- `additionalProperties.json::additionalProperties with propertyNames (2020-12)` — `accepted 'Valid against propertyNames, but not additionalProperties' though valid: false`
  - cases: Valid against propertyNames, but not additionalProperties (accepted)
- `additionalProperties.json::dependentSchemas with additionalProperties (2020-12)` — `accepted 'additionalProperties doesn't consider dependentSchemas' though valid: false`
  - cases: additionalProperties doesn't consider dependentSchemas (accepted), additionalProperties can't see bar (accepted), additionalProperties can't see bar even when foo2 is present (accepted)
- `allOf.json::allOf with base schema (2020-12)` — `accepted 'mismatch base schema' though valid: false`
  - cases: mismatch base schema (accepted)
- `allOf.json::allOf simple types (2020-12)` — `accepted 'mismatch one' though valid: false`
  - cases: mismatch one (accepted)
- `allOf.json::allOf with the first empty schema (2020-12)` — `accepted 'string is invalid' though valid: false`
  - cases: string is invalid (accepted)
- `allOf.json::allOf with the last empty schema (2020-12)` — `accepted 'string is invalid' though valid: false`
  - cases: string is invalid (accepted)
- `allOf.json::nested allOf, to check validation semantics (2020-12)` — `accepted 'anything non-null is invalid' though valid: false`
  - cases: anything non-null is invalid (accepted)
- `allOf.json::allOf combined with anyOf, oneOf (2020-12)` — `accepted 'allOf: false, anyOf: false, oneOf: false' though valid: false`
  - cases: allOf: false, anyOf: false, oneOf: false (accepted), allOf: false, anyOf: false, oneOf: true (accepted), allOf: false, anyOf: true, oneOf: false (accepted), allOf: false, anyOf: true, oneOf: true (accepted), allOf: true, anyOf: false, oneOf: false (accepted), allOf: true, anyOf: false, oneOf: true (accepted), … and 1 more
- `anyOf.json::anyOf (2020-12)` — `accepted 'neither anyOf valid' though valid: false`
  - cases: neither anyOf valid (accepted)
- `anyOf.json::anyOf with base schema (2020-12)` — `accepted 'mismatch base schema' though valid: false`
  - cases: mismatch base schema (accepted), both anyOf invalid (accepted)
- `anyOf.json::anyOf complex types (2020-12)` — `accepted 'neither anyOf valid (complex)' though valid: false`
  - cases: neither anyOf valid (complex) (accepted)
- `anyOf.json::nested anyOf, to check validation semantics (2020-12)` — `accepted 'anything non-null is invalid' though valid: false`
  - cases: anything non-null is invalid (accepted)
- `const.json::const validation (2020-12)` — `accepted 'another value is invalid' though valid: false`
  - cases: another value is invalid (accepted), another type is invalid (accepted)
- `const.json::const with object (2020-12)` — `accepted 'another object is invalid' though valid: false`
  - cases: another object is invalid (accepted), another type is invalid (accepted)
- `const.json::const with array (2020-12)` — `accepted 'another array item is invalid' though valid: false`
  - cases: another array item is invalid (accepted), array with additional items is invalid (accepted)
- `const.json::const with null (2020-12)` — `accepted 'not null is invalid' though valid: false`
  - cases: not null is invalid (accepted)
- `const.json::const with false does not match 0 (2020-12)` — `accepted 'integer zero is invalid' though valid: false`
  - cases: integer zero is invalid (accepted), float zero is invalid (accepted)
- `const.json::const with true does not match 1 (2020-12)` — `accepted 'integer one is invalid' though valid: false`
  - cases: integer one is invalid (accepted), float one is invalid (accepted)
- `const.json::const with [false] does not match [0] (2020-12)` — `accepted '[0] is invalid' though valid: false`
  - cases: [0] is invalid (accepted), [0.0] is invalid (accepted)
- `const.json::const with [true] does not match [1] (2020-12)` — `accepted '[1] is invalid' though valid: false`
  - cases: [1] is invalid (accepted), [1.0] is invalid (accepted)
- `const.json::const with {"a": false} does not match {"a": 0} (2020-12)` — `accepted '{"a": 0} is invalid' though valid: false`
  - cases: {"a": 0} is invalid (accepted), {"a": 0.0} is invalid (accepted)
- `const.json::const with {"a": true} does not match {"a": 1} (2020-12)` — `accepted '{"a": 1} is invalid' though valid: false`
  - cases: {"a": 1} is invalid (accepted), {"a": 1.0} is invalid (accepted)
- `const.json::const with 0 does not match other zero-like types (2020-12)` — `accepted 'false is invalid' though valid: false`
  - cases: false is invalid (accepted), empty object is invalid (accepted), empty array is invalid (accepted), empty string is invalid (accepted)
- `const.json::const with 1 does not match true (2020-12)` — `accepted 'true is invalid' though valid: false`
  - cases: true is invalid (accepted)
- `const.json::const with -2.0 matches integer and float types (2020-12)` — `accepted 'integer 2 is invalid' though valid: false`
  - cases: integer 2 is invalid (accepted), float 2.0 is invalid (accepted), float -2.00001 is invalid (accepted)
- `const.json::float and integers are equal up to 64-bit representation limits (2020-12)` — `accepted 'integer minus one is invalid' though valid: false`
  - cases: integer minus one is invalid (accepted), float minus one is invalid (accepted)
- `const.json::nul characters in strings (2020-12)` — `accepted 'do not match string lacking nul' though valid: false`
  - cases: do not match string lacking nul (accepted)
- `const.json::characters with the same visual representation but different codepoint (2020-12)` — `accepted 'character looks the same but uses a different codepoint' though valid: false`
  - cases: character looks the same but uses a different codepoint (accepted)
- `const.json::characters with the same visual representation, but different number of codepoints (2020-12)` — `accepted 'character looks the same but uses combining marks' though valid: false`
  - cases: character looks the same but uses combining marks (accepted)
- `contains.json::contains keyword validation (2020-12)` — `accepted 'array without items matching schema is invalid' though valid: false`
  - cases: array without items matching schema is invalid (accepted), empty array is invalid (accepted)
- `contains.json::contains keyword with const keyword (2020-12)` — `accepted 'array without item 5 is invalid' though valid: false`
  - cases: array without item 5 is invalid (accepted)
- `contains.json::contains keyword with boolean schema true (2020-12)` — `accepted 'empty array is invalid' though valid: false`
  - cases: empty array is invalid (accepted)
- `contains.json::contains keyword with boolean schema false (2020-12)` — `accepted 'any non-empty array is invalid' though valid: false`
  - cases: any non-empty array is invalid (accepted), empty array is invalid (accepted)
- `contains.json::items + contains (2020-12)` — `accepted 'matches items, does not match contains' though valid: false`
  - cases: matches items, does not match contains (accepted), does not match items, matches contains (accepted), matches neither items nor contains (accepted)
- `contains.json::contains with false if subschema (2020-12)` — `accepted 'empty array is invalid' though valid: false`
  - cases: empty array is invalid (accepted)
- `contains.json::minContains=1 with contains (2020-12)` — `accepted 'empty data' though valid: false`
  - cases: empty data (accepted), no elements match (accepted)
- `contains.json::minContains=2 with contains (2020-12)` — `accepted 'empty data' though valid: false`
  - cases: empty data (accepted), all elements match, invalid minContains (accepted), some elements match, invalid minContains (accepted)
- `contains.json::minContains=2 with contains with a decimal value (2020-12)` — `accepted 'one element matches, invalid minContains' though valid: false`
  - cases: one element matches, invalid minContains (accepted)
- `contains.json::maxContains = minContains (2020-12)` — `accepted 'empty data' though valid: false`
  - cases: empty data (accepted), all elements match, invalid minContains (accepted), all elements match, invalid maxContains (accepted)
- `contains.json::maxContains < minContains (2020-12)` — `accepted 'empty data' though valid: false`
  - cases: empty data (accepted), invalid minContains (accepted), invalid maxContains (accepted), invalid maxContains and minContains (accepted)
- `contains.json::minContains = 0 with maxContains (2020-12)` — `accepted 'too many' though valid: false`
  - cases: too many (accepted)
- `contains.json::maxContains with contains (2020-12)` — `accepted 'empty data' though valid: false`
  - cases: empty data (accepted), all elements match, invalid maxContains (accepted), some elements match, invalid maxContains (accepted)
- `contains.json::maxContains with contains, value with a decimal (2020-12)` — `accepted 'too many elements match, invalid maxContains' though valid: false`
  - cases: too many elements match, invalid maxContains (accepted)
- `contains.json::minContains < maxContains (2020-12)` — `accepted 'actual < minContains < maxContains' though valid: false`
  - cases: actual < minContains < maxContains (accepted), minContains < maxContains < actual (accepted)
- `contains.json::maxContains = 0 with minContains = 0 (2020-12)` — `accepted 'one matching item' though valid: false`
  - cases: one matching item (accepted)
- `default.json::the default keyword does not do anything if the property is missing (2020-12)` — `accepted 'an explicit property value is checked against maximum (failing)' though valid: false`
  - cases: an explicit property value is checked against maximum (failing) (accepted)
- … and 155 more

## Optional

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 | 67 | 1 | 0 | 0 | 5 | 4 | 11 | 98 | 10.2% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 385 | 957 | 40.2% | 1006 | 38.3% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| format-date-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-date.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-duration.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-email.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| format-hostname.json | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 🙈✅🙈 |
| format-idn-email.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-idn-hostname.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| format-ipv4.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-ipv6.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-iri-reference.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-iri.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-json-pointer.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-regex.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-relative-json-pointer.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-uri-reference.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-uri-template.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-uri.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-uuid.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/bignum.json | 3 | 7 | 1 | 0 | 0 | 0 | 2 | 1 | 14 | 🚧✅✅🙈🙈❌🙈🙈❌🤯🙈✅🙈🙈 |
| optional/content.json | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 🙈🙈🙈 |
| optional/cross-draft.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 4 | ❌🤯❌🤯 |
| optional/dependencies-compatibility.json | 1 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 🙈✅🙈🙈🙈🙈🙈 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| optional/ecmascript-regex.json | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 20 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| optional/float-overflow.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| optional/format-assertion.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| optional/format-regex.json | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈✅✅✅ |
| optional/format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/non-bmp-regex.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| optional/non-schemas.json | 0 | 1 | 0 | 0 | 0 | 4 | 0 | 8 | 13 | 🤯🤯🤯🤯🙈🤯🤯🤯🦀🦀🦀🤯🦀 |
| optional/zero-terminated-floats.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| **Total** | **10** | **67** | **1** | **0** | **0** | **5** | **4** | **11** | **98** |  |

### Failures

#### 🤯 `generation_panic` (11)

11 distinct first-line errors; most common:

- **1×** `Expected definition: '#/$defs/anchor_in_enum' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **1×** `Expected definition: '#/$defs/id_in_enum' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **1×** `Expected definition: '#/$defs/id_in_unknown0' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **1×** `Expected definition: '#/examples/0' examples at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **1×** `Expected definition: 'http://localhost:1234/draft2019-09/ignore-prefixItems.json' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`

Per group:

- `optional/bignum.json::enum comparison with high precision (2020-12)` — `Expected string for enum got '0.12345678912345678' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2020) (2019-09)` — `Expected definition: 'http://localhost:1234/draft2020-12/prefixItems.json' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (2019) (2020-12)` — `Expected definition: 'http://localhost:1234/draft2019-09/ignore-prefixItems.json' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/$defs) (2020-12)` — `Expected definition: '#/$defs/id_in_enum' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/definitions) (7)` — `Expected string for enum got '{"$id":"https://localhost:1234/id/my_identifier.json","type":"null"}' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `optional/non-schemas.json::$id inside an enum is not a real identifier (id/definitions) (4)` — `Expected string for enum got '{"id":"https://localhost:1234/my_identifier.json","type":"null"}' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `optional/non-schemas.json::$id inside an unknown keyword is not a real identifier ($defs) (2020-12)` — `Expected definition: '#/$defs/id_in_unknown0' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($anchor) (2020-12)` — `Expected definition: '#/$defs/anchor_in_enum' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($id) (7)` — `Expected string for enum got '{"$id":"#my_anchor","type":"null"}' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier (id) (4)` — `Expected string for enum got '{"id":"#my_anchor","type":"null"}' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `optional/non-schemas.json::reference internals of known non-applicator (2020-12)` — `Expected definition: '#/examples/0' examples at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`

#### ❌ `generation_error` (4)

- `optional/bignum.json::float comparison with high precision (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: floating point '9.727837981879871e+26', expected a boolean`
- `optional/bignum.json::float comparison with high precision on negative numbers (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: floating point '-9.727837981879871e+26', expected a boolean`
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2019) (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (7) (2020-12)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`

#### 🦀 `compile_fail` (5)

- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (2020) (2020-12)` — `error[E0425]: cannot find type 'Item' in this scope`
- `optional/non-schemas.json::reference of a root arbitrary keyword (2020-12)` — `error[E0425]: cannot find type 'UnknownKeyword' in this scope`
- `optional/non-schemas.json::reference of a root arbitrary keyword with encoded ref (2020-12)` — `error[E0425]: cannot find type 'Unknown1Keyword' in this scope`
- `optional/non-schemas.json::reference of an arbitrary keyword of a sub-schema (2020-12)` — `error[E0425]: cannot find type 'UnknownKeyword' in this scope`
- `optional/non-schemas.json::reference of an arbitrary keyword of a sub-schema with encoded ref (2020-12)` — `error[E0425]: cannot find type 'Unknown1Keyword' in this scope`

#### 🚧 `false_reject` (1)

- `optional/bignum.json::integer (2020-12)` — `a bignum is an integer: invalid type: floating point '1.2345678910111214e+52', expected i64`
  - cases: a bignum is an integer (rejected), a negative bignum is an integer (rejected)

#### 🙈 `false_accept` (67)

56 distinct first-line errors; most common:

- **4×** `accepted 'ascii non-digits' though valid: false`
- **4×** `accepted 'literal unicode character in json string' though valid: false`
- **3×** `accepted 'does not match' though valid: false`
- **2×** `accepted 'doesn't match one' though valid: false`
- **2×** `accepted 'missing dependency' though valid: false`

Per group:

- `format-date-time.json::validation of date-time strings (2020-12)` — `accepted 'an invalid date-time past leap second, UTC' though valid: false`
  - cases: an invalid date-time past leap second, UTC (accepted), an invalid date-time with leap second on a wrong minute, UTC (accepted), an invalid date-time with leap second on a wrong hour, UTC (accepted), an invalid day in date-time string (accepted), an invalid offset in date-time string (accepted), an invalid closing Z after time-zone offset (accepted), … and 24 more
- `format-date.json::validation of date strings (2020-12)` — `accepted 'a invalid date string with 32 days in January' though valid: false`
  - cases: a invalid date string with 32 days in January (accepted), a invalid date string with 30 days in February (leap) (accepted), a invalid date string with 32 days in March (accepted), a invalid date string with 31 days in April (accepted), a invalid date string with 32 days in May (accepted), a invalid date string with 31 days in June (accepted), … and 52 more
- `format-duration.json::validation of duration strings (2020-12)` — `accepted 'an invalid duration string' though valid: false`
  - cases: an invalid duration string (accepted), must start with P (accepted), no elements present (accepted), no time elements present (accepted), no date or time elements present (accepted), elements out of order (accepted), … and 19 more
- `format-email.json::validation of e-mail addresses (2020-12)` — `accepted 'an invalid e-mail address' though valid: false`
  - cases: an invalid e-mail address (accepted), dot before local part is not valid (accepted), dot after local part is not valid (accepted), two subsequent dots inside local part are not valid (accepted), two email addresses is not valid (accepted), full "From" header is invalid (accepted), … and 26 more
- `format-email.json::validation of e-mail addresses against the RFC 5321 Mailbox rule (2020-12)` — `accepted 'a parenthesis in an unquoted local part is not valid' though valid: false`
  - cases: a parenthesis in an unquoted local part is not valid (accepted), a parenthesis in the domain is not valid (accepted), bracketed content that is not an address is not valid (accepted), empty brackets after the @ are not valid (accepted), an IPv4-address-literal with three octets is not valid (accepted), an IPv4-address-literal with five octets is not valid (accepted), … and 6 more
- `format-hostname.json::validation of host names (2020-12)` — `accepted 'empty string' though valid: false`
  - cases: empty string (accepted), single dot (accepted), leading dot (accepted), trailing dot (accepted), IDN label separator (accepted), starts with hyphen (accepted), … and 8 more
- `format-hostname.json::validation of A-label (punycode) host names (2020-12)` — `accepted 'invalid Punycode' though valid: false`
  - cases: invalid Punycode (accepted), contains illegal char U+302E Hangul single dot tone mark (accepted), Begins with a Spacing Combining Mark (accepted), Begins with a Nonspacing Mark (accepted), Begins with an Enclosing Mark (accepted), Exceptions that are DISALLOWED, right-to-left chars (accepted), … and 17 more
- `format-idn-email.json::validation of an internationalized e-mail addresses (2020-12)` — `accepted 'an invalid e-mail/idn e-mail address' though valid: false`
  - cases: an invalid e-mail/idn e-mail address (accepted), a fullwidth commercial at is not a local-part separator (accepted), a domain label starting with a hyphen is not valid (accepted), a domain label ending with a hyphen is not valid (accepted), a domain starting with a dot is not valid (accepted), a domain ending with a dot is not valid (accepted), … and 2 more
- `format-idn-hostname.json::validation of internationalized host names (2020-12)` — `accepted 'illegal first char U+302E Hangul single dot tone mark' though valid: false`
  - cases: illegal first char U+302E Hangul single dot tone mark (accepted), contains illegal char U+302E Hangul single dot tone mark (accepted), a single label of 64 characters is too long (accepted), invalid label, correct Punycode (accepted), invalid Punycode (accepted), U-label contains "--" in the 3rd and 4th position (accepted), … and 40 more
- `format-idn-hostname.json::validation of separators in internationalized host names (2020-12)` — `accepted 'single dot' though valid: false`
  - cases: single dot (accepted), single ideographic full stop (accepted), single fullwidth full stop (accepted), single halfwidth ideographic full stop (accepted), leading dot (accepted), leading ideographic full stop (accepted), … and 6 more
- `format-ipv4.json::validation of IP addresses (2020-12)` — `accepted 'an IP address with too many components' though valid: false`
  - cases: an IP address with too many components (accepted), an IP address with out-of-range values (accepted), an IP address without 4 components (accepted), a 2-part address resolving to a routable IP (inet_aton shorthand) (accepted), a 3-part address resolving to a routable IP (inet_aton shorthand) (accepted), an IP address as an integer (accepted), … and 24 more
- `format-ipv6.json::validation of IPv6 addresses (2020-12)` — `accepted 'an IPv6 address with out-of-range values' though valid: false`
  - cases: an IPv6 address with out-of-range values (accepted), trailing 5 hex symbols is invalid (accepted), an IPv6 address with too many components (accepted), an IPv6 address containing illegal characters (accepted), missing leading octet is invalid (accepted), missing trailing octet is invalid (accepted), … and 22 more
- `format-iri-reference.json::validation of IRI References (2020-12)` — `accepted 'an invalid IRI Reference' though valid: false`
  - cases: an invalid IRI Reference (accepted), an invalid IRI fragment (accepted), an embedded IPv4 with a leading zero is invalid (accepted), a trailing newline after a valid IRI Reference is invalid (accepted), invalid percent-encoding with non-hex digits (accepted), incomplete percent-encoding triplet (accepted), … and 4 more
- `format-iri.json::validation of IRIs (2020-12)` — `accepted 'invalid percent-encoding with non-hex digits' though valid: false`
  - cases: invalid percent-encoding with non-hex digits (accepted), incomplete percent-encoding triplet (accepted), lone percent sign is invalid (accepted), an invalid IRI based on IPv6 (accepted), an invalid relative IRI Reference (accepted), an invalid IRI (accepted), … and 9 more
- `format-json-pointer.json::validation of JSON-pointers (JSON String Representation) (2020-12)` — `accepted 'not a valid JSON-pointer (~ not escaped)' though valid: false`
  - cases: not a valid JSON-pointer (~ not escaped) (accepted), not a valid JSON-pointer (URI Fragment Identifier) #1 (accepted), not a valid JSON-pointer (URI Fragment Identifier) #2 (accepted), not a valid JSON-pointer (URI Fragment Identifier) #3 (accepted), not a valid JSON-pointer (some escaped, but not all) #1 (accepted), not a valid JSON-pointer (some escaped, but not all) #2 (accepted), … and 6 more
- `format-regex.json::validation of regular expressions (2020-12)` — `accepted 'a regular expression with unclosed parens is invalid' though valid: false`
  - cases: a regular expression with unclosed parens is invalid (accepted), a quantifier with nothing to repeat is invalid (accepted), a character class range in reverse order is invalid (accepted), a trailing backslash is invalid (accepted), an unmatched closing parenthesis is invalid (accepted), an unterminated character class is invalid (accepted)
- `format-relative-json-pointer.json::validation of Relative JSON Pointers (RJP) (2020-12)` — `accepted 'an invalid RJP that is a valid JSON Pointer' though valid: false`
  - cases: an invalid RJP that is a valid JSON Pointer (accepted), a json-pointer part that does not start with a slash is invalid (accepted), negative prefix (accepted), explicit positive prefix (accepted), non-ASCII digit in the prefix is not allowed (accepted), ## is not a valid json-pointer (accepted), … and 8 more
- `format-time.json::validation of time strings (2020-12)` — `accepted 'invalid time string with extra leading zeros' though valid: false`
  - cases: invalid time string with extra leading zeros (accepted), invalid time string with no leading zero for single digit (accepted), hour, minute, second must be two digits (accepted), hour, minute in time-offset must be two digits (accepted), an invalid time string with invalid hour (accepted), an invalid time string with invalid minute (accepted), … and 22 more
- `format-uri-reference.json::validation of URI References (2020-12)` — `accepted 'an invalid URI Reference' though valid: false`
  - cases: an invalid URI Reference (accepted), an invalid URI fragment (accepted), unescaped non US-ASCII characters (accepted), invalid backslash character (accepted), an incomplete percent-encoding (accepted), incomplete percent-encoding triplet (accepted), … and 8 more
- `format-uri-template.json::validation of URI-Templates (2020-12)` — `accepted 'an invalid uri-template' though valid: false`
  - cases: an invalid uri-template (accepted), an empty expression is invalid (accepted), an empty varspec inside the variable list is invalid (accepted), a zero prefix max-length is invalid (accepted), a five-digit prefix max-length is invalid (accepted), an unmatched closing brace is invalid (accepted), … and 15 more
- `format-uri.json::validation of URIs (2020-12)` — `accepted 'an invalid protocol-relative URI Reference' though valid: false`
  - cases: an invalid protocol-relative URI Reference (accepted), an invalid relative URI Reference (accepted), an invalid URI (accepted), an invalid URI though valid URI reference (accepted), an invalid URI with spaces (accepted), an invalid URI with spaces and missing scheme (accepted), … and 21 more
- `format-uuid.json::uuid format (2020-12)` — `accepted 'wrong length' though valid: false`
  - cases: wrong length (accepted), missing section (accepted), bad characters (not hex) (accepted), no dashes (accepted), too few dashes (accepted), too many dashes (accepted), … and 8 more
- `optional/bignum.json::maximum integer comparison (2020-12)` — `accepted 'just above the maximum is invalid' though valid: false`
  - cases: just above the maximum is invalid (accepted)
- `optional/bignum.json::float comparison with high precision (boolean) (4)` — `accepted 'comparison works for high numbers' though valid: false`
  - cases: comparison works for high numbers (accepted)
- `optional/bignum.json::minimum integer comparison (2020-12)` — `accepted 'just below the minimum is invalid' though valid: false`
  - cases: just below the minimum is invalid (accepted)
- `optional/bignum.json::float comparison with high precision on negative numbers (boolean) (4)` — `accepted 'comparison works for very negative numbers' though valid: false`
  - cases: comparison works for very negative numbers (accepted)
- `optional/bignum.json::const comparison with high precision (2020-12)` — `accepted 'a slightly smaller decimal is invalid' though valid: false`
  - cases: a slightly smaller decimal is invalid (accepted), a slightly larger decimal is invalid (accepted)
- `optional/bignum.json::uniqueItems comparison with high precision (2020-12)` — `accepted 'the same high-precision decimal is not unique' though valid: false`
  - cases: the same high-precision decimal is not unique (accepted), trailing zeroes do not make decimals unique (accepted), arrays containing the same decimal are not unique (accepted), objects containing the same decimal are not unique (accepted)
- `optional/bignum.json::multipleOf with integers above 2^53 (2020-12)` — `accepted '1e20 is not multiple of 3' though valid: false`
  - cases: 1e20 is not multiple of 3 (accepted)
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
- `optional/ecmascript-regex.json::ECMA 262 regex $ does not match trailing newline (2020-12)` — `accepted 'matches in Python, but not in ECMA 262' though valid: false`
  - cases: matches in Python, but not in ECMA 262 (accepted)
- `optional/ecmascript-regex.json::ECMA 262 regex converts \t to horizontal tab (2020-12)` — `accepted 'does not match' though valid: false`
  - cases: does not match (accepted)
- `optional/ecmascript-regex.json::ECMA 262 regex escapes control codes with \c and upper letter (2020-12)` — `accepted 'does not match' though valid: false`
  - cases: does not match (accepted)
- `optional/ecmascript-regex.json::ECMA 262 regex escapes control codes with \c and lower letter (2020-12)` — `accepted 'does not match' though valid: false`
  - cases: does not match (accepted)
- `optional/ecmascript-regex.json::ECMA 262 \d matches ascii digits only (2020-12)` — `accepted 'NKO DIGIT ZERO does not match (unlike e.g. Python)' though valid: false`
  - cases: NKO DIGIT ZERO does not match (unlike e.g. Python) (accepted), NKO DIGIT ZERO (as \u escape) does not match (accepted)
- `optional/ecmascript-regex.json::ECMA 262 \D matches everything but ascii digits (2020-12)` — `accepted 'ASCII zero does not match' though valid: false`
  - cases: ASCII zero does not match (accepted)
- `optional/ecmascript-regex.json::ECMA 262 \w matches ascii letters only (2020-12)` — `accepted 'latin-1 e-acute does not match (unlike e.g. Python)' though valid: false`
  - cases: latin-1 e-acute does not match (unlike e.g. Python) (accepted)
- `optional/ecmascript-regex.json::ECMA 262 \W matches everything but ascii letters (2020-12)` — `accepted 'ASCII 'a' does not match' though valid: false`
  - cases: ASCII 'a' does not match (accepted)
- `optional/ecmascript-regex.json::ECMA 262 \s matches whitespace (2020-12)` — `accepted 'Non-whitespace control does not match' though valid: false`
  - cases: Non-whitespace control does not match (accepted), Non-whitespace does not match (accepted)
- `optional/ecmascript-regex.json::ECMA 262 \S matches everything but whitespace (2020-12)` — `accepted 'ASCII space does not match' though valid: false`
  - cases: ASCII space does not match (accepted), Character tabulation does not match (accepted), Line tabulation does not match (accepted), Form feed does not match (accepted), latin-1 non-breaking-space does not match (accepted), zero-width whitespace does not match (accepted), … and 3 more
- `optional/ecmascript-regex.json::patterns always use unicode semantics with pattern (2020-12)` — `accepted 'unicode matching is case-sensitive' though valid: false`
  - cases: unicode matching is case-sensitive (accepted)
- `optional/ecmascript-regex.json::\w in patterns matches [A-Za-z0-9_], not unicode letters (2020-12)` — `accepted 'literal unicode character in json string' though valid: false`
  - cases: literal unicode character in json string (accepted), unicode character in hex format in string (accepted), unicode matching is case-sensitive (accepted)
- … and 17 more

## Compound

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 3 | 0 | 0 | 0 | 2 | 0 | 0 | 5 | 0.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 18 | 22 | 81.8% | 34 | 52.9% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| compound/externally-tagged-union.json | 0 | 3 | 0 | 0 | 0 | 2 | 0 | 0 | 5 | 🙈🦀🦀🙈🙈 |
| **Total** | **0** | **3** | **0** | **0** | **0** | **2** | **0** | **0** | **5** |  |

### Failures

#### 🦀 `compile_fail` (2)

- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads by $ref (2020-12)` — `error[E0425]: cannot find type 'Circle' in this scope`
- `compound/externally-tagged-union.json::oneOf of objects with one required key each and additionalProperties false (2020-12)` — `error[E0425]: cannot find type 'Circle' in this scope`

#### 🙈 `false_accept` (3)

- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads inline (2020-12)` — `accepted 'circle and square together match both branches, invalid' though valid: false`
  - cases: circle and square together match both branches, invalid (accepted)
- `compound/externally-tagged-union.json::oneOf mixing a unit variant and a data variant (2020-12)` — `accepted 'the unit variant in map form with null is invalid' though valid: false`
  - cases: the unit variant in map form with null is invalid (accepted), the data variant with an extra key is invalid (accepted)
- `compound/externally-tagged-union.json::a string enum sent the map form of a unit variant (2020-12)` — `accepted 'a member in map form with null is invalid' though valid: false`
  - cases: a member in map form with null is invalid (accepted)

## Upcoming

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2 | 10 | 0 | 0 | 0 | 2 | 0 | 11 | 25 | 8.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 33 | 62 | 53.2% | 90 | 36.7% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| dynamicRef.json | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 9 | 12 | 🙈🤯🤯🤯🙈🤯🤯🤯🤯🤯🦀🤯 |
| format-date-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| proposals/propertyDependencies/additionalProperties.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| proposals/propertyDependencies/dynamicRef.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| proposals/propertyDependencies/propertyDependencies.json | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅🙈 |
| proposals/propertyDependencies/unevaluatedProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| unevaluatedItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| unevaluatedProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| **Total** | **2** | **10** | **0** | **0** | **0** | **2** | **0** | **11** | **25** |  |

### Failures

#### 🤯 `generation_panic` (11)

7 distinct first-line errors; most common:

- **3×** `Expected definition: 'extendible-dynamic-ref.json' extendible-dynamic-ref.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **2×** `Expected definition: './baseSchema' . at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **2×** `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **1×** `Expected definition: 'first#/$defs/stuff' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **1×** `Expected definition: 'http://localhost:1234/detached-dynamicref.json#/$defs/foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`

Per group:

- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (v1)` — `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (v1)` — `Expected definition: 'intermediate-scope' intermediate-scope at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (v1)` — `Expected definition: 'list' list at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (v1)` — `Expected definition: 'tree.json' tree.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (v1)` — `Expected definition: 'extendible-dynamic-ref.json' extendible-dynamic-ref.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (v1)` — `Expected definition: 'extendible-dynamic-ref.json' extendible-dynamic-ref.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (v1)` — `Expected definition: 'extendible-dynamic-ref.json' extendible-dynamic-ref.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (v1)` — `Expected definition: 'http://localhost:1234/detached-dynamicref.json#/$defs/foo' http: at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (v1)` — `Expected definition: 'first#/$defs/stuff' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `unevaluatedItems.json::unevaluatedItems with $dynamicRef (v1)` — `Expected definition: './baseSchema' . at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (v1)` — `Expected definition: './baseSchema' . at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`

#### 🦀 `compile_fail` (2)

- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (v1)` — `error[E0425]: cannot find type 'Item' in this scope`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (v1)` — `error[E0425]: cannot find type 'Item' in this scope`

#### 🙈 `false_accept` (10)

10 distinct first-line errors; most common:

- **1×** `accepted 'An array containing non-strings is invalid' though valid: false`
- **1×** `accepted 'a leap second is not a valid time' though valid: false`
- **1×** `accepted 'additionalProperties doesn't consider propertyDependencies properties' though valid: false`
- **1×** `accepted 'an invalid date-time-ext with an empty suffix' though valid: false`
- **1×** `accepted 'bar with more than 2 properties is invalid' though valid: false`

Per group:

- `dynamicRef.json::A $dynamicRef to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (v1)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (v1)` — `accepted 'string matches /$defs/thingy, but the $dynamicRef does not stop here' though valid: false`
  - cases: string matches /$defs/thingy, but the $dynamicRef does not stop here (accepted), first_scope is not in dynamic scope for the $dynamicRef (accepted)
- `format-date-time.json::validation of date-time strings with RFC 9557 suffixes (v1)` — `accepted 'an invalid date-time-ext with an empty suffix' though valid: false`
  - cases: an invalid date-time-ext with an empty suffix (accepted), an invalid date-time-ext with an unclosed time-zone suffix (accepted), an invalid date-time-ext with a 15 character time-zone-part (accepted), an invalid date-time-ext with a "." time-zone-part (accepted), an invalid date-time-ext with an uppercase suffix-key (accepted), an invalid date-time-ext with two time-zone suffixes (accepted), … and 2 more
- `format-time.json::leap seconds are not valid times (v1)` — `accepted 'a leap second is not a valid time' though valid: false`
  - cases: a leap second is not a valid time (accepted), a leap second with a positive time-offset is not a valid time (accepted), a leap second with a negative time-offset is not a valid time (accepted)
- `proposals/propertyDependencies/additionalProperties.json::propertyDependencies with additionalProperties (v1)` — `accepted 'additionalProperties doesn't consider propertyDependencies properties' though valid: false`
  - cases: additionalProperties doesn't consider propertyDependencies properties (accepted), additionalProperties can't see buz even when foo2 is present (accepted), additionalProperties can't see buz (accepted)
- `proposals/propertyDependencies/dynamicRef.json::multiple dynamic paths to the $dynamicRef keyword (v1)` — `accepted 'number list with string values' though valid: false`
  - cases: number list with string values (accepted), string list with number values (accepted)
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
| 348 | 107 | 10 | 3 | 0 | 152 | 81 | 70 | 771 | 45.1% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 1418 | 1864 | 76.1% | 3970 | 35.7% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| schemastore/a* | 55 | 12 | 0 | 0 | 0 | 13 | 37 | 7 | 124 | ❌❌❌❌❌❌❌❌❌❌✅✅✅✅✅✅❌❌✅❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌✅🙈🙈🙈✅✅✅✅✅✅✅✅✅✅🙈✅✅✅✅✅✅✅✅✅✅✅🙈🙈✅✅✅✅✅🦀✅🙈✅✅✅✅🤯🤯🤯✅🦀🦀🙈✅🤯✅✅🤯✅🤯🦀🙈🙈✅✅✅🙈🙈🦀❌✅🦀🦀🦀🦀🤯✅✅🦀🦀🦀🦀✅✅✅✅✅ |
| schemastore/b* | 19 | 8 | 1 | 0 | 0 | 4 | 2 | 3 | 37 | 🚧🦀✅✅🙈🤯✅❌🦀✅✅✅🙈✅🙈✅🤯✅✅✅🙈🙈🙈✅✅🦀🙈🤯✅✅🦀✅✅✅✅🙈❌ |
| schemastore/c* | 28 | 12 | 0 | 0 | 0 | 9 | 4 | 4 | 57 | 🤯✅✅❌✅✅✅✅✅🙈🦀🙈✅🙈🙈✅🦀🦀🦀🦀✅🦀✅🦀✅✅🙈❌✅🙈✅🦀✅🤯✅🙈🙈❌✅✅🙈✅❌🦀✅🙈✅✅✅✅🙈✅🙈✅✅🤯🤯 |
| schemastore/d* | 24 | 4 | 1 | 0 | 0 | 9 | 2 | 6 | 46 | ✅✅❌🤯✅✅🤯🙈🤯✅🤯✅🦀✅✅✅✅✅✅🤯🚧🙈✅✅✅❌✅✅✅🦀🦀✅🤯🦀✅🦀🦀🦀🦀✅✅🦀✅🙈✅🙈 |
| schemastore/e* | 16 | 3 | 6 | 0 | 0 | 53 | 0 | 0 | 78 | ✅✅✅✅✅🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🙈🙈🙈🦀🦀🦀🦀🦀🦀✅✅✅🦀✅✅✅✅🦀✅✅✅✅🚧🚧🚧🚧🚧🚧 |
| schemastore/f* | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 10 | ✅✅🤯✅🤯✅🤯🤯🤯✅ |
| schemastore/g* | 19 | 6 | 0 | 0 | 0 | 5 | 3 | 6 | 39 | 🦀✅🤯🤯🤯🦀🦀✅✅🦀✅✅🤯❌🙈🙈✅🙈✅🤯❌🙈✅🙈✅❌✅✅✅🙈✅✅🦀✅✅✅✅✅🤯 |
| schemastore/h* | 16 | 1 | 0 | 0 | 0 | 3 | 1 | 1 | 22 | ✅✅✅✅🦀✅✅✅✅🦀❌✅🤯✅✅✅✅✅✅🦀✅🙈 |
| schemastore/i* | 2 | 1 | 0 | 0 | 0 | 2 | 0 | 0 | 5 | ✅🦀✅🙈🦀 |
| schemastore/j* | 11 | 1 | 0 | 0 | 0 | 3 | 2 | 3 | 20 | ✅✅🤯🦀❌✅✅✅✅✅🤯❌✅✅✅✅🦀🤯🙈🦀 |
| schemastore/k* | 2 | 2 | 0 | 0 | 0 | 4 | 5 | 0 | 13 | 🦀🦀🦀❌❌❌❌❌🙈✅✅🦀🙈 |
| schemastore/l* | 10 | 7 | 0 | 0 | 0 | 3 | 0 | 3 | 23 | ✅✅✅✅🙈🦀🤯✅🤯✅✅🤯✅🙈✅🙈🙈🦀✅🙈🙈🙈🦀 |
| schemastore/m* | 23 | 5 | 0 | 0 | 0 | 7 | 4 | 7 | 46 | 🙈🦀🦀✅✅🤯✅✅🦀✅✅✅❌✅🦀❌✅🤯✅✅🤯✅✅✅🦀✅🤯🤯✅✅🦀✅✅✅🙈🦀❌🙈✅❌🙈🙈✅🤯🤯✅ |
| schemastore/n* | 13 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 15 | ✅🦀✅✅✅✅✅🙈✅✅✅✅✅✅✅ |
| schemastore/o* | 10 | 4 | 0 | 0 | 0 | 1 | 0 | 0 | 15 | ✅✅✅✅🙈🙈🦀✅✅🙈🙈✅✅✅✅ |
| schemastore/p* | 20 | 9 | 0 | 0 | 0 | 11 | 4 | 5 | 49 | 🦀❌✅🙈🦀🙈✅✅🤯✅🤯✅🙈🦀✅🦀✅✅✅🦀🤯🦀🙈✅✅✅🙈🦀✅❌✅🦀✅🤯🙈🤯✅✅✅✅✅🦀🙈🦀🙈🙈🦀❌❌ |
| schemastore/q* | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | ✅🙈✅✅ |
| schemastore/r* | 9 | 2 | 0 | 1 | 0 | 6 | 2 | 0 | 20 | ❌✅🦀✅🦀🦀🦀🦀✅🙈✅✅🤪✅🦀✅✅🙈✅❌ |
| schemastore/s* | 28 | 9 | 0 | 0 | 0 | 1 | 10 | 8 | 56 | 🙈✅✅🙈✅✅✅✅✅❌❌❌❌❌❌❌❌❌🤯✅🤯🤯🤯🤯🤯🙈✅✅✅❌🦀🙈✅✅🙈🙈✅✅✅✅✅🙈✅✅🤯✅✅✅✅✅✅🙈🤯🙈✅✅ |
| schemastore/t* | 15 | 10 | 1 | 2 | 0 | 9 | 4 | 4 | 45 | ✅✅🦀🙈✅✅🙈🙈❌🙈🚧✅🦀✅❌✅✅🦀✅🦀🦀🙈❌✅🤯🤯✅✅✅🤯🙈🦀🤪❌✅✅🦀🙈🙈🙈🙈🦀🤪🦀🤯 |
| schemastore/u* | 5 | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 9 | ✅✅🙈✅✅🙈🤯🤯✅ |
| schemastore/v* | 8 | 0 | 0 | 0 | 0 | 4 | 1 | 2 | 15 | ✅✅❌🦀🦀🦀🤯✅🤯🦀✅✅✅✅✅ |
| schemastore/w* | 5 | 5 | 1 | 0 | 0 | 1 | 0 | 0 | 12 | 🙈✅🦀🚧🙈🙈✅✅✅✅🙈🙈 |
| schemastore/x* | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 🤯 |
| schemastore/y* | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 4 | 🦀🤯✅🤯 |
| schemastore/z* | 1 | 2 | 0 | 0 | 0 | 2 | 0 | 1 | 6 | ✅🦀🙈🤯🦀🙈 |
| **Total** | **348** | **107** | **10** | **3** | **0** | **152** | **81** | **70** | **771** |  |

### Failures

#### 🤯 `generation_panic` (70)

29 distinct first-line errors; most common:

- **17×** `generation did not finish within 60s`
- **11×** `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- **11×** `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- **3×** `Expected definition: 'schema-org-thing.json' schema-org-thing.json at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- **2×** `Expected string for enum got '0' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`

Per group:

- `schemastore/any.json::any (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/anywork-ac-1.0.json::AnyWork Automation config (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/anywork-ac-1.1.json::AnyWork Automation Configuration schema (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/appveyor.json::JSON schema for AppVeyor CI configuration files (7)` — `Expected string for enum got 'false' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `schemastore/asconfig-schema.json::JSON schema for asconfig.json (7)` — `Expected definition: '#/definitions/compilerOptions/properties/bindings/definitions/bindings' properties at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/aspire-8.0.json::aspire-8.0 (7)` — `called 'Result::unwrap()' on an 'Err' value: Error("invalid type: boolean 'false', expected struct Schema", line: 0, column: 0) at <registry>/schemafy_lib-0.6.0…`
- `schemastore/azure-devops-extension-manifest-1.0.json::azure-devops-extension-manifest-1.0 (7)` — `Expected string for enum got '0' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `schemastore/bigquery-table.json::bigquery-table (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/bower.json::JSON schema for Bower configuration files (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/bukkit-plugin.json::JSON schema for Bukkit Plugin YAML (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/cargo-config.json::cargo configuration (7)` — `generation did not finish within 60s`
- `schemastore/cloudify.json::Blueprint (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/csslintrc.json::JSON schema for CSS Lint configuration files (7)` — `Expected string for enum got '2' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `schemastore/ctfd.json::ctfd (2020-12)` — `Expected definition: '#/$defs/Config' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/datalogic-scan2deploy-android.json::Android-Scan2Deploy Schema (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/dein.json::dein.vim (7)` — `Expected string for enum got '0' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `schemastore/dependabot-2.0.json::GitHub Dependabot v2 config (7)` — `generation did not finish within 60s`
- `schemastore/deployed.json::deployed cli (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/devup.json::DevupJson (7)` — `Expected definition: '#/$defs/Theme' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/drupal-info.json::JSON schema for Drupal extension info file (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/feed.json::JSON schema for the JSON Feed format (7)` — `Expected definition: 'feed-1#/definitions/uri' uri at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/flatpak-manifest.json::flatpak-builder manifest (7)` — `generation did not finish within 60s`
- `schemastore/foundryvtt-module-manifest.json::JSON schema for Foundry VTT module manifest files - module.json (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/foundryvtt-system-manifest.json::JSON schema for Foundry VTT system files - system.json. (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/foundryvtt-world-manifest.json::JSON schema for Foundry VTT world manifest files - world.json. (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/gaspar-1.0.json::Gaspar Config (7)` — `generation did not finish within 60s`
- `schemastore/gaspar-3.0.json::Gaspar Config (7)` — `generation did not finish within 60s`
- `schemastore/gcp-blueprint-metadata.json::gcp-blueprint-metadata (7)` — `Expected definition: '#/$defs/BlueprintMetadata' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/gitea-issue-forms.json::GitHub issue forms config file schema (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/github-issue-forms.json::GitHub issue forms config file schema (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/grunt-watch-task.json::JSON schema for the Grunt Watch task (7)` — `stack overflow: schemafy overflowed its 256 MiB stack (exit status: 134)`
- `schemastore/hemtt-0.6.2.json::The Root Schema (7)` — `generation did not finish within 60s`
- `schemastore/jekyll.json::jekyll config schema (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/jsconfig.json::JSON schema for a JavaScript project using TypeScript tooling (7)` — `Ident is not allowed to be empty; use Option<Ident> at <registry>/schemafy_lib-0.6.0/src/lib.rs:595`
- `schemastore/jsonld.json::Schema for JSON-LD (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/lerna.json::A JSON schema for lerna.json files (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/libman.json::JSON schema for client-side library config files (7)` — `generation did not finish within 60s`
- `schemastore/lintstagedrc.schema.json::lintstagedrc.schema (7)` — `index out of bounds: the len is 0 but the index is 0 at <registry>/schemafy_lib-0.6.0/src/lib.rs:440`
- `schemastore/maru-tasks.json::maru-tasks (2020-12)` — `Expected definition: '#/$defs/TasksFile' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/minecraft-custom-main-menu-mod.json::Minecraft Custom Main Menu Mod Schema (7)` — `generation did not finish within 60s`
- `schemastore/minecraft-dimension.json::Minecraft Data Pack Dimension (7)` — `generation did not finish within 60s`
- `schemastore/minecraft-predicate.json::Minecraft Data Pack Predicate (7)` — `generation did not finish within 60s`
- `schemastore/minecraft-recipe.json::minecraft data pack recipe (7)` — `generation did not finish within 60s`
- `schemastore/mta.json::com.sap.mta.mta-schema_3.3 (7)` — `Expected definition: 'mtad.json#/properties/parameters' parameters at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/mtaext.json::.mtaext v3.3 (7)` — `Expected definition: 'mtad.json#/properties/parameters' properties at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/paper-plugin.json::Paper paper-plugin.yml (7)` — `Expected string for enum got 'true' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `schemastore/partial-pixi.json::'[tool.pixi]' for 'pyproject.toml' (7)` — `Expected definition: '#/$defs/InheritableMatchspecTable' $defs at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/pnpm-workspace.json::pnpm Workspace Specification (7)` — `Expected string for enum got 'false' at <registry>/schemafy_lib-0.6.0/src/lib.rs:696`
- `schemastore/project.json::JSON schema for .NET Core project.json files (7)` — `Expected definition: '#/definitions/buildOptions/properties/compile' properties at <registry>/schemafy_lib-0.6.0/src/lib.rs:410`
- `schemastore/prometheus.json::Prometheus (7)` — `generation did not finish within 60s`
- … and 20 more

#### ❌ `generation_error` (81)

5 distinct first-line errors; most common:

- **46×** `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- **26×** `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- **7×** `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- **1×** `schema did not parse as schemafy_lib::Schema: invalid type: floating point '90.0', expected a boolean`
- **1×** `schema did not parse as schemafy_lib::Schema: invalid type: integer '1', expected a boolean`

Per group:

- `schemastore/abc-clinical-demand-forecast-1.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-2.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-3.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-4.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-5.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-5.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-5.2.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-5.3.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-6.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-clinical-demand-forecast-6.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-inventory-module-data-5.3.0.json::ABCInventoryModuleData JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-inventory-module-data-5.4.0.json::ABCInventoryModuleData JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-1.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-10.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-10.1.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-11.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-11.1.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-11.2.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-11.3.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-11.4.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-12.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-13.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-14.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-14.1.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-14.2.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-14.3.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-14.4.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-14.5.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-2.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-3.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-4.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-5.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-6.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-7.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-8.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/abc-supply-plan-9.0.0.json::ABCSupplyPlan JSON Schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/aws-cdk-appconfig-featureflags-1.0.0.json::aws-cdk-appconfig-featureflags-1.0.0 (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/bitrise.json::bitrise (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/bxci.schema-3.x.json::bxci.schema-3.x (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `schemastore/cargo.json::Cargo.toml (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/claude-code-settings.json::Claude Code Settings (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: integer '0', expected a boolean`
- `schemastore/codex-plugin-manifest.json::Codex plugin manifest (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/compile-commands.json::LLVM compilation database (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/databricks-metric-view.json::Databricks Unity Catalog metric view (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/dofigen.json::Dofigen (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/github-action.json::github-action (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/github-pages-jekyll.json::GitHub Pages Jekyll config schema (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `schemastore/github-workflow.json::github-workflow (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- `schemastore/hatch.json::Hatch (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'false', expected struct Schema`
- `schemastore/jfrog-pipelines.json::jfrog-pipelines (7)` — `schema did not parse as schemafy_lib::Schema: invalid type: boolean 'true', expected struct Schema`
- … and 31 more

#### 🦀 `compile_fail` (152)

74 distinct first-line errors; most common:

- **45×** `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- **9×** `error[E0428]: the name 'Root' is defined multiple times`
- **6×** `error[E0425]: cannot find type 'LocalizedTextDef' in this scope`
- **5×** `error[E0425]: cannot find type 'Path' in this scope`
- **4×** `error: expected identifier, found reserved identifier '_'`

Per group:

- `schemastore/allstar-config.json::allstar.yaml (7)` — `error[E0428]: the name 'EtcGMT0' is defined multiple times`
- `schemastore/app-config.json::Application Configuration Schema (7)` — `error[E0124]: field 'authorization' is already declared`
- `schemastore/apple-app-site-association.json::Apple Universal Links Config (7)` — `error[E0425]: cannot find type 'AppIds' in this scope`
- `schemastore/assetlinks.json::Google Digital Assetlinks (7)` — `error[E0425]: cannot find type 'AndroidApp' in this scope`
- `schemastore/avro-avsc.json::Avro Schema Definition (7)` — `error[E0072]: recursive types 'AvroArray' and 'TypesType' have infinite size`
- `schemastore/azure-deviceupdate-import-manifest-4.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 4.0 (7)` — `error[E0425]: cannot find type 'Filename' in this scope`
- `schemastore/azure-deviceupdate-import-manifest-5.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 5.0 (7)` — `error[E0425]: cannot find type 'Filename' in this scope`
- `schemastore/azure-deviceupdate-update-manifest-4.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `error[E0425]: cannot find type 'Compatibility' in this scope`
- `schemastore/azure-deviceupdate-update-manifest-5.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `error[E0425]: cannot find type 'Compatibility' in this scope`
- `schemastore/azure-iot-edge-deployment-template-1.0.json::JSON schema for Azure IoT Edge Deployment Template version 1.0 (7)` — `error[E0425]: cannot find type 'Env' in this scope`
- `schemastore/azure-iot-edge-deployment-template-2.0.json::JSON schema for Azure IoT Edge Deployment Template version 2.0 (7)` — `error[E0425]: cannot find type 'ModuleType' in this scope`
- `schemastore/azure-iot-edge-deployment-template-3.0.json::JSON schema for Azure IoT Edge Deployment Template version 3.0 (Edge Agent schema v1.1 + Edge Hub schema v1.1 ) (7)` — `error[E0425]: cannot find type 'Image' in this scope`
- `schemastore/azure-iot-edge-deployment-template-4.0.json::JSON schema for Azure IoT Edge Deployment Template version 4.0 (Edge Agent schema v1.1 + Edge Hub schema v1.2 ) (7)` — `error[E0425]: cannot find type 'Image' in this scope`
- `schemastore/bamboo-spec.json::Bamboo CI Specification (7)` — `error[E0428]: the name 'Permission' is defined multiple times`
- `schemastore/bmml.json::BMML Business Model v2 (7)` — `error[E0425]: cannot find type 'Channel' in this scope`
- `schemastore/buf.policy.json::buf.policy.yaml (7)` — `error[E0425]: cannot find type 'BreakingRule' in this scope`
- `schemastore/bunfig.json::Bun configuration (7)` — `error[E0425]: cannot find type 'Registry' in this scope`
- `schemastore/cheatsheets.json::A cheatsheet config schema (7)` — `error[E0425]: cannot find type 'Path' in this scope`
- `schemastore/cibuildwheel.json::cibuildwheel (7)` — `error[E0425]: cannot find type 'PartialCibuildwheelJson' in this scope`
- `schemastore/cinnamon-spice.info.json::Cinnamon Spice info.json schema (7)` — `error[E0425]: cannot find type 'License' in this scope`
- `schemastore/clang-format-18.x.json::.clang-format config (7)` — `error[E0425]: cannot find type 'BasedOnStyle' in this scope`
- `schemastore/clang-format-21.x.json::.clang-format config (7)` — `error[E0425]: cannot find type 'BasedOnStyle' in this scope`
- `schemastore/clangd.json::clangd (7)` — `error[E0425]: cannot find type 'Path' in this scope`
- `schemastore/claude-code-keybindings.json::Claude Code Keybindings (7)` — `error[E0425]: cannot find type 'KeybindingBlock' in this scope`
- `schemastore/cloudbuild.json::Google Cloud Build build config file (7)` — `error[E0124]: field 'repository_project_id' is already declared`
- `schemastore/compilerconfig.json::compilerconfig (7)` — `error[E0425]: cannot find type 'JavascriptMinify' in this scope`
- `schemastore/detekt-1.22.0.json::detekt-1.22.0 (7)` — `error[E0425]: cannot find type 'RuleProperties' in this scope`
- `schemastore/drone.json::Drone CI configuration file (7)` — `error[E0425]: cannot find type 'IoK8SApiCoreV1PodDNSConfig' in this scope`
- `schemastore/drupal-breakpoints.json::JSON schema for Drupal breakpoints file (7)` — `error[E0428]: the name 'Root' is defined multiple times`
- `schemastore/drupal-layouts.json::JSON schema for Drupal layouts file (7)` — `error[E0428]: the name 'Root' is defined multiple times`
- `schemastore/drupal-links-action.json::JSON schema for Drupal action links file (7)` — `error[E0428]: the name 'Root' is defined multiple times`
- `schemastore/drupal-links-contextual.json::JSON schema for Drupal contextual links file (7)` — `error[E0428]: the name 'Root' is defined multiple times`
- `schemastore/drupal-links-menu.json::JSON schema for Drupal menu links file (7)` — `error[E0428]: the name 'Root' is defined multiple times`
- `schemastore/drupal-links-task.json::JSON schema for Drupal task links file (7)` — `error[E0428]: the name 'Root' is defined multiple times`
- `schemastore/drupal-recipe.json::New recipe (7)` — `error[E0425]: cannot find type 'CloneAs' in this scope`
- `schemastore/enonic-xp-admin-extension-8.0.0-B4.json::enonic-xp-admin-extension-8.0.0-B4 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-admin-extension-8.0.0-B5.json::enonic-xp-admin-extension-8.0.0-B5 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-admin-extension-8.0.0.json::enonic-xp-admin-extension-8.0.0 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-admin-tool-8.0.0-B4.json::enonic-xp-admin-tool-8.0.0-B4 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-admin-tool-8.0.0-B5.json::enonic-xp-admin-tool-8.0.0-B5 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-admin-tool-8.0.0.json::enonic-xp-admin-tool-8.0.0 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-api-8.0.0-B4.json::enonic-xp-api-8.0.0-B4 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-api-8.0.0-B5.json::enonic-xp-api-8.0.0-B5 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-api-8.0.0.json::enonic-xp-api-8.0.0 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-application-8.0.0-B4.json::enonic-xp-application-8.0.0-B4 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-application-8.0.0-B5.json::enonic-xp-application-8.0.0-B5 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-application-8.0.0.json::enonic-xp-application-8.0.0 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-cms-8.0.0-B4.json::enonic-xp-cms-8.0.0-B4 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-cms-8.0.0-B5.json::enonic-xp-cms-8.0.0-B5 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- `schemastore/enonic-xp-cms-8.0.0.json::enonic-xp-cms-8.0.0 (2020-12)` — `error[E0425]: cannot find type 'GenericValueDef' in this scope`
- … and 102 more

#### 🤪 `mixed` (3)

- `schemastore/revola.json::Revola Configuration (7)` — `test/revola/revola.json: invalid type: string "echo init", expected a sequence`
  - cases: test/revola/revola.json (rejected), negative_test/revola/preset.json (accepted)
- `schemastore/ttheme-work.json::ttheme work (7)` — `test/ttheme-work/evangelion.toml: invalid type: string "soryu_asuka_langley", expected a sequence`
  - cases: test/ttheme-work/evangelion.toml (rejected), test/ttheme-work/jubeat.toml (rejected), negative_test/ttheme-work/also-twice.toml (accepted), negative_test/ttheme-work/danbooru-with-a-space.toml (accepted), negative_test/ttheme-work/lead-uppercase.toml (accepted)
- `schemastore/typo3-set-settings-definitions.json::TYPO3 site set settings definitions (7)` — `test/typo3-set-settings-definitions/settings.definitions.yaml: invalid type: null, expected struct Category`
  - cases: test/typo3-set-settings-definitions/settings.definitions.yaml (rejected), negative_test/typo3-set-settings-definitions/setting-missing-default.yaml (accepted)

#### 🚧 `false_reject` (10)

10 distinct first-line errors; most common:

- **1×** `test/babelrc/babel-7-13-options.json: invalid type: map, expected a string`
- **1×** `test/docfx/aspnetcore.json: invalid type: map, expected a string`
- **1×** `test/expo-52.0.0/with-new-arch-app.json: invalid type: map, expected a string`
- **1×** `test/expo-53.0.0/hotdog-app.json: invalid type: string "expo-video", expected a sequence`
- **1×** `test/expo-54.0.0/app.json: invalid type: string "expo-router", expected a sequence`

Per group:

- `schemastore/babelrc.json::JSON schema for Babel 6+ configuration files (7)` — `test/babelrc/babel-7-13-options.json: invalid type: map, expected a string`
  - cases: test/babelrc/babel-7-13-options.json (rejected), test/babelrc/exampe-4.json (rejected)
- `schemastore/docfx.json::DocFx configuration file (7)` — `test/docfx/aspnetcore.json: invalid type: map, expected a string`
  - cases: test/docfx/aspnetcore.json (rejected), test/docfx/docfx-seed.json (rejected), test/docfx/dotnet-docs.json (rejected)
- `schemastore/expo-52.0.0.json::expo-52.0.0 (7)` — `test/expo-52.0.0/with-new-arch-app.json: invalid type: map, expected a string`
  - cases: test/expo-52.0.0/with-new-arch-app.json (rejected), test/expo-52.0.0/with-router-tv-app-.json (rejected)
- `schemastore/expo-53.0.0.json::JSON schema for Expo SDK 53 app manifest (7)` — `test/expo-53.0.0/hotdog-app.json: invalid type: string "expo-video", expected a sequence`
  - cases: test/expo-53.0.0/hotdog-app.json (rejected)
- `schemastore/expo-54.0.0.json::JSON schema for Expo SDK 54 app manifest (7)` — `test/expo-54.0.0/app.json: invalid type: string "expo-router", expected a sequence`
  - cases: test/expo-54.0.0/app.json (rejected)
- `schemastore/expo-55.0.0.json::JSON schema for Expo SDK 55 app manifest (7)` — `test/expo-55.0.0/app.json: invalid type: string "expo-router", expected a sequence`
  - cases: test/expo-55.0.0/app.json (rejected)
- `schemastore/expo-56.0.0.json::JSON schema for Expo SDK 56 app manifest (7)` — `test/expo-56.0.0/app.json: invalid type: string "expo-router", expected a sequence`
  - cases: test/expo-56.0.0/app.json (rejected)
- `schemastore/expo-57.0.0.json::JSON schema for Expo SDK 57 app manifest (7)` — `test/expo-57.0.0/app.json: invalid type: string "expo-router", expected a sequence`
  - cases: test/expo-57.0.0/app.json (rejected)
- `schemastore/thunderbird-extension.json::Thunderbird MailExtension manifest (7)` — `test/thunderbird-extension/sample-mv2.json: invalid type: string "compose.png", expected struct Icon`
  - cases: test/thunderbird-extension/sample-mv2.json (rejected)
- `schemastore/webextension.json::JSON schema for WebExtensions manifest files (7)` — `test/webextension/mdn-example-annotate-page.json: invalid type: string "icons/star.png", expected struct Icon`
  - cases: test/webextension/mdn-example-annotate-page.json (rejected), test/webextension/mdn-example-apply-css.json (rejected), test/webextension/mdn-example-chill-out.json (rejected), test/webextension/mdn-exmaple-history-deleter.json (rejected), test/webextension/mdn-exmaple-menu-demo.json (rejected)

#### 🙈 `false_accept` (107)

107 distinct first-line errors; most common:

- **1×** `accepted 'negative_test/accelerator/accelerator-invalid-engine-strategy.yaml' though valid: false`
- **1×** `accepted 'negative_test/act3/invalid-workflow.yml' though valid: false`
- **1×** `accepted 'negative_test/actionlint/invalid-ignore-shape.yaml' though valid: false`
- **1×** `accepted 'negative_test/aiproj-1.12/javascript-dependencies-path.json' though valid: false`
- **1×** `accepted 'negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json' though valid: false`

Per group:

- `schemastore/accelerator.json::accelerator (7)` — `accepted 'negative_test/accelerator/accelerator-invalid-engine-strategy.yaml' though valid: false`
  - cases: negative_test/accelerator/accelerator-invalid-engine-strategy.yaml (accepted), negative_test/accelerator/accelerator-invalid-engine-transform-type.yaml (accepted), negative_test/accelerator/accelerator-invalid-include-ant-pattern.yaml (accepted), negative_test/accelerator/accelerator-invalid-options-datatype.yaml (accepted), negative_test/accelerator/accelerator-invalid-options-name.yaml (accepted)
- `schemastore/act3.json::act3 configuration (7)` — `accepted 'negative_test/act3/invalid-workflow.yml' though valid: false`
  - cases: negative_test/act3/invalid-workflow.yml (accepted)
- `schemastore/actionlint.json::actionlint configuration (7)` — `accepted 'negative_test/actionlint/invalid-ignore-shape.yaml' though valid: false`
  - cases: negative_test/actionlint/invalid-ignore-shape.yaml (accepted), negative_test/actionlint/unknown-path-key.yaml (accepted), negative_test/actionlint/unknown-root-key.yaml (accepted)
- `schemastore/aiproj-1.12.json::aiproj (7)` — `accepted 'negative_test/aiproj-1.12/javascript-dependencies-path.json' though valid: false`
  - cases: negative_test/aiproj-1.12/javascript-dependencies-path.json (accepted)
- `schemastore/algovoi-compliance-receipt-v1.json::AlgoVoi Compliance Receipt v1 (7)` — `accepted 'negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json' though valid: false`
  - cases: negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json (accepted), negative_test/algovoi-compliance-receipt-v1/extra-field-score.json (accepted), negative_test/algovoi-compliance-receipt-v1/invalid-did-format.json (accepted), negative_test/algovoi-compliance-receipt-v1/invalid-screen-result.json (accepted), negative_test/algovoi-compliance-receipt-v1/unknown-canon-version.json (accepted)
- `schemastore/all-contributors.json::All Contributors configuration file (7)` — `accepted 'negative_test/all-contributors/additional-property.json' though valid: false`
  - cases: negative_test/all-contributors/additional-property.json (accepted), negative_test/all-contributors/contributor-additional-property.json (accepted), negative_test/all-contributors/empty-contributions.json (accepted), negative_test/all-contributors/non-uri-avatar.json (accepted), negative_test/all-contributors/non-uri-profile.json (accepted)
- `schemastore/allstar-scorecard.json::Allstar Scorecard policy configuration (7)` — `accepted 'negative_test/allstar-scorecard/invalid-sarif-type.yaml' though valid: false`
  - cases: negative_test/allstar-scorecard/invalid-sarif-type.yaml (accepted)
- `schemastore/appsettings.json::JSON schema ASP.NET Core's appsettings.json file (7)` — `accepted 'negative_test/appsettings/serilog-1.json' though valid: false`
  - cases: negative_test/appsettings/serilog-1.json (accepted), negative_test/appsettings/serilog-2.json (accepted)
- `schemastore/attw.json::attw configuration (7)` — `accepted 'negative_test/attw/incompatible-source.json' though valid: false`
  - cases: negative_test/attw/incompatible-source.json (accepted), negative_test/attw/invalid-ignore-resolution.json (accepted), negative_test/attw/invalid-profile.json (accepted)
- `schemastore/aurora-1.0.json::Aurora Agile Meta Framework (7)` — `accepted 'negative_test/aurora-1.0/invalid-http-method.aurora.yaml' though valid: false`
  - cases: negative_test/aurora-1.0/invalid-http-method.aurora.yaml (accepted), negative_test/aurora-1.0/invalid-index-type.aurora.yaml (accepted), negative_test/aurora-1.0/invalid-property-type.aurora.yaml (accepted), negative_test/aurora-1.0/invalid-relationship-type.aurora.yaml (accepted), negative_test/aurora-1.0/invalid-resolve-type.aurora.yaml (accepted)
- `schemastore/aurora-2.0.json::Aurora Agile Meta Framework (7)` — `accepted 'negative_test/aurora-2.0/invalid-additional-api-excluded-layers-duplicate.aurora.yaml' though valid: false`
  - cases: negative_test/aurora-2.0/invalid-additional-api-excluded-layers-duplicate.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-additional-api-excluded-layers-empty.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-additional-api-excluded-layers-unknown-layer.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-additional-property.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-array-element-type.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-encrypted-type.aurora.yaml (accepted), … and 19 more
- `schemastore/ava.json::AVA Config Schema (7)` — `accepted 'negative_test/ava/additional_properties_fails.json' though valid: false`
  - cases: negative_test/ava/additional_properties_fails.json (accepted), negative_test/ava/concurrency-negative.json (accepted), negative_test/ava/invalid_timeout_fails.json (accepted), negative_test/ava/require-empty-argument-array.json (accepted)
- `schemastore/bigconfig.json::Bigconfig (7)` — `accepted 'negative_test/bigconfig/invalid-row-creation-time.yaml' though valid: false`
  - cases: negative_test/bigconfig/invalid-row-creation-time.yaml (accepted), negative_test/bigconfig/invalid-saved-metric-def.yaml (accepted), negative_test/bigconfig/invalid-type-bigconfig.yaml (accepted)
- `schemastore/bosh-deploy-config.json::bosh-deploy-config (7)` — `accepted 'negative_test/bosh-deploy-config/exclude-only.yaml' though valid: false`
  - cases: negative_test/bosh-deploy-config/exclude-only.yaml (accepted), negative_test/bosh-deploy-config/include-and-exclude.yaml (accepted), negative_test/bosh-deploy-config/include-only.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-and-exclude.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-and-include.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-only.yaml (accepted), … and 1 more
- `schemastore/bosh-ops-file.json::BOSH Ops File (7)` — `accepted 'negative_test/bosh-ops-file/missing-type.yaml' though valid: false`
  - cases: negative_test/bosh-ops-file/missing-type.yaml (accepted), negative_test/bosh-ops-file/remove-missing-path.yaml (accepted), negative_test/bosh-ops-file/replace-missing-path.yaml (accepted), negative_test/bosh-ops-file/replace-missing-value.yaml (accepted)
- `schemastore/browser.i18n.json::browser.i18n messages.json translation file (7)` — `accepted 'negative_test/browser.i18n/key_cannot_start_with_two_at.json' though valid: false`
  - cases: negative_test/browser.i18n/key_cannot_start_with_two_at.json (accepted)
- `schemastore/buf.gen.json::buf.gen.yaml (7)` — `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml (accepted), negative_test/buf.gen/buf.gen.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.json::buf.yaml (7)` — `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf/buf.unknown-top-level-key.yaml (accepted), negative_test/buf/buf.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.work.json::buf.work.yaml (7)` — `accepted 'negative_test/buf.work/buf.work.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.work/buf.work.unknown-top-level-key.yaml (accepted)
- `schemastore/bxci.schema-2.x.json::bxci.schema-2.x (7)` — `accepted 'negative_test/bxci.schema-2.x/bxci-cache-with-unknown-types.yml' though valid: false`
  - cases: negative_test/bxci.schema-2.x/bxci-cache-with-unknown-types.yml (accepted), negative_test/bxci.schema-2.x/bxci-output-docker-wrong-args.yml (accepted), negative_test/bxci.schema-2.x/bxci-output-with-additional-properties.yml (accepted), negative_test/bxci.schema-2.x/bxci-output-with-invalid-vulnerability-scan.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-parallel-stage-no-stages.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-singe-stage-no-steps.yml (accepted), … and 3 more
- `schemastore/chart.json::Helm Chart.yaml (7)` — `accepted 'negative_test/chart/v2-with-depends-on.json' though valid: false`
  - cases: negative_test/chart/v2-with-depends-on.json (accepted), negative_test/chart/v2-with-depends-on.yaml (accepted)
- `schemastore/chezmoi.json::chezmoi configuration (7)` — `accepted 'negative_test/chezmoi/env-and-script-env.toml' though valid: false`
  - cases: negative_test/chezmoi/env-and-script-env.toml (accepted), negative_test/chezmoi/git-template-conflict.toml (accepted), negative_test/chezmoi/hook-command-and-script.toml (accepted), negative_test/chezmoi/invalid-add-secrets.toml (accepted), negative_test/chezmoi/invalid-encryption.toml (accepted), negative_test/chezmoi/invalid-entry-type.toml (accepted), … and 6 more
- `schemastore/chrome-extension-locales-messages.json::chrome-extension-locales-messages (7)` — `accepted 'negative_test/chrome-extension-locales-messages/invalid-message-key.json' though valid: false`
  - cases: negative_test/chrome-extension-locales-messages/invalid-message-key.json (accepted)
- `schemastore/chrome-manifest.json::JSON schema for Google Chrome extension manifest files (7)` — `accepted 'negative_test/chrome-manifest/v3_browser_action_is_no_longer_in_the_root_issue_1986.json' though valid: false`
  - cases: negative_test/chrome-manifest/v3_browser_action_is_no_longer_in_the_root_issue_1986.json (accepted), negative_test/chrome-manifest/v3_global_command_key_must_end_in_number.json (accepted), negative_test/chrome-manifest/v3_global_command_key_must_include_shift.json (accepted), negative_test/chrome-manifest/v3_page_action_is_no_longer_in_the_root_issue_1986.json (accepted), negative_test/chrome-manifest/v3_unknown_media_key.json (accepted)
- `schemastore/claude-code-plugin-manifest.json::Claude Code Plugin Manifest (7)` — `accepted 'negative_test/claude-code-plugin-manifest/user-config-options-empty-value.json' though valid: false`
  - cases: negative_test/claude-code-plugin-manifest/user-config-options-empty-value.json (accepted)
- `schemastore/cloud-run-v1.json::Cloud Run Admin API (7)` — `accepted 'negative_test/cloud-run-v1/incorrect-name.yaml' though valid: false`
  - cases: negative_test/cloud-run-v1/incorrect-name.yaml (accepted), negative_test/cloud-run-v1/incorrect-port.yaml (accepted)
- `schemastore/codecov.json::JSON schema for Codecov configuration files (7)` — `accepted 'negative_test/codecov/missing-default.json' though valid: false`
  - cases: negative_test/codecov/missing-default.json (accepted), negative_test/codecov/threshold-boolean.yml (accepted), negative_test/codecov/wrong-patch.json (accepted)
- `schemastore/codex-hooks.json::Codex hooks configuration (7)` — `accepted 'negative_test/codex-hooks/fractional-timeout.json' though valid: false`
  - cases: negative_test/codex-hooks/fractional-timeout.json (accepted), negative_test/codex-hooks/missing-command.json (accepted), negative_test/codex-hooks/unknown-root-metadata.json (accepted)
- `schemastore/commit-check.json::commit-check (7)` — `accepted 'negative_test/commit-check/enum-violation.toml' though valid: false`
  - cases: negative_test/commit-check/enum-violation.toml (accepted), negative_test/commit-check/minimum-violation.toml (accepted)
- `schemastore/complexipy.json::complexipy (7)` — `accepted 'negative_test/complexipy/invalid-diagnostic-range.toml' though valid: false`
  - cases: negative_test/complexipy/invalid-diagnostic-range.toml (accepted), negative_test/complexipy/invalid-enum.toml (accepted), negative_test/complexipy/invalid-hover.toml (accepted), negative_test/complexipy/unknown-key.toml (accepted)
- `schemastore/contextive-glossary.json::contextive-glossary (7)` — `accepted 'negative_test/contextive-glossary/empty-imports.yml' though valid: false`
  - cases: negative_test/contextive-glossary/empty-imports.yml (accepted), negative_test/contextive-glossary/missing-context-and-imports.yml (accepted), negative_test/contextive-glossary/missing-context-terms.yml (accepted), negative_test/contextive-glossary/missing-term-name.yml (accepted)
- `schemastore/crucible-code-schema.json::crucible configuration (7)` — `accepted 'negative_test/crucible-code-schema/an-agent-with-no-executable.json' though valid: false`
  - cases: negative_test/crucible-code-schema/an-agent-with-no-executable.json (accepted), negative_test/crucible-code-schema/an-mcp-server-with-no-command.json (accepted), negative_test/crucible-code-schema/duplicate-sandbox-path.json (accepted), negative_test/crucible-code-schema/excessive-sandbox-concurrency.json (accepted), negative_test/crucible-code-schema/excessive-sandbox-output.json (accepted), negative_test/crucible-code-schema/not-a-catalog-key.json (accepted), … and 34 more
- `schemastore/dep-sync.json::dep_sync workspace manifest (7)` — `accepted 'negative_test/dep-sync/absolute-clone-root.yaml' though valid: false`
  - cases: negative_test/dep-sync/absolute-clone-root.yaml (accepted), negative_test/dep-sync/escaping-clone-root.yaml (accepted), negative_test/dep-sync/legacy-projects.yaml (accepted), negative_test/dep-sync/null-boolean.yaml (accepted), negative_test/dep-sync/package-glob.yaml (accepted), negative_test/dep-sync/unknown-workspace-key.yaml (accepted)
- `schemastore/docker-bake.json::Docker Bake JSON Schema (7)` — `accepted 'negative_test/docker-bake/target-network-unknown-mode.json' though valid: false`
  - cases: negative_test/docker-bake/target-network-unknown-mode.json (accepted), negative_test/docker-bake/target-resources-unknown-key.json (accepted)
- `schemastore/drupal-services.json::JSON schema for Drupal services file (7)` — `accepted 'negative_test/drupal-services/drupal-services-alias.yml' though valid: false`
  - cases: negative_test/drupal-services/drupal-services-alias.yml (accepted), negative_test/drupal-services/drupal-services-arguments.yml (accepted), negative_test/drupal-services/drupal-services-autoconfigure.yml (accepted), negative_test/drupal-services/drupal-services-autowire.yml (accepted), negative_test/drupal-services/drupal-services-decoration.yml (accepted)
- `schemastore/dust.json::Dust configuration (7)` — `accepted 'negative_test/dust/negative-integer.toml' though valid: false`
  - cases: negative_test/dust/negative-integer.toml (accepted)
- `schemastore/enonic-xp-style-8.0.0-B4.json::enonic-xp-style-8.0.0-B4 (2020-12)` — `accepted 'negative_test/enonic-xp-style-8.0.0-B4/invalid-style-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-style-8.0.0-B4/invalid-style-descriptor.yaml (accepted)
- `schemastore/enonic-xp-style-8.0.0-B5.json::enonic-xp-style-8.0.0-B5 (2020-12)` — `accepted 'negative_test/enonic-xp-style-8.0.0-B5/invalid-style-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-style-8.0.0-B5/invalid-style-descriptor.yaml (accepted)
- `schemastore/enonic-xp-style-8.0.0.json::enonic-xp-style-8.0.0 (2020-12)` — `accepted 'negative_test/enonic-xp-style-8.0.0/invalid-style-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-style-8.0.0/invalid-style-descriptor.yaml (accepted)
- `schemastore/github-cli-config.json::GitHub CLI configuration (7)` — `accepted 'negative_test/github-cli-config/invalid-alias.yml' though valid: false`
  - cases: negative_test/github-cli-config/invalid-alias.yml (accepted), negative_test/github-cli-config/invalid-git-protocol.yml (accepted), negative_test/github-cli-config/invalid-telemetry.yml (accepted), negative_test/github-cli-config/unsupported-version.yml (accepted)
- `schemastore/github-cli-hosts.json::GitHub CLI hosts configuration (7)` — `accepted 'negative_test/github-cli-hosts/invalid-git-protocol.yml' though valid: false`
  - cases: negative_test/github-cli-hosts/invalid-git-protocol.yml (accepted), negative_test/github-cli-hosts/invalid-host-spinner.yml (accepted), negative_test/github-cli-hosts/invalid-user-prompt.yml (accepted), negative_test/github-cli-hosts/invalid-user.yml (accepted)
- `schemastore/github-funding.json::GitHub Funding (7)` — `accepted 'negative_test/github-funding/buy_me_a_coffee-empty-string.json' though valid: false`
  - cases: negative_test/github-funding/buy_me_a_coffee-empty-string.json (accepted), negative_test/github-funding/community_bridge-empty-string.json (accepted), negative_test/github-funding/custom-array-bad-format.json (accepted), negative_test/github-funding/custom-array-bad-type.json (accepted), negative_test/github-funding/custom-array-not-unique.json (accepted), negative_test/github-funding/custom-array-too-long.json (accepted), … and 18 more
- `schemastore/github-prompt.json::GitHub Models prompt file (7)` — `accepted 'negative_test/github-prompt/bad-role.json' though valid: false`
  - cases: negative_test/github-prompt/bad-role.json (accepted), negative_test/github-prompt/empty-messages.json (accepted)
- `schemastore/github-secret-scanning.json::GitHub secret_scanning.yml (7)` — `accepted 'negative_test/github-secret-scanning/unknown-key.yml' though valid: false`
  - cases: negative_test/github-secret-scanning/unknown-key.yml (accepted)
- `schemastore/global.json::JSON schema for the .NET global configuration file (7)` — `accepted 'negative_test/global/must-have-full-semver-version.json' though valid: false`
  - cases: negative_test/global/must-have-full-semver-version.json (accepted), negative_test/global/must-use-valid-rollforward-value.json (accepted), negative_test/global/rollforward-requires-version.json (accepted)
- `schemastore/hws-config.json::Hardware Sentry configuration file (7)` — `accepted 'negative_test/hws-config/hws-config.yaml' though valid: false`
  - cases: negative_test/hws-config/hws-config.yaml (accepted)
- `schemastore/importmap.json::JSON schema for Import Maps files (7)` — `accepted 'negative_test/importmap/unknown_property.json' though valid: false`
  - cases: negative_test/importmap/unknown_property.json (accepted)
- `schemastore/jsontron-0.1.json::Jsontron 0.1 (2020-12)` — `accepted 'negative_test/jsontron-0.1/assert-empty-string.json' though valid: false`
  - cases: negative_test/jsontron-0.1/assert-empty-string.json (accepted), negative_test/jsontron-0.1/context-empty-string.json (accepted), negative_test/jsontron-0.1/rules-empty-array.json (accepted)
- `schemastore/kind-cluster.json::kind cluster configuration (7)` — `accepted 'negative_test/kind-cluster/invalid-kind.yaml' though valid: false`
  - cases: negative_test/kind-cluster/invalid-kind.yaml (accepted), negative_test/kind-cluster/invalid-role.yaml (accepted)
- `schemastore/kustomization.json::kustomization (7)` — `accepted 'negative_test/kustomization/3825.yml' though valid: false`
  - cases: negative_test/kustomization/3825.yml (accepted)
- … and 57 more

