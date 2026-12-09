# json-schema-rs 0.0.6

A young Rust generator (0.0.x) aimed at hand-written config schemas: the root
must be an object with `properties` or it refuses outright. Constraints come
out as attributes for its own validator, which serde ignores, so it's
measured on the little it does model.

_generated 2026-12-09T07:12:20Z_

**5 of 540 standard groups pass (0.9%)**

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
| 5 | 7 | 22 | 0 | 0 | 3 | 502 | 1 | 540 | 0.9% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 56 | 107 | 52.3% | 1664 | 3.4% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| additionalProperties.json | 0 | 1 | 0 | 0 | 0 | 0 | 8 | 0 | 9 | ❌❌❌❌❌🙈❌❌❌ |
| allOf.json | 1 | 1 | 0 | 0 | 0 | 0 | 10 | 0 | 12 | ✅🙈❌❌❌❌❌❌❌❌❌❌ |
| anchor-legacy.json | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 0 | 14 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| anchor.json | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 9 | ❌❌❌❌❌❌❌❌❌ |
| anyOf.json | 0 | 0 | 4 | 0 | 0 | 1 | 3 | 0 | 8 | 🚧🚧❌❌❌🚧🚧🦀 |
| boolean_schema.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| const.json | 0 | 0 | 0 | 0 | 0 | 0 | 17 | 0 | 17 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| contains.json | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 0 | 21 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| content.json | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 4 | ❌❌❌❌ |
| default.json | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 3 | ❌❌🦀 |
| dependentRequired.json | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 8 | ❌❌❌❌❌❌❌❌ |
| dependentSchemas.json | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 8 | ❌❌❌❌❌❌❌❌ |
| dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 0 | 21 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| enum.json | 1 | 0 | 0 | 0 | 0 | 0 | 16 | 0 | 17 | ❌❌❌✅❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-date.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-duration.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-email.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-hostname.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-idn-email.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-idn-hostname.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-ipv4.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-ipv6.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-iri-reference.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-iri.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-relative-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-unknown.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-uri-reference.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-uri-template.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-uri.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-uuid.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| id-legacy.json | 0 | 0 | 0 | 0 | 0 | 0 | 40 | 0 | 40 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| id.json | 0 | 0 | 0 | 0 | 0 | 0 | 25 | 0 | 25 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| if-then-else.json | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 12 | ❌❌❌❌❌❌❌❌❌❌❌❌ |
| infinite-loop-detection-legacy.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| infinite-loop-detection.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| items.json | 0 | 0 | 0 | 0 | 0 | 0 | 28 | 0 | 28 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| maxItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| maxLength.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| maxProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 3 | ❌❌❌ |
| maximum.json | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 5 | ❌❌❌❌❌ |
| minItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| minLength.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| minProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| minimum.json | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 5 | ❌❌❌❌❌ |
| multipleOf.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| not.json | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 9 | ❌❌❌❌❌❌❌❌❌ |
| oneOf.json | 0 | 0 | 6 | 0 | 0 | 1 | 4 | 0 | 11 | 🚧🚧❌❌❌❌🚧🚧🚧🚧🦀 |
| pattern.json | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 4 | ❌❌❌❌ |
| patternProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| properties.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| propertyNames.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| recursiveRef.json | 0 | 0 | 6 | 0 | 0 | 0 | 4 | 0 | 10 | ❌🚧🚧🚧🚧🚧🚧❌❌❌ |
| ref-legacy.json | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 0 | 14 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| ref.json | 0 | 0 | 0 | 0 | 0 | 0 | 23 | 0 | 23 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| required.json | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 5 | ❌❌❌❌❌ |
| type.json | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 12 | ❌❌❌❌❌❌❌❌❌❌❌❌ |
| unevaluatedItems.json | 0 | 0 | 3 | 0 | 0 | 0 | 44 | 0 | 47 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌🚧❌🚧❌❌❌❌❌❌❌❌❌❌❌❌❌❌🚧❌❌❌❌❌❌❌❌❌❌❌ |
| unevaluatedProperties.json | 3 | 5 | 3 | 0 | 0 | 0 | 33 | 1 | 45 | ❌❌❌🙈❌✅✅🙈❌❌❌🚧🚧🙈❌❌❌🙈❌❌❌❌❌❌❌❌✅❌🙈❌❌🚧❌❌🤯❌❌❌❌❌❌❌❌❌❌ |
| uniqueItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 10 | ❌❌❌❌❌❌❌❌❌❌ |
| vocabulary.json | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 4 | ❌❌❌❌ |
| **Total** | **5** | **7** | **22** | **0** | **0** | **3** | **502** | **1** | **540** |  |

### Failures

#### 🤯 `generation_panic` (1)

- `unevaluatedProperties.json::unevaluatedProperties + single cyclic ref (2020-12)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`

#### ❌ `generation_error` (502)

49 distinct first-line errors; most common:

- **324×** `schema at index 0: root schema must have type "object" and non-empty properties`
- **40×** `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- **26×** `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- **24×** `invalid JSON Schema: invalid type: map, expected a string`
- **16×** `invalid JSON Schema: invalid type: boolean 'false', expected struct JsonSchemaHelper`

Per group:

- `additionalProperties.json::additionalProperties being false does not allow other properties (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `additionalProperties.json::non-ASCII pattern with additionalProperties (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `additionalProperties.json::additionalProperties with schema (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `additionalProperties.json::additionalProperties can exist by itself (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `additionalProperties.json::additionalProperties are allowed by default (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `additionalProperties.json::additionalProperties with null valued instance properties (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `additionalProperties.json::additionalProperties with propertyNames (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `additionalProperties.json::dependentSchemas with additionalProperties (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `allOf.json::allOf simple types (2020-12)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `allOf.json::allOf with boolean schemas, all true (2020-12)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `allOf.json::allOf with boolean schemas, some false (2020-12)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `allOf.json::allOf with boolean schemas, all false (2020-12)` — `invalid JSON Schema: invalid type: boolean 'false', expected struct JsonSchemaHelper`
- `allOf.json::allOf with one empty schema (2020-12)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `allOf.json::allOf with two empty schemas (2020-12)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `allOf.json::allOf with the first empty schema (2020-12)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `allOf.json::allOf with the last empty schema (2020-12)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `allOf.json::nested allOf, to check validation semantics (2020-12)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `allOf.json::allOf combined with anyOf, oneOf (2020-12)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `anchor-legacy.json::Location-independent identifier (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `anchor-legacy.json::Location-independent identifier (id) (4)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (id) (4)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (id) (4)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `anchor-legacy.json::URN base URI with URN and anchor ref (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `anchor-legacy.json::URN base URI with URN and anchor ref (id) (4)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `anchor-legacy.json::anchor within remote ref (7)` — `schema at index 0: could not resolve $ref "http://localhost:1234/locationIndependentIdentifier.json#foo": UnsupportedRef { ref_str: "http://localhost:1234/locat…`
- `anchor-legacy.json::anchor within remote ref (id) (4)` — `schema at index 0: could not resolve $ref "http://localhost:1234/locationIndependentIdentifier.json#foo": UnsupportedRef { ref_str: "http://localhost:1234/locat…`
- `anchor-legacy.json::Location-independent identifier in remote ref (7)` — `schema at index 0: could not resolve $ref "http://localhost:1234/locationIndependentIdentifier.json#/definitions/refToInteger": UnsupportedRef { ref_str: "http:…`
- `anchor-legacy.json::Location-independent identifier in remote ref (id) (4)` — `schema at index 0: could not resolve $ref "http://localhost:1234/locationIndependentIdentifier.json#/definitions/refToInteger": UnsupportedRef { ref_str: "http:…`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (7)` — `schema at index 0: could not resolve $ref "http://localhost:1234/detached-ref.json#/definitions/foo": UnsupportedRef { ref_str: "http://localhost:1234/detached-…`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (id) (4)` — `schema at index 0: could not resolve $ref "http://localhost:1234/detached-ref.json#/definitions/foo": UnsupportedRef { ref_str: "http://localhost:1234/detached-…`
- `anchor.json::Location-independent identifier (2020-12)` — `schema at index 0: could not resolve $ref "#foo": UnsupportedFragment { ref_str: "#foo" }`
- `anchor.json::Location-independent identifier with absolute URI (2020-12)` — `schema at index 0: could not resolve $ref "http://localhost:1234/bar#foo": UnsupportedRef { ref_str: "http://localhost:1234/bar#foo" }`
- `anchor.json::Location-independent identifier with base URI change in subschema (2020-12)` — `schema at index 0: could not resolve $ref "http://localhost:1234/nested.json#foo": UnsupportedRef { ref_str: "http://localhost:1234/nested.json#foo" }`
- `anchor.json::same $anchor with different base uri (2020-12)` — `schema at index 0: could not resolve $ref "child1#my_anchor": UnsupportedRef { ref_str: "child1#my_anchor" }`
- `anchor.json::Reference an anchor with a non-relative URI (2020-12)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `anchor.json::URN base URI with URN and anchor ref (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `anchor.json::anchor within remote ref (2020-12)` — `schema at index 0: could not resolve $ref "http://localhost:1234/locationIndependentIdentifier.json#foo": UnsupportedRef { ref_str: "http://localhost:1234/locat…`
- `anchor.json::Location-independent identifier in remote ref (2020-12)` — `schema at index 0: could not resolve $ref "http://localhost:1234/locationIndependentIdentifier.json#/$defs/refToInteger": UnsupportedRef { ref_str: "http://loca…`
- `anchor.json::$ref to $ref finds detached $anchor (2020-12)` — `schema at index 0: could not resolve $ref "http://localhost:1234/detached-ref.json#/$defs/foo": UnsupportedRef { ref_str: "http://localhost:1234/detached-ref.js…`
- `anyOf.json::anyOf with boolean schemas, all true (2020-12)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `anyOf.json::anyOf with boolean schemas, some true (2020-12)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `anyOf.json::anyOf with boolean schemas, all false (2020-12)` — `invalid JSON Schema: invalid type: boolean 'false', expected struct JsonSchemaHelper`
- `boolean_schema.json::boolean schema 'true' (2020-12)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `boolean_schema.json::boolean schema 'false' (2020-12)` — `invalid JSON Schema: invalid type: boolean 'false', expected struct JsonSchemaHelper`
- `const.json::const validation (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `const.json::const with object (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `const.json::const with array (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `const.json::const with null (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- … and 452 more

#### 🦀 `compile_fail` (3)

- `anyOf.json::nested anyOf, to check validation semantics (2020-12)` — `error[E0428]: the name 'RootAnyOf' is defined multiple times`
- `default.json::the default keyword does not do anything if the property is missing (2020-12)` — `error[E0308]: mismatched types`
- `oneOf.json::nested oneOf, to check validation semantics (2020-12)` — `error[E0428]: the name 'RootOneOf' is defined multiple times`

#### 🚧 `false_reject` (22)

19 distinct first-line errors; most common:

- **4×** `integer matches at the outer level: invalid type: integer '1', expected string or map`
- **1×** `first anyOf valid (complex): unknown variant 'bar', expected 'Variant0' or 'Variant1'`
- **1×** `first anyOf valid: invalid type: integer '1', expected string or map`
- **1×** `first oneOf valid (complex): unknown variant 'bar', expected 'Variant0' or 'Variant1'`
- **1×** `first oneOf valid: invalid type: integer '1', expected string or map`

Per group:

- `anyOf.json::anyOf (2020-12)` — `first anyOf valid: invalid type: integer '1', expected string or map`
  - cases: first anyOf valid (rejected), second anyOf valid (rejected), both anyOf valid (rejected)
- `anyOf.json::anyOf with base schema (2020-12)` — `one anyOf valid: unknown variant 'foobar', expected 'Variant0' or 'Variant1'`
  - cases: one anyOf valid (rejected)
- `anyOf.json::anyOf complex types (2020-12)` — `first anyOf valid (complex): unknown variant 'bar', expected 'Variant0' or 'Variant1'`
  - cases: first anyOf valid (complex) (rejected), second anyOf valid (complex) (rejected), both anyOf valid (complex) (rejected)
- `anyOf.json::anyOf with one empty schema (2020-12)` — `string is valid: unknown variant 'foo', expected 'Variant0' or 'Variant1'`
  - cases: string is valid (rejected), number is valid (rejected)
- `oneOf.json::oneOf (2020-12)` — `first oneOf valid: invalid type: integer '1', expected string or map`
  - cases: first oneOf valid (rejected), second oneOf valid (rejected)
- `oneOf.json::oneOf with base schema (2020-12)` — `one oneOf valid: unknown variant 'foobar', expected 'Variant0' or 'Variant1'`
  - cases: one oneOf valid (rejected)
- `oneOf.json::oneOf complex types (2020-12)` — `first oneOf valid (complex): unknown variant 'bar', expected 'Variant0' or 'Variant1'`
  - cases: first oneOf valid (complex) (rejected), second oneOf valid (complex) (rejected)
- `oneOf.json::oneOf with empty schema (2020-12)` — `one valid - valid: unknown variant 'foo', expected 'Variant0' or 'Variant1'`
  - cases: one valid - valid (rejected)
- `oneOf.json::oneOf with required (2020-12)` — `first valid - valid: invalid value: map, expected map with a single key`
  - cases: first valid - valid (rejected), second valid - valid (rejected)
- `oneOf.json::oneOf with missing optional property (2020-12)` — `first oneOf valid: unknown variant 'bar', expected 'Variant0' or 'Variant1'`
  - cases: first oneOf valid (rejected), second oneOf valid (rejected)
- `recursiveRef.json::$recursiveRef without using nesting (2019-09)` — `integer matches at the outer level: invalid type: integer '1', expected string or map`
  - cases: integer matches at the outer level (rejected), single level match (rejected), two levels, properties match with inner definition (rejected)
- `recursiveRef.json::$recursiveRef with nesting (2019-09)` — `integer matches at the outer level: invalid type: integer '1', expected string or map`
  - cases: integer matches at the outer level (rejected), single level match (rejected), integer now matches as a property value (rejected), two levels, properties match with inner definition (rejected), two levels, properties match with $recursiveRef (rejected)
- `recursiveRef.json::$recursiveRef with $recursiveAnchor: false works like $ref (2019-09)` — `integer matches at the outer level: invalid type: integer '1', expected string or map`
  - cases: integer matches at the outer level (rejected), single level match (rejected), two levels, properties match with inner definition (rejected)
- `recursiveRef.json::$recursiveRef with no $recursiveAnchor works like $ref (2019-09)` — `integer matches at the outer level: invalid type: integer '1', expected string or map`
  - cases: integer matches at the outer level (rejected), single level match (rejected), two levels, properties match with inner definition (rejected)
- `recursiveRef.json::$recursiveRef with no $recursiveAnchor in the initial target schema resource (2019-09)` — `leaf node matches: recursion uses the inner schema: unknown variant 'foo', expected 'Variant0' or 'Variant1'`
  - cases: leaf node matches: recursion uses the inner schema (rejected)
- `recursiveRef.json::$recursiveRef with no $recursiveAnchor in the outer schema resource (2019-09)` — `leaf node matches: recursion only uses inner schema: unknown variant 'foo', expected 'Variant0' or 'Variant1'`
  - cases: leaf node matches: recursion only uses inner schema (rejected)
- `unevaluatedItems.json::unevaluatedItems with anyOf (prefixItems) (2020-12)` — `when one schema matches and has no unevaluated items: invalid type: sequence, expected string or map`
  - cases: when one schema matches and has no unevaluated items (rejected), when two schemas match and has no unevaluated items (rejected)
- `unevaluatedItems.json::unevaluatedItems with oneOf (prefixItems) (2020-12)` — `with no unevaluated items: invalid type: sequence, expected string or map`
  - cases: with no unevaluated items (rejected)
- `unevaluatedItems.json::item is evaluated in an uncle schema to unevaluatedItems (prefixItems) (2020-12)` — `no extra items: unknown variant 'foo', expected 'Variant0'`
  - cases: no extra items (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with anyOf (2020-12)` — `when one matches and has no unevaluated properties: invalid value: map, expected map with a single key`
  - cases: when one matches and has no unevaluated properties (rejected), when two match and has no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with oneOf (2020-12)` — `with no unevaluated properties: invalid value: map, expected map with a single key`
  - cases: with no unevaluated properties (rejected)
- `unevaluatedProperties.json::property is evaluated in an uncle schema to unevaluatedProperties (2020-12)` — `no extra properties: unknown variant 'foo', expected 'Variant0'`
  - cases: no extra properties (rejected)

#### 🙈 `false_accept` (7)

5 distinct first-line errors; most common:

- **3×** `accepted 'with unevaluated properties' though valid: false`
- **1×** `accepted 'mismatch base schema' though valid: false`
- **1×** `accepted 'properties defined in allOf are not examined' though valid: false`
- **1×** `accepted 'with additional properties' though valid: false`
- **1×** `accepted 'with nested unevaluated properties' though valid: false`

Per group:

- `additionalProperties.json::additionalProperties does not look in applicators (2020-12)` — `accepted 'properties defined in allOf are not examined' though valid: false`
  - cases: properties defined in allOf are not examined (accepted)
- `allOf.json::allOf with base schema (2020-12)` — `accepted 'mismatch base schema' though valid: false`
  - cases: mismatch base schema (accepted), mismatch second allOf (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with adjacent properties (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with nested properties (2020-12)` — `accepted 'with additional properties' though valid: false`
  - cases: with additional properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with not (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with dependentSchemas (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::nested unevaluatedProperties, outer true, inner false, properties inside (2020-12)` — `accepted 'with nested unevaluated properties' though valid: false`
  - cases: with nested unevaluated properties (accepted)

## Optional

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 0 | 0 | 98 | 0 | 98 | 0.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 0 | 0 | - | 1006 | 0.0% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-date.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-duration.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-email.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-hostname.json | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 3 | ❌❌❌ |
| format-idn-email.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-idn-hostname.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| format-ipv4.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-ipv6.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-iri-reference.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-iri.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-relative-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-uri-reference.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-uri-template.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-uri.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-uuid.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/bignum.json | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 0 | 14 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| optional/content.json | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 3 | ❌❌❌ |
| optional/cross-draft.json | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 4 | ❌❌❌❌ |
| optional/dependencies-compatibility.json | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 0 | 7 | ❌❌❌❌❌❌❌ |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/ecmascript-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 20 | 0 | 20 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| optional/float-overflow.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/format-assertion.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| optional/format-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| optional/format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/non-bmp-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| optional/non-schemas.json | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 0 | 13 | ❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| optional/zero-terminated-floats.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| **Total** | **0** | **0** | **0** | **0** | **0** | **0** | **98** | **0** | **98** |  |

### Failures

#### ❌ `generation_error` (98)

10 distinct first-line errors; most common:

- **84×** `schema at index 0: root schema must have type "object" and non-empty properties`
- **3×** `schema at index 0: could not resolve $ref "#my_anchor": UnsupportedFragment { ref_str: "#my_anchor" }`
- **2×** `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- **2×** `schema at index 0: could not resolve $ref "https://localhost:1234/id/my_identifier.json": UnsupportedRef { ref_str: "https://localhost:1234/id/my_identifier.jso…`
- **2×** `schema at index 0: could not resolve $ref "https://localhost:1234/unknownKeyword/my_identifier.json": UnsupportedRef { ref_str: "https://localhost:1234/unknownK…`

Per group:

- `format-date-time.json::validation of date-time strings (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-date.json::validation of date strings (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-duration.json::validation of duration strings (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-email.json::validation of e-mail addresses (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-email.json::validation of e-mail addresses against the RFC 5321 Mailbox rule (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-hostname.json::validation of host names (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-hostname.json::validation of host names without IDNA rules (6)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-hostname.json::validation of A-label (punycode) host names (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-idn-email.json::validation of an internationalized e-mail addresses (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-idn-hostname.json::validation of internationalized host names (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-idn-hostname.json::validation of separators in internationalized host names (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-ipv4.json::validation of IP addresses (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-ipv6.json::validation of IPv6 addresses (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-iri-reference.json::validation of IRI References (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-iri.json::validation of IRIs (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-json-pointer.json::validation of JSON-pointers (JSON String Representation) (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-regex.json::validation of regular expressions (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-relative-json-pointer.json::validation of Relative JSON Pointers (RJP) (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-time.json::validation of time strings (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-uri-reference.json::validation of URI References (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-uri-template.json::validation of URI-Templates (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-uri.json::validation of URIs (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `format-uuid.json::uuid format (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::integer (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::number (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::string (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::maximum integer comparison (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::float comparison with high precision (boolean) (4)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::float comparison with high precision (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::minimum integer comparison (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::float comparison with high precision on negative numbers (boolean) (4)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::float comparison with high precision on negative numbers (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::enum comparison with high precision (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::const comparison with high precision (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::all integers are multiples of 0.5, if overflow is handled (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::uniqueItems comparison with high precision (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/bignum.json::multipleOf with integers above 2^53 (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/content.json::validation of string-encoded content based on media type (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/content.json::validation of binary string-encoding (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/content.json::validation of binary-encoded media type documents (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2019) (7)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2020) (2019-09)` — `schema at index 0: could not resolve $ref "http://localhost:1234/draft2020-12/prefixItems.json": UnsupportedRef { ref_str: "http://localhost:1234/draft2020-12/p…`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (7) (2020-12)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (2019) (2020-12)` — `schema at index 0: could not resolve $ref "http://localhost:1234/draft2019-09/ignore-prefixItems.json": UnsupportedRef { ref_str: "http://localhost:1234/draft20…`
- `optional/dependencies-compatibility.json::single dependency (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/dependencies-compatibility.json::empty dependents (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/dependencies-compatibility.json::multiple dependents required (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/dependencies-compatibility.json::dependencies with escaped characters (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/dependencies-compatibility.json::single schema dependency (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `optional/dependencies-compatibility.json::boolean subschemas (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- … and 48 more

## Compound

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 4 | 0 | 0 | 0 | 1 | 0 | 5 | 0.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 15 | 27 | 55.6% | 34 | 44.1% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| compound/externally-tagged-union.json | 0 | 0 | 4 | 0 | 0 | 0 | 1 | 0 | 5 | 🚧🚧🚧🚧❌ |
| **Total** | **0** | **0** | **4** | **0** | **0** | **0** | **1** | **0** | **5** |  |

### Failures

#### ❌ `generation_error` (1)

- `compound/externally-tagged-union.json::a string enum sent the map form of a unit variant (2020-12)` — `schema at index 0: root schema must have type "object" and non-empty properties`

#### 🚧 `false_reject` (4)

- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads inline (2020-12)` — `circle alone is valid: unknown variant 'circle', expected 'Variant0' or 'Variant1'`
  - cases: circle alone is valid (rejected), square alone is valid (rejected), circle plus an unrelated key is valid (rejected), an unrelated key before the variant key is valid (rejected)
- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads by $ref (2020-12)` — `circle alone is valid: unknown variant 'circle', expected 'Variant0' or 'Variant1'`
  - cases: circle alone is valid (rejected), square alone is valid (rejected), circle plus an unrelated key is valid (rejected), an unrelated key before the variant key is valid (rejected)
- `compound/externally-tagged-union.json::oneOf of objects with one required key each and additionalProperties false (2020-12)` — `circle alone is valid: unknown variant 'circle', expected 'Variant0' or 'Variant1'`
  - cases: circle alone is valid (rejected), square alone is valid (rejected)
- `compound/externally-tagged-union.json::oneOf mixing a unit variant and a data variant (2020-12)` — `the unit variant as a string is valid: unknown variant 'A', expected 'Variant0' or 'Variant1'`
  - cases: the unit variant as a string is valid (rejected), the data variant is valid (rejected)

## Upcoming

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 0 | 0 | 25 | 0 | 25 | 0.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 0 | 0 | - | 90 | 0.0% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 12 | ❌❌❌❌❌❌❌❌❌❌❌❌ |
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| proposals/propertyDependencies/additionalProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| proposals/propertyDependencies/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| proposals/propertyDependencies/propertyDependencies.json | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 3 | ❌❌❌ |
| proposals/propertyDependencies/unevaluatedProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| unevaluatedItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| unevaluatedProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| **Total** | **0** | **0** | **0** | **0** | **0** | **0** | **25** | **0** | **25** |  |

### Failures

#### ❌ `generation_error` (25)

1 distinct first-line errors; most common:

- **25×** `no json-schema-rs SpecVersion for suite draft "v1"`

Per group:

- `dynamicRef.json::A $dynamicRef to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `format-date-time.json::validation of date-time strings with RFC 9557 suffixes (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `format-time.json::leap seconds are not valid times (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `proposals/propertyDependencies/additionalProperties.json::propertyDependencies with additionalProperties (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `proposals/propertyDependencies/dynamicRef.json::multiple dynamic paths to the $dynamicRef keyword (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `proposals/propertyDependencies/dynamicRef.json::$dynamicAnchor inside propertyDependencies (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `proposals/propertyDependencies/propertyDependencies.json::propertyDependencies doesn't act on non-objects (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `proposals/propertyDependencies/propertyDependencies.json::propertyDependencies doesn't act on non-string property values (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `proposals/propertyDependencies/propertyDependencies.json::multiple options selects the right one (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `proposals/propertyDependencies/unevaluatedProperties.json::unevaluatedProperties can see inside propertyDependencies (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `proposals/propertyDependencies/unevaluatedProperties.json::propertyDependencies with unevaluatedProperties (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `unevaluatedItems.json::unevaluatedItems with $dynamicRef (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (v1)` — `no json-schema-rs SpecVersion for suite draft "v1"`

## SchemaStore

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 90 | 12 | 30 | 4 | 0 | 377 | 223 | 35 | 771 | 11.7% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 267 | 343 | 77.8% | 3970 | 6.7% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| schemastore/a* | 9 | 2 | 9 | 0 | 0 | 77 | 20 | 7 | 124 | 🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀✅🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀✅❌🙈🦀✅🚧🚧🦀✅✅🤯🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀❌❌❌🙈🦀🤯🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀✅🚧❌❌🦀❌🦀🦀🦀❌🦀✅❌🚧❌❌🦀🦀🤯🤯🤯🤯🦀🤯❌🦀❌❌❌❌🦀🚧🚧❌❌❌❌✅🚧✅🚧🚧 |
| schemastore/b* | 7 | 2 | 3 | 0 | 0 | 14 | 11 | 0 | 37 | ❌❌✅🦀❌❌🦀❌🚧❌🦀✅🚧🦀❌✅🦀🦀🦀✅❌🙈🙈✅🦀🚧✅🦀❌❌🦀✅🦀🦀🦀🦀❌ |
| schemastore/c* | 9 | 0 | 3 | 0 | 0 | 24 | 19 | 2 | 57 | ❌🦀🦀❌🦀❌✅🦀✅🦀❌🦀🦀❌🦀🦀❌❌❌❌🦀❌✅🚧🦀❌❌🦀✅❌🦀🦀🦀🦀🦀🤯🦀❌✅🦀🦀❌❌❌❌❌🦀🤯✅✅🚧🦀🦀✅✅🚧🦀 |
| schemastore/d* | 4 | 1 | 3 | 0 | 0 | 15 | 23 | 0 | 46 | 🚧❌❌🦀✅✅🦀❌❌🦀❌🦀🦀❌🦀❌❌❌❌🦀🦀🦀❌🦀🚧❌🦀✅✅❌❌❌❌❌❌❌❌❌❌🦀🦀❌🦀🚧🦀🙈 |
| schemastore/e* | 4 | 0 | 0 | 3 | 0 | 58 | 12 | 1 | 78 | ❌✅🦀✅🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🤪🤪🤪🦀🦀🦀🦀🦀🦀🦀🦀🦀✅🦀❌❌❌🦀🦀✅🦀🤯🦀❌❌❌❌❌❌❌❌ |
| schemastore/f* | 2 | 0 | 0 | 0 | 0 | 1 | 6 | 1 | 10 | ✅❌❌✅❌🤯❌❌❌🦀 |
| schemastore/g* | 11 | 1 | 1 | 0 | 0 | 19 | 5 | 2 | 39 | 🦀✅🦀🦀❌✅✅✅✅🦀🦀✅🦀🤯🦀❌🦀🦀✅🦀❌🦀✅✅🦀❌🦀🚧🦀🙈✅✅🤯🦀🦀🦀❌🦀🦀 |
| schemastore/h* | 4 | 0 | 0 | 0 | 0 | 12 | 5 | 1 | 22 | 🦀🦀❌❌🦀🦀✅🦀🦀🦀❌❌✅🦀✅🤯🦀🦀🦀❌✅🦀 |
| schemastore/i* | 1 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 5 | ✅🦀🦀🦀🦀 |
| schemastore/j* | 1 | 0 | 0 | 0 | 0 | 6 | 11 | 2 | 20 | ❌🦀❌❌❌❌❌❌❌❌❌🦀🤯🦀✅❌🤯🦀🦀🦀 |
| schemastore/k* | 0 | 0 | 0 | 0 | 0 | 4 | 8 | 1 | 13 | ❌❌🦀❌❌❌❌❌🦀🦀🦀❌🤯 |
| schemastore/l* | 1 | 1 | 3 | 1 | 0 | 14 | 3 | 0 | 23 | 🦀❌🦀🦀🦀🦀🦀🦀❌🦀🦀🚧🚧🙈🦀🦀🦀❌✅🦀🦀🚧🤪 |
| schemastore/m* | 5 | 0 | 1 | 0 | 0 | 19 | 21 | 0 | 46 | 🦀🦀❌🦀🚧🦀❌❌❌🦀🦀✅🦀❌❌❌🦀❌✅🦀❌❌❌❌❌✅❌❌🦀🦀❌✅✅🦀🦀❌🦀🦀🦀❌🦀🦀🦀❌❌❌ |
| schemastore/n* | 1 | 0 | 2 | 0 | 0 | 9 | 2 | 1 | 15 | 🤯❌🦀🚧✅🚧🦀🦀🦀🦀🦀❌🦀🦀🦀 |
| schemastore/o* | 7 | 0 | 1 | 0 | 0 | 2 | 3 | 2 | 15 | ✅❌✅❌🤯🤯🦀✅✅🚧🦀✅✅✅❌ |
| schemastore/p* | 3 | 2 | 2 | 0 | 0 | 19 | 19 | 4 | 49 | ❌❌🦀🦀🙈🙈🦀🦀✅🚧❌🦀🦀❌✅🦀❌🤯🦀🦀🤯🦀❌🦀🦀🦀❌❌❌❌❌❌✅❌❌❌🦀🦀🦀🦀🚧❌🤯❌🦀🦀🤯❌❌ |
| schemastore/q* | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 4 | 🦀🦀🦀🦀 |
| schemastore/r* | 4 | 0 | 0 | 0 | 0 | 10 | 5 | 1 | 20 | 🦀✅❌✅❌❌✅❌🦀🦀🦀❌🦀🦀🦀🦀🦀🦀✅🤯 |
| schemastore/s* | 6 | 0 | 2 | 0 | 0 | 21 | 21 | 6 | 56 | ❌🦀✅🦀🦀🤯🤯🤯🤯❌❌❌❌❌❌❌❌❌🦀🦀❌❌❌❌🦀🦀🦀✅🦀❌🦀🦀❌🚧🚧🦀❌🦀✅🦀❌🦀🤯🤯❌🦀✅🦀🦀🦀❌🦀❌✅🦀✅ |
| schemastore/t* | 5 | 2 | 0 | 0 | 0 | 21 | 15 | 2 | 45 | 🦀🤯🦀❌✅🦀🦀🦀🦀🙈🦀🦀❌🦀❌✅🦀🦀🦀🦀❌🙈❌🦀❌❌✅✅❌❌🦀❌🦀❌🦀🦀❌🦀🤯🦀✅❌🦀❌❌ |
| schemastore/u* | 0 | 1 | 0 | 0 | 0 | 5 | 2 | 1 | 9 | 🦀🦀🤯🦀🦀🙈❌❌🦀 |
| schemastore/v* | 4 | 0 | 0 | 0 | 0 | 7 | 4 | 0 | 15 | ✅🦀❌🦀🦀🦀❌🦀❌❌✅✅✅🦀🦀 |
| schemastore/w* | 1 | 0 | 0 | 0 | 0 | 8 | 2 | 1 | 12 | 🦀🦀🤯🦀🦀🦀✅🦀🦀🦀❌❌ |
| schemastore/x* | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| schemastore/y* | 1 | 0 | 0 | 0 | 0 | 2 | 1 | 0 | 4 | 🦀🦀✅❌ |
| schemastore/z* | 0 | 0 | 0 | 0 | 0 | 1 | 5 | 0 | 6 | ❌❌❌🦀❌❌ |
| **Total** | **90** | **12** | **30** | **4** | **0** | **377** | **223** | **35** | **771** |  |

### Failures

#### 🤯 `generation_panic` (35)

2 distinct first-line errors; most common:

- **21×** `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- **14×** `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`

Per group:

- `schemastore/aiproj-1.0.json::aiproj (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/allstar-action.json::Allstar Action policy configuration (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/aurora-1.1.json::Aurora Agile Meta Framework (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/aurora-1.2.json::Aurora Agile Meta Framework (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/aurora-1.3.json::Aurora Agile Meta Framework (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/aurora-2.0.json::Aurora Agile Meta Framework (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/avro-avsc.json::Avro Schema Definition (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/codecov.json::JSON schema for Codecov configuration files (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/component.json::JSON schema for component.json files (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/evolving-resolutive-process-notation-1.0.json::evolving resolutive process notation (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/fly.json::Fly.io config schema (fly.toml) (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/github-action.json::github-action (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/grpc-api-gateway.json::Config (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/host.json::JSON schema for Azure Functions host.json files (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/jscsrc.json::JSON schema for JSCS configuration files (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/jsone.json::JSON-e templates (2019-09)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/kustomization.json::kustomization (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/nest-cli.json::Nest CLI configuration (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/okf-0.1.json::OKF Knowledge Graph (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/okf-0.2.json::OKF Knowledge Graph (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/plagiarize-me.json::Plagiarize Me Configuration (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/pnpm-workspace.json::pnpm Workspace Specification (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/pubspec.json::Pubspec (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/pulumi.json::Pulumi Project (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/ryl.json::ryl TOML config (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/sarif-1.0.0.json::Static Analysis Results Format (SARIF) Version 1.0.0 JSON Schema (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/sarif-2.0.0-csd.2.beta.2018-10-10.json::Static Analysis Results Format (SARIF) Version 2.0.0-csd.2.beta.2018-10-10 JSON Schema (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/sarif-2.0.0-csd.2.beta.2019-01-09.json::Static Analysis Results Format (SARIF) Version 2.0.0-csd.2.beta.2019-01-09 JSON Schema (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/sarif-2.0.0-csd.2.beta.2019-01-24.json::Static Analysis Results Format (SARIF) Version 2.0.0-csd.2.beta.2019-01-24 JSON Schema (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/specif-1.0.json::JSON-Schema for SpecIF v1.0 (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/specif-1.1.json::JSON-Schema for SpecIF v1.1 (2019-09)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/task.json::task (7)` — `enum name for string enum at <registry>/json-schema-rs-0.0.6/src/code_gen/rust_backend.rs:2226`
- `schemastore/typo3-form-definition.json::TYPO3 form definition (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/unist.json::JSON schema for unist syntax trees (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/web-types.json::JSON schema for Web-Types (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`

#### ❌ `generation_error` (223)

54 distinct first-line errors; most common:

- **69×** `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- **39×** `schema at index 0: root schema must have type "object" and non-empty properties`
- **25×** `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- **22×** `invalid JSON Schema: invalid type: map, expected a string`
- **7×** `invalid JSON Schema: invalid type: boolean 'false', expected struct JsonSchemaHelper`

Per group:

- `schemastore/accelerator.json::accelerator (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/airlock-microgateway-3.0.json::airlock-microgateway-3.0 (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/airlock-microgateway-3.1.json::airlock-microgateway-3.1 (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/airlock-microgateway-3.2.json::airlock-microgateway-3.2 (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/anywork-ac-1.0.json::AnyWork Automation config (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/anywork-ac-1.1.json::AnyWork Automation Configuration schema (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/app-config.json::Application Configuration Schema (7)` — `invalid JSON Schema: invalid type: map, expected a string`
- `schemastore/appveyor.json::JSON schema for AppVeyor CI configuration files (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/asconfig-schema.json::JSON schema for asconfig.json (7)` — `schema at index 0: could not resolve $ref "#/definitions/compilerOptions/properties/bindings/definitions/bindings": UnsupportedFragment { ref_str: "#/definition…`
- `schemastore/aspire-8.0.json::aspire-8.0 (7)` — `invalid JSON Schema: invalid type: boolean 'false', expected struct JsonSchemaHelper`
- `schemastore/assetlinks.json::Google Digital Assetlinks (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `schemastore/aws-cdk-appconfig-featureflags-1.0.0.json::aws-cdk-appconfig-featureflags-1.0.0 (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/azure-deviceupdate-import-manifest-4.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 4.0 (7)` — `schema at index 0: could not resolve $ref "azure-deviceupdate-manifest-definitions-4.0.json#/definitions/compatibility": UnsupportedRef { ref_str: "azure-device…`
- `schemastore/azure-deviceupdate-import-manifest-5.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 5.0 (7)` — `schema at index 0: could not resolve $ref "azure-deviceupdate-manifest-definitions-5.0.json#/definitions/compatibility": UnsupportedRef { ref_str: "azure-device…`
- `schemastore/azure-deviceupdate-update-manifest-4.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `schema at index 0: could not resolve $ref "azure-deviceupdate-manifest-definitions-4.0.json#/definitions/updateId": UnsupportedRef { ref_str: "azure-deviceupdat…`
- `schemastore/azure-deviceupdate-update-manifest-5.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `schema at index 0: could not resolve $ref "azure-deviceupdate-manifest-definitions-5.0.json#/definitions/updateId": UnsupportedRef { ref_str: "azure-deviceupdat…`
- `schemastore/azure-iot-edge-deployment-template-1.0.json::JSON schema for Azure IoT Edge Deployment Template version 1.0 (7)` — `schema at index 0: could not resolve $ref "azure-iot-edge-deployment-1.0.json#/properties/modulesContent/properties/$edgeHub": UnsupportedRef { ref_str: "azure-…`
- `schemastore/azure-iot-edge-deployment-template-2.0.json::JSON schema for Azure IoT Edge Deployment Template version 2.0 (7)` — `schema at index 0: could not resolve $ref "azure-iot-edge-deployment-2.0.json#/properties/modulesContent/properties/$edgeHub": UnsupportedRef { ref_str: "azure-…`
- `schemastore/azure-iot-edge-deployment-template-3.0.json::JSON schema for Azure IoT Edge Deployment Template version 3.0 (Edge Agent schema v1.1 + Edge Hub schema v1.1 ) (7)` — `schema at index 0: could not resolve $ref "azure-iot-edgehub-deployment-1.1.json#/properties/$edgeHub": UnsupportedRef { ref_str: "azure-iot-edgehub-deployment-…`
- `schemastore/azure-iot-edge-deployment-template-4.0.json::JSON schema for Azure IoT Edge Deployment Template version 4.0 (Edge Agent schema v1.1 + Edge Hub schema v1.2 ) (7)` — `schema at index 0: could not resolve $ref "azure-iot-edgehub-deployment-1.2.json#/properties/$edgeHub": UnsupportedRef { ref_str: "azure-iot-edgehub-deployment-…`
- `schemastore/babelrc.json::JSON schema for Babel 6+ configuration files (7)` — `invalid JSON Schema: invalid type: map, expected a string`
- `schemastore/bamboo-spec.json::Bamboo CI Specification (7)` — `schema at index 0: could not resolve $ref "#/definitions/permission/definitions/permission": UnsupportedFragment { ref_str: "#/definitions/permission/definition…`
- `schemastore/bigconfig.json::Bigconfig (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/bigquery-table.json::bigquery-table (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `schemastore/bitrise.json::bitrise (7)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `schemastore/bootstraprc.json::JSON schema for Webpack's bootstrap-loader configuration file (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/bosh-ops-file.json::BOSH Ops File (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `schemastore/browser.i18n.json::browser.i18n messages.json translation file (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `schemastore/bun-lock.json::Bun.lock file (7)` — `invalid JSON Schema: invalid type: map, expected a string`
- `schemastore/bundleconfig.json::bundleconfig (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `schemastore/bxci.schema-3.x.json::bxci.schema-3.x (7)` — `invalid JSON Schema: invalid type: boolean 'false', expected struct JsonSchemaHelper`
- `schemastore/cargo-config.json::cargo configuration (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/cargo.json::Cargo.toml (7)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `schemastore/catalog-info.json::catalog-info (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/cheatsheets.json::A cheatsheet config schema (7)` — `schema at index 0: could not resolve $ref "base.json#/definitions/editor": UnsupportedRef { ref_str: "base.json#/definitions/editor" }`
- `schemastore/chrome-extension-locales-messages.json::chrome-extension-locales-messages (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `schemastore/cibuildwheel.json::cibuildwheel (7)` — `schema at index 0: could not resolve $ref "partial-cibuildwheel.json": UnsupportedRef { ref_str: "partial-cibuildwheel.json" }`
- `schemastore/cinnamon-spice.info.json::Cinnamon Spice info.json schema (7)` — `schema at index 0: could not resolve $ref "base.json#/definitions/license": UnsupportedRef { ref_str: "base.json#/definitions/license" }`
- `schemastore/clang-format-18.x.json::.clang-format config (7)` — `schema at index 0: could not resolve $ref "#/properties/BasedOnStyle": UnsupportedFragment { ref_str: "#/properties/BasedOnStyle" }`
- `schemastore/clang-format-21.x.json::.clang-format config (7)` — `schema at index 0: could not resolve $ref "#/properties/BreakAfterReturnType": UnsupportedFragment { ref_str: "#/properties/BreakAfterReturnType" }`
- `schemastore/clangd.json::clangd (7)` — `schema at index 0: could not resolve $ref "base.json#/definitions/path": UnsupportedRef { ref_str: "base.json#/definitions/path" }`
- `schemastore/claude-code-marketplace.json::Claude Code Plugin Marketplace (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/claude-code-plugin-manifest.json::Claude Code Plugin Manifest (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/cloud-run-v1.json::Cloud Run Admin API (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/codex-plugin-manifest.json::Codex plugin manifest (7)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `schemastore/commitlintrc.json::commitlintrc (7)` — `invalid JSON Schema: invalid type: map, expected a string`
- `schemastore/compile-commands.json::LLVM compilation database (7)` — `invalid JSON Schema: invalid type: boolean 'true', expected struct JsonSchemaHelper`
- `schemastore/compilerconfig.json::compilerconfig (7)` — `schema at index 0: root schema must have type "object" and non-empty properties`
- `schemastore/compilerdefaults.json::compilerdefaults (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- `schemastore/complexipy.json::complexipy (7)` — `schema at index 0: allOf subschema at index 0 is not object-like (need type "object" or non-empty properties)`
- … and 173 more

#### 🦀 `compile_fail` (377)

151 distinct first-line errors; most common:

- **111×** `error[E0585]: found a documentation comment that doesn't document anything`
- **44×** `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- **33×** `error[E0428]: the name 'LocalizedTextDefOneOf' is defined multiple times`
- **9×** `error[E0425]: cannot find type 'LocalizedTextDefVariant1' in this scope`
- **8×** `error[E0308]: mismatched types`

Per group:

- `schemastore/abc-clinical-demand-forecast-1.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-2.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-3.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-4.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-5.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-5.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-5.2.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-5.3.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-6.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-clinical-demand-forecast-6.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-inventory-module-data-1.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- `schemastore/abc-inventory-module-data-2.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- `schemastore/abc-inventory-module-data-3.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- `schemastore/abc-inventory-module-data-4.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- `schemastore/abc-inventory-module-data-5.1.0.json::ABCInventoryModuleData JSON Schema (7)` — `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- `schemastore/abc-inventory-module-data-5.2.0.json::ABCInventoryModuleData JSON Schema (7)` — `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- `schemastore/abc-inventory-module-data-5.3.0.json::ABCInventoryModuleData JSON Schema (7)` — `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- `schemastore/abc-inventory-module-data-5.4.0.json::ABCInventoryModuleData JSON Schema (7)` — `error[E0277]: the trait bound 'Value: ToJsonSchema' is not satisfied`
- `schemastore/abc-supply-plan-1.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-10.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-10.1.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-11.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-11.1.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-11.2.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-11.3.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-11.4.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-12.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-13.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-14.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-14.1.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-14.2.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-14.3.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-14.4.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-14.5.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-2.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-3.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-4.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-5.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-6.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-7.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-8.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/abc-supply-plan-9.0.0.json::ABCSupplyPlan JSON Schema (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/actionlint.json::actionlint configuration (7)` — `error[E0277]: the trait bound 'LabelsOneOf: ToJsonSchema' is not satisfied`
- `schemastore/aiconfig-1.0.json::aiconfig-1.0 (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/aiproj-1.1.json::aiproj (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/aiproj-1.10.json::aiproj (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/aiproj-1.11.json::aiproj (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/aiproj-1.12.json::aiproj (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/aiproj-1.2.json::aiproj (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- `schemastore/aiproj-1.3.json::aiproj (7)` — `error[E0585]: found a documentation comment that doesn't document anything`
- … and 327 more

#### 🤪 `mixed` (4)

- `schemastore/enonic-xp-site-8.0.0-B4.json::enonic-xp-site-8.0.0-B4 (2020-12)` — `test/enonic-xp-site-8.0.0-B4/site-descriptor.yaml: unknown field 'config', expected one of 'apis', 'kind', 'mappings', 'processors'`
  - cases: test/enonic-xp-site-8.0.0-B4/site-descriptor.yaml (rejected), negative_test/enonic-xp-site-8.0.0-B4/invalid-site-descriptor.yaml (accepted)
- `schemastore/enonic-xp-site-8.0.0-B5.json::enonic-xp-site-8.0.0-B5 (2020-12)` — `test/enonic-xp-site-8.0.0-B5/site-descriptor.yaml: unknown field 'config', expected one of 'apis', 'kind', 'mappings', 'processors'`
  - cases: test/enonic-xp-site-8.0.0-B5/site-descriptor.yaml (rejected), negative_test/enonic-xp-site-8.0.0-B5/invalid-site-descriptor.yaml (accepted)
- `schemastore/enonic-xp-site-8.0.0.json::enonic-xp-site-8.0.0 (2020-12)` — `test/enonic-xp-site-8.0.0/site-descriptor.yaml: unknown field 'config', expected one of 'apis', 'kind', 'mappings', 'processors'`
  - cases: test/enonic-xp-site-8.0.0/site-descriptor.yaml (rejected), negative_test/enonic-xp-site-8.0.0/invalid-site-descriptor.yaml (accepted)
- `schemastore/luaurc.json::luaurc (7)` — `test/luaurc/luaurc.json: unknown field 'aliases', expected one of 'globals', 'languageMode', 'lint', 'lintErrors', 'typeErrors'`
  - cases: test/luaurc/luaurc.json (rejected), negative_test/luaurc/invalid-global.json (accepted)

#### 🚧 `false_reject` (30)

30 distinct first-line errors; most common:

- **1×** `test/agripparc-1.3/complete-js-agripparc.json: unknown field 'reactNative', expected one of '$schema', 'allowOutsideBase', 'baseDir', 'children', 'debug', 'decl…`
- **1×** `test/agripparc-1.4/complete-js-agripparc.json: unknown field 'reactNative', expected one of '$schema', 'allowOutsideBase', 'baseDir', 'children', 'debug', 'decl…`
- **1×** `test/any/any.json: unknown variant 'hello', expected one of 'Variant0', 'Variant1', 'Variant2', 'Variant3', 'Variant4', 'Variant5'`
- **1×** `test/asmdef/test01.asmdef.json: invalid value: map, expected map with a single key`
- **1×** `test/azure-iot-edge-deployment-1.0/deployment.json: missing field 'runtime'`

Per group:

- `schemastore/agripparc-1.3.json::JSON schema for the Agrippa config file (7)` — `test/agripparc-1.3/complete-js-agripparc.json: unknown field 'reactNative', expected one of '$schema', 'allowOutsideBase', 'baseDir', 'children', 'debug', 'decl…`
  - cases: test/agripparc-1.3/complete-js-agripparc.json (rejected), test/agripparc-1.3/complete-ts-agripparc.json (rejected)
- `schemastore/agripparc-1.4.json::JSON schema for the Agrippa config file (7)` — `test/agripparc-1.4/complete-js-agripparc.json: unknown field 'reactNative', expected one of '$schema', 'allowOutsideBase', 'baseDir', 'children', 'debug', 'decl…`
  - cases: test/agripparc-1.4/complete-js-agripparc.json (rejected), test/agripparc-1.4/complete-ts-agripparc.json (rejected)
- `schemastore/any.json::any (7)` — `test/any/any.json: unknown variant 'hello', expected one of 'Variant0', 'Variant1', 'Variant2', 'Variant3', 'Variant4', 'Variant5'`
  - cases: test/any/any.json (rejected)
- `schemastore/asmdef.json::Unity Assembly Definition (7)` — `test/asmdef/test01.asmdef.json: invalid value: map, expected map with a single key`
  - cases: test/asmdef/test01.asmdef.json (rejected), test/asmdef/test02.asmdef.json (rejected), test/asmdef/test03.asmdef.json (rejected)
- `schemastore/azure-iot-edge-deployment-1.0.json::JSON schema for Azure IoT Edge Deployment version 1.0 (7)` — `test/azure-iot-edge-deployment-1.0/deployment.json: missing field 'runtime'`
  - cases: test/azure-iot-edge-deployment-1.0/deployment.json (rejected)
- `schemastore/azure-iot-edge-deployment-2.0.json::JSON schema for Azure IoT Edge Deployment version 2.0 (7)` — `test/azure-iot-edge-deployment-2.0/deployment.json: unknown field 'modules', expected one of 'runtime', 'schemaVersion', 'systemModules'`
  - cases: test/azure-iot-edge-deployment-2.0/deployment.json (rejected)
- `schemastore/azure-iot-edgeagent-deployment-1.1.json::JSON schema for Azure IoT EdgeAgent Deployment version 1.1 (7)` — `test/azure-iot-edgeagent-deployment-1.1/deployment.json: unknown field 'modules', expected one of 'runtime', 'schemaVersion', 'systemModules'`
  - cases: test/azure-iot-edgeagent-deployment-1.1/deployment.json (rejected)
- `schemastore/azure-iot-edgehub-deployment-1.1.json::JSON schema for Azure IoT EdgeHub Deployment version 1.1 (7)` — `test/azure-iot-edgehub-deployment-1.1/deployment.json: unknown field 'routes', expected 'schemaVersion' or 'storeAndForwardConfiguration'`
  - cases: test/azure-iot-edgehub-deployment-1.1/deployment.json (rejected)
- `schemastore/azure-iot-edgehub-deployment-1.2.json::JSON schema for Azure IoT EdgeHub Deployment version 1.2 (7)` — `test/azure-iot-edgehub-deployment-1.2/deployment.json: unknown field 'routes', expected one of 'mqttBroker', 'schemaVersion', 'storeAndForwardConfiguration'`
  - cases: test/azure-iot-edgehub-deployment-1.2/deployment.json (rejected)
- `schemastore/bmml.json::BMML Business Model v2 (7)` — `test/bmml/bmml.yaml: unknown field 'key_resources', expected 'customer_segments' or 'value_propositions'`
  - cases: test/bmml/bmml.yaml (rejected)
- `schemastore/bosh-deploy-config.json::bosh-deploy-config (7)` — `test/bosh-deploy-config/flags-all-only.yaml: unknown variant 'flags', expected 'Variant0' or 'Variant1'`
  - cases: test/bosh-deploy-config/flags-all-only.yaml (rejected), test/bosh-deploy-config/flags-and-exclude.yaml (rejected), test/bosh-deploy-config/flags-and-include.yaml (rejected)
- `schemastore/buf.policy.json::buf.policy.yaml (7)` — `test/buf.policy/buf.policy.full.yaml: unknown field 'options', expected 'plugin'`
  - cases: test/buf.policy/buf.policy.full.yaml (rejected)
- `schemastore/claude-code-keybindings.json::Claude Code Keybindings (7)` — `test/claude-code-keybindings/all-contexts.json: unknown field 'bindings', expected 'context'`
  - cases: test/claude-code-keybindings/all-contexts.json (rejected), test/claude-code-keybindings/basic-bindings.json (rejected), test/claude-code-keybindings/chord-bindings.json (rejected), test/claude-code-keybindings/current-actions.json (rejected), test/claude-code-keybindings/unbind-and-command.json (rejected), test/claude-code-keybindings/with-schema.json (rejected)
- `schemastore/contextive-glossary.json::contextive-glossary (7)` — `test/contextive-glossary/contextive-glossary-imports-and-contexts.yml: invalid value: map, expected map with a single key`
  - cases: test/contextive-glossary/contextive-glossary-imports-and-contexts.yml (rejected), test/contextive-glossary/contextive-glossary-imports.yml (rejected), test/contextive-glossary/contextive-glossary.yml (rejected)
- `schemastore/csslintrc.json::JSON schema for CSS Lint configuration files (7)` — `test/csslintrc/WebAnalyzer.json: invalid type: boolean 'false', expected a string`
  - cases: test/csslintrc/WebAnalyzer.json (rejected)
- `schemastore/dart-build.json::build.yaml files (7)` — `test/dart-build/sample.json: unknown field 'builders', expected 'additional_public_assets'`
  - cases: test/dart-build/sample.json (rejected)
- `schemastore/docs-mcp-manifest.json::docs-mcp-manifest (7)` — `test/docs-mcp-manifest/.docs-mcp.json: unknown field 'metadata', expected one of 'overrides', 'strategy', 'version'`
  - cases: test/docs-mcp-manifest/.docs-mcp.json (rejected)
- `schemastore/drupal-services.json::JSON schema for Drupal services file (7)` — `test/drupal-services/drupal-services.yml: unknown field 'parameters', there are no fields`
  - cases: test/drupal-services/drupal-services.yml (rejected)
- `schemastore/glamour-style.json::Glamour style (7)` — `test/glamour-style/glamour-style.json: unknown field '_metadata', expected one of '$schema', 'block_quote', 'code', 'code_block', 'definition_description', 'def…`
  - cases: test/glamour-style/glamour-style.json (rejected)
- `schemastore/lintstagedrc.schema.json::lintstagedrc.schema (7)` — `test/lintstagedrc.schema/advanced.json: invalid value: map, expected map with a single key`
  - cases: test/lintstagedrc.schema/advanced.json (rejected), test/lintstagedrc.schema/basic.json (rejected)
- `schemastore/linutil-tab-data.json::tab data (7)` — `test/linutil-tab-data/one-tab.json: unknown field 'command_exists', expected 'environment' or 'file'`
  - cases: test/linutil-tab-data/one-tab.json (rejected)
- `schemastore/lsd-icons.json::lsd icons.yaml (7)` — `test/lsd-icons/icons.yaml: unknown field 'extension', expected 'filetype'`
  - cases: test/lsd-icons/icons.yaml (rejected)
- `schemastore/markdown-link-check.json::markdown-link-check (7)` — `test/markdown-link-check/markdown-link-check.json: unknown field 'headers', expected 'urls'`
  - cases: test/markdown-link-check/markdown-link-check.json (rejected)
- `schemastore/ninjs-1.1.json::IPTC ninjs - News in JSON - version 1.1 (approved, 2014-03-12) / document revision of 2017-09-05: syntax error corrected (7)` — `test/ninjs-1.1/ninjs-1.1-geometry-test.json: unknown field 'geometry_geojson', expected one of 'code', 'name', 'rel', 'scheme'`
  - cases: test/ninjs-1.1/ninjs-1.1-geometry-test.json (rejected)
- `schemastore/ninjs-1.3.json::IPTC ninjs - News in JSON - 1.3 (approved, 13 May 2020) (7)` — `test/ninjs-1.3/001_ninjs_example.json: unknown field 'altids', expected one of '$standard', 'byline', 'charcount', 'copyrightholder', 'copyrightnotice', 'ednote…`
  - cases: test/ninjs-1.3/001_ninjs_example.json (rejected), test/ninjs-1.3/004_headlines.json (rejected), test/ninjs-1.3/005_altids.json (rejected), test/ninjs-1.3/008_regex_bug.json (rejected)
- `schemastore/openhab-5.1.json::openHAB 5.1 (2020-12)` — `test/openhab-5.1/documentation_tests.yml: unknown field 'items', expected 'version'`
  - cases: test/openhab-5.1/documentation_tests.yml (rejected)
- `schemastore/partial-k2f-signatures.json::K2F Signatures v1 (2020-12)` — `test/partial-k2f-signatures/minimal.json: unknown field 'version', expected 'signatures'`
  - cases: test/partial-k2f-signatures/minimal.json (rejected)
- `schemastore/pterodactyl.json::pterodactyl (7)` — `test/pterodactyl/egg-mc.json: unknown field 'config', expected one of '_comment', 'author', 'description', 'exported_at', 'features', 'file_denylist', 'name', '…`
  - cases: test/pterodactyl/egg-mc.json (rejected)
- `schemastore/skypilot-task.json::skypilot-task (7)` — `test/skypilot-task/skypilot-task.json: unknown field 'envs', expected one of 'event_callback', 'file_mounts', 'name', 'num_nodes', 'run', 'setup', 'workdir'`
  - cases: test/skypilot-task/skypilot-task.json (rejected)
- `schemastore/snowflake-config.json::Snowflake Config (7)` — `test/snowflake-config/authenticator.toml: unknown field 'connections', expected 'cli' or 'default_connection_name'`
  - cases: test/snowflake-config/authenticator.toml (rejected), test/snowflake-config/cli-settings.toml (rejected)

#### 🙈 `false_accept` (12)

12 distinct first-line errors; most common:

- **1×** `accepted 'negative_test/act3/invalid-workflow.yml' though valid: false`
- **1×** `accepted 'negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json' though valid: false`
- **1×** `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
- **1×** `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
- **1×** `accepted 'negative_test/dust/negative-integer.toml' though valid: false`

Per group:

- `schemastore/act3.json::act3 configuration (7)` — `accepted 'negative_test/act3/invalid-workflow.yml' though valid: false`
  - cases: negative_test/act3/invalid-workflow.yml (accepted)
- `schemastore/algovoi-compliance-receipt-v1.json::AlgoVoi Compliance Receipt v1 (7)` — `accepted 'negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json' though valid: false`
  - cases: negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json (accepted), negative_test/algovoi-compliance-receipt-v1/invalid-did-format.json (accepted)
- `schemastore/buf.gen.json::buf.gen.yaml (7)` — `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml (accepted), negative_test/buf.gen/buf.gen.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.json::buf.yaml (7)` — `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf/buf.unknown-top-level-key.yaml (accepted), negative_test/buf/buf.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/dust.json::Dust configuration (7)` — `accepted 'negative_test/dust/negative-integer.toml' though valid: false`
  - cases: negative_test/dust/negative-integer.toml (accepted)
- `schemastore/global.json::JSON schema for the .NET global configuration file (7)` — `accepted 'negative_test/global/must-have-full-semver-version.json' though valid: false`
  - cases: negative_test/global/must-have-full-semver-version.json (accepted), negative_test/global/must-use-string-msbuild-sdk-version.json (accepted), negative_test/global/rollforward-requires-version.json (accepted)
- `schemastore/linutil-tabs.json::tab data (7)` — `accepted 'negative_test/linutil-tabs/invalid-items.json' though valid: false`
  - cases: negative_test/linutil-tabs/invalid-items.json (accepted)
- `schemastore/packwiz-mod.json::mod.pw.toml (packwiz) (7)` — `accepted 'negative_test/packwiz-mod/no-optional.toml' though valid: false`
  - cases: negative_test/packwiz-mod/no-optional.toml (accepted)
- `schemastore/packwiz-pack.json::pack.toml (packwiz) (7)` — `accepted 'negative_test/packwiz-pack/pack-format-semver.toml' though valid: false`
  - cases: negative_test/packwiz-pack/pack-format-semver.toml (accepted), negative_test/packwiz-pack/pack-format.toml (accepted)
- `schemastore/tfpowershell-settings.json::Terraform PowerShell provider settings (7)` — `accepted 'negative_test/tfpowershell-settings/empty-address.json' though valid: false`
  - cases: negative_test/tfpowershell-settings/empty-address.json (accepted), negative_test/tfpowershell-settings/invalid-engine-version.json (accepted), negative_test/tfpowershell-settings/invalid-name.json (accepted)
- `schemastore/treefmt.json::JSON schema for treefmt configuration files (7)` — `accepted 'negative_test/treefmt/unsupported_formatter_name.json' though valid: false`
  - cases: negative_test/treefmt/unsupported_formatter_name.json (accepted)
- `schemastore/urai-ecma.json::UraiEcmaConfig (2020-12)` — `accepted 'negative_test/urai-ecma/invalid-output-ext.json' though valid: false`
  - cases: negative_test/urai-ecma/invalid-output-ext.json (accepted)

