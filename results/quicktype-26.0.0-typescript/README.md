# quicktype 26.0.0 typescript

Types in a dozen languages from JSON samples or schemas. Its design center is
the shape of data: ergonomic, compilable types everywhere. Validation beyond
shape is out of scope, so bounds, lengths, patterns, `const`, and `oneOf`
exclusivity sail through. TypeScript adds a runtime type check; Go leans on
encoding/json's leniency.

_generated 2026-11-30T21:03:28Z_

**232 of 540 standard groups pass (43.0%)**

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
| 232 | 191 | 31 | 6 | 0 | 2 | 64 | 14 | 540 | 43.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 1091 | 1466 | 74.4% | 1664 | 65.6% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| additionalProperties.json | 6 | 0 | 2 | 0 | 0 | 1 | 0 | 0 | 9 | 🚧🚧🦀✅✅✅✅✅✅ |
| allOf.json | 8 | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 12 | ✅✅🙈✅❌❌✅✅✅✅✅🙈 |
| anchor-legacy.json | 5 | 0 | 0 | 0 | 0 | 0 | 7 | 2 | 14 | ✅❌✅❌✅❌🤯🤯❌❌✅❌✅❌ |
| anchor.json | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 1 | 9 | ❌❌❌❌❌🤯❌❌❌ |
| anyOf.json | 4 | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 8 | 🙈🙈✅❌❌✅✅✅ |
| boolean_schema.json | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | ✅❌ |
| const.json | 7 | 3 | 0 | 0 | 0 | 0 | 7 | 0 | 17 | 🙈❌❌❌✅✅❌❌❌❌✅✅🙈🙈✅✅✅ |
| contains.json | 5 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 🙈🙈🙈🙈🙈🙈✅✅🙈🙈🙈🙈🙈✅✅🙈✅🙈🙈🙈🙈 |
| content.json | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | ✅✅✅✅ |
| default.json | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅🙈 |
| dependentRequired.json | 2 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈✅✅🙈🙈🙈🙈 |
| dependentSchemas.json | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈🙈🙈🙈🙈🙈🙈 |
| dynamicRef.json | 4 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 🙈🙈🙈✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅✅🙈✅🙈🙈 |
| enum.json | 10 | 1 | 1 | 0 | 0 | 0 | 5 | 0 | 17 | 🙈🚧✅✅✅✅❌✅❌✅❌✅❌✅❌✅✅ |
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
| id-legacy.json | 21 | 0 | 0 | 1 | 0 | 0 | 12 | 6 | 40 | ❌❌❌❌❌🤪❌✅❌✅❌✅❌🤯🤯🤯✅✅✅✅✅✅✅✅🤯🤯✅❌✅✅✅✅❌🤯✅✅✅✅✅❌ |
| id.json | 17 | 1 | 0 | 0 | 0 | 0 | 3 | 4 | 25 | ✅✅❌✅✅✅🙈❌✅🤯🤯🤯✅✅✅✅🤯✅✅✅❌✅✅✅✅ |
| if-then-else.json | 4 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | ✅✅✅🙈🙈🙈✅🙈🙈🙈🙈🙈 |
| infinite-loop-detection-legacy.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| infinite-loop-detection.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| items.json | 10 | 10 | 2 | 3 | 0 | 0 | 3 | 0 | 28 | ✅🤪🤪✅❌❌❌🙈🙈🙈✅✅✅✅✅✅🙈🙈✅🚧🚧🙈🙈🙈🤪🙈🙈✅ |
| maxItems.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| maxLength.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| maxProperties.json | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 🙈🙈🙈 |
| maximum.json | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈🙈🙈🙈🙈 |
| minItems.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minLength.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minimum.json | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈🙈🙈🙈🙈 |
| multipleOf.json | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈🙈🙈✅ |
| not.json | 2 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 🙈🙈🙈🙈🙈🙈✅✅🙈 |
| oneOf.json | 1 | 7 | 0 | 0 | 0 | 0 | 3 | 0 | 11 | 🙈🙈🙈❌❌❌🙈🙈🙈🙈✅ |
| pattern.json | 1 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈✅🙈🙈 |
| patternProperties.json | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈🙈✅🙈 |
| properties.json | 3 | 1 | 0 | 0 | 0 | 1 | 1 | 0 | 6 | ✅🦀❌✅✅🙈 |
| propertyNames.json | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈✅🙈🙈🙈 |
| recursiveRef.json | 1 | 8 | 0 | 0 | 0 | 0 | 0 | 1 | 10 | 🙈🙈✅🙈🙈🙈🙈🙈🙈🤯 |
| ref-legacy.json | 10 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 14 | ✅❌✅✅✅❌✅❌❌✅✅✅✅✅ |
| ref.json | 17 | 2 | 0 | 0 | 0 | 0 | 4 | 0 | 23 | ✅✅✅❌✅🙈✅✅❌✅❌✅❌🙈✅✅✅✅✅✅✅✅✅ |
| required.json | 2 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈✅✅🙈🙈 |
| type.json | 10 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 🙈✅✅✅✅✅✅✅✅🙈✅✅ |
| unevaluatedItems.json | 7 | 32 | 8 | 0 | 0 | 0 | 0 | 0 | 47 | ✅🙈🙈✅🙈🙈🚧🚧✅🙈🙈🙈🙈🙈🚧🚧🚧🚧🙈🙈🙈🙈✅✅🚧🚧🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅✅🙈🙈🙈🙈 |
| unevaluatedProperties.json | 19 | 10 | 16 | 0 | 0 | 0 | 0 | 0 | 45 | ✅🙈✅✅🚧✅✅🚧🚧🚧✅🚧🚧✅🚧🚧🚧🚧✅🚧🚧🚧🙈🙈🙈🚧🚧🙈✅🙈✅✅✅✅✅🙈🙈✅✅🙈🙈🚧✅✅✅ |
| uniqueItems.json | 3 | 3 | 2 | 2 | 0 | 0 | 0 | 0 | 10 | 🙈✅🤪🤪🙈🙈🚧🚧✅✅ |
| vocabulary.json | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 4 | ❌✅❌✅ |
| **Total** | **232** | **191** | **31** | **6** | **0** | **2** | **64** | **14** | **540** |  |

### Failures

#### 🤯 `generation_panic` (14)

2 distinct first-line errors; most common:

- **13×** `Error: URNs do not have any generally defined hierarchical components`
- **1×** `RangeError: Maximum call stack size exceeded`

Per group:

- `anchor-legacy.json::URN base URI with URN and anchor ref (7)` — `Error: URNs do not have any generally defined hierarchical components`
- `anchor-legacy.json::URN base URI with URN and anchor ref (id) (4)` — `Error: URNs do not have any generally defined hierarchical components`
- `anchor.json::URN base URI with URN and anchor ref (2020-12)` — `Error: URNs do not have any generally defined hierarchical components`
- `id-legacy.json::simple URN base URI with $ref via the URN (id) (4)` — `Error: URNs do not have any generally defined hierarchical components`
- `id-legacy.json::simple tag URI base URI with $ref via the tag URI (id) (4)` — `Error: URNs do not have any generally defined hierarchical components`
- `id-legacy.json::simple base URI using an arbitrary URI scheme with $ref to that URI (id) (4)` — `Error: URNs do not have any generally defined hierarchical components`
- `id-legacy.json::URN base URI with URN and JSON pointer ref (7)` — `Error: URNs do not have any generally defined hierarchical components`
- `id-legacy.json::URN base URI with URN and JSON pointer ref (id) (4)` — `Error: URNs do not have any generally defined hierarchical components`
- `id-legacy.json::URN ref with nested pointer ref (id) (4)` — `Error: URNs do not have any generally defined hierarchical components`
- `id.json::simple URN base URI with $ref via the URN (2020-12)` — `Error: URNs do not have any generally defined hierarchical components`
- `id.json::simple tag URI base URI with $ref via the tag URI (2020-12)` — `Error: URNs do not have any generally defined hierarchical components`
- `id.json::simple base URI using an arbitrary URI scheme with $ref to that URI (2020-12)` — `Error: URNs do not have any generally defined hierarchical components`
- `id.json::URN base URI with URN and JSON pointer ref (2020-12)` — `Error: URNs do not have any generally defined hierarchical components`
- `recursiveRef.json::$ref with $recursiveAnchor (2019-09)` — `RangeError: Maximum call stack size exceeded`

#### ❌ `generation_error` (64)

38 distinct first-line errors; most common:

- **14×** `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- **5×** `SchemaKeyNotInObject: Key foo not in schema object at http://localhost:1234/locationIndependentIdentifier.json#foo`
- **2×** `SchemaFalseNotSupported: Schema "false" is not supported at Root#/properties/badProperty`
- **2×** `SchemaFetchError: Could not fetch schema folderInteger.json, referred to from Root#/definitions/baz/definitions/bar/items`
- **2×** `SchemaFetchError: Could not fetch schema folderInteger.json, referred to from Root#/definitions/baz/items`

Per group:

- `allOf.json::allOf with boolean schemas, some false (2020-12)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/allOf/1`
- `allOf.json::allOf with boolean schemas, all false (2020-12)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/allOf/0`
- `anchor-legacy.json::Location-independent identifier (id) (4)` — `SchemaKeyNotInObject: Key foo not in schema object at Root#foo`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (id) (4)` — `SchemaFetchError: Could not fetch schema http://localhost:1234/nested.json, referred to from Root#/properties/foo`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (id) (4)` — `SchemaFetchError: Could not fetch schema https://example.com/schema-with-anchor, referred to from Root#/properties/foo`
- `anchor-legacy.json::anchor within remote ref (7)` — `SchemaKeyNotInObject: Key foo not in schema object at http://localhost:1234/locationIndependentIdentifier.json#foo`
- `anchor-legacy.json::anchor within remote ref (id) (4)` — `SchemaKeyNotInObject: Key foo not in schema object at http://localhost:1234/locationIndependentIdentifier.json#foo`
- `anchor-legacy.json::Location-independent identifier in remote ref (id) (4)` — `SchemaKeyNotInObject: Key foo not in schema object at http://localhost:1234/locationIndependentIdentifier.json#foo`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (id) (4)` — `SchemaKeyNotInObject: Key detached not in schema object at http://localhost:1234/detached-ref.json#detached`
- `anchor.json::Location-independent identifier (2020-12)` — `SchemaKeyNotInObject: Key foo not in schema object at Root#foo`
- `anchor.json::Location-independent identifier with absolute URI (2020-12)` — `SchemaFetchError: Could not fetch schema http://localhost:1234/bar, referred to from Root#`
- `anchor.json::Location-independent identifier with base URI change in subschema (2020-12)` — `SchemaFetchError: Could not fetch schema http://localhost:1234/nested.json, referred to from Root#`
- `anchor.json::same $anchor with different base uri (2020-12)` — `SchemaFetchError: Could not fetch schema child1, referred to from Root#`
- `anchor.json::Reference an anchor with a non-relative URI (2020-12)` — `SchemaFetchError: Could not fetch schema https://example.com/schema-with-anchor, referred to from Root#/allOf/0`
- `anchor.json::anchor within remote ref (2020-12)` — `SchemaKeyNotInObject: Key foo not in schema object at http://localhost:1234/locationIndependentIdentifier.json#foo`
- `anchor.json::Location-independent identifier in remote ref (2020-12)` — `SchemaKeyNotInObject: Key foo not in schema object at http://localhost:1234/locationIndependentIdentifier.json#foo`
- `anchor.json::$ref to $ref finds detached $anchor (2020-12)` — `SchemaKeyNotInObject: Key detached not in schema object at http://localhost:1234/detached-ref.json#detached`
- `anyOf.json::anyOf with boolean schemas, some true (2020-12)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/anyOf/1`
- `anyOf.json::anyOf with boolean schemas, all false (2020-12)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/anyOf/0`
- `boolean_schema.json::boolean schema 'false' (2020-12)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#`
- `const.json::const with object (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `const.json::const with array (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `const.json::const with null (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `const.json::const with [false] does not match [0] (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `const.json::const with [true] does not match [1] (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `const.json::const with {"a": false} does not match {"a": 0} (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `const.json::const with {"a": true} does not match {"a": 1} (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `enum.json::enum with [false] does not match [0] (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `enum.json::enum with [true] does not match [1] (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `enum.json::enum with [0] does not match [false] (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `enum.json::enum with [1] does not match [true] (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `enum.json::empty enum (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `id-legacy.json::base URI change (4)` — `SchemaFetchError: Could not fetch schema folderInteger.json, referred to from Root#/items/items`
- `id-legacy.json::base URI change - change folder (7)` — `SchemaFetchError: Could not fetch schema folderInteger.json, referred to from Root#/definitions/baz/items`
- `id-legacy.json::base URI change - change folder (id) (4)` — `SchemaFetchError: Could not fetch schema folderInteger.json, referred to from Root#/definitions/baz/items`
- `id-legacy.json::base URI change - change folder in subschema (7)` — `SchemaFetchError: Could not fetch schema folderInteger.json, referred to from Root#/definitions/baz/definitions/bar/items`
- `id-legacy.json::base URI change - change folder in subschema (id) (4)` — `SchemaFetchError: Could not fetch schema folderInteger.json, referred to from Root#/definitions/baz/definitions/bar/items`
- `id-legacy.json::$ref prevents a sibling id from changing the base uri (4)` — `SchemaFetchError: Could not fetch schema foo.json, referred to from Root#/properties/foo`
- `id-legacy.json::refs with relative uris and defs (id) (4)` — `SchemaKeyNotInObject: Key definitions not in schema object at Root#definitions/inner`
- `id-legacy.json::relative refs with absolute uris and defs (id) (4)` — `SchemaKeyNotInObject: Key definitions not in schema object at Root#definitions/inner`
- `id-legacy.json::id must be resolved against nearest parent, not just immediate parent (4)` — `SchemaFetchError: Could not fetch schema http://example.com/b/d.json, referred to from Root#/properties/foo`
- `id-legacy.json::ref with absolute-path-reference (id) (4)` — `SchemaFetchError: Could not fetch schema /absref/foobar.json, referred to from Root#/properties/foo`
- `id-legacy.json::URN ref with nested pointer ref (7)` — `SchemaKeyNotInObject: Key bar not in schema object at Root#bar`
- `id-legacy.json::remote HTTP ref with nested absolute ref (id) (4)` — `SchemaFetchError: Could not fetch schema http://localhost:1234/the-nested-id.json, referred to from http://localhost:1234/nested-absolute-ref-to-string.json#/pr…`
- `id.json::base URI change - change folder in subschema (2020-12)` — `SchemaFetchError: Could not fetch schema baseUriChangeFolderInSubschema/, referred to from Root#/properties/list`
- `id.json::order of evaluation: $id and $anchor and $ref (2020-12)` — `SchemaKeyNotInObject: Key bigint not in schema object at Root#bigint`
- `id.json::URN ref with nested pointer ref (2020-12)` — `SchemaKeyNotInObject: Key bar not in schema object at Root#bar`
- `items.json::items with boolean schema (false) (2020-12)` — `SchemaArrayItemsMustBeStringOrArray: Array items must be an array or an object, but is false`
- `items.json::prefixItems with boolean schemas (2020-12)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/prefixItems/1`
- `items.json::items as array with boolean schemas (2019-09)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/items/1`
- … and 14 more

#### 🦀 `compile_fail` (2)

- `additionalProperties.json::additionalProperties with schema (2020-12)` — `g_3dbcf3f082306f5d.ts(11,5): error TS2411: Property 'bar' of type 'unknown' is not assignable to 'string' index type 'boolean'.`
- `properties.json::properties, patternProperties, additionalProperties interaction (2020-12)` — `g_5541f47e7ba34e7e.ts(11,5): error TS2411: Property 'bar' of type 'unknown[]' is not assignable to 'string' index type 'number'.`

#### 🤪 `mixed` (6)

4 distinct first-line errors; most common:

- **2×** `accepted '[false, false] from items array is not valid' though valid: false`
- **2×** `accepted 'wrong types' though valid: false`
- **1×** `accepted '$ref resolves to /definitions/base_foo, data does not validate' though valid: false`
- **1×** `valid items: Cannot read properties of null (reading 'literal')`

Per group:

- `id-legacy.json::$ref prevents a sibling $id from changing the base uri (7)` — `accepted '$ref resolves to /definitions/base_foo, data does not validate' though valid: false`
  - cases: $ref resolves to /definitions/base_foo, data does not validate (accepted), $ref resolves to /definitions/base_foo, data validates (rejected)
- `items.json::a schema given for prefixItems (2020-12)` — `accepted 'wrong types' though valid: false`
  - cases: wrong types (accepted), array with additional items (rejected)
- `items.json::an array of schemas for items (2019-09)` — `accepted 'wrong types' though valid: false`
  - cases: wrong types (accepted), array with additional items (rejected)
- `items.json::items validation adjusts the starting index for additionalItems (2019-09)` — `valid items: Cannot read properties of null (reading 'literal')`
  - cases: valid items (rejected), wrong type of second item (accepted)
- `uniqueItems.json::uniqueItems with an array of items (prefixItems) (2020-12)` — `accepted '[false, false] from items array is not valid' though valid: false`
  - cases: [false, false] from items array is not valid (accepted), [true, true] from items array is not valid (accepted), unique array extended from [false, true] is valid (rejected), unique array extended from [true, false] is valid (rejected)
- `uniqueItems.json::uniqueItems with an array of items (2019-09)` — `accepted '[false, false] from items array is not valid' though valid: false`
  - cases: [false, false] from items array is not valid (accepted), [true, true] from items array is not valid (accepted), unique array extended from [false, true] is valid (rejected), unique array extended from [true, false] is valid (rejected)

#### 🚧 `false_reject` (31)

19 distinct first-line errors; most common:

- **4×** `with additional items: Cannot read properties of null (reading 'literal')`
- **4×** `with no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
- **2×** `only the first item is validated: Cannot read properties of null (reading 'literal')`
- **2×** `unevaluatedItems doesn't apply: Cannot read properties of null (reading 'literal')`
- **2×** `unique array extended from [false, true] is valid: Cannot read properties of null (reading 'literal')`

Per group:

- `additionalProperties.json::additionalProperties being false does not allow other properties (2020-12)` — `patternProperties are not additional properties: Cannot read properties of null (reading 'literal')`
  - cases: patternProperties are not additional properties (rejected)
- `additionalProperties.json::non-ASCII pattern with additionalProperties (2020-12)` — `matching the pattern is valid: Cannot read properties of null (reading 'literal')`
  - cases: matching the pattern is valid (rejected)
- `enum.json::heterogeneous enum validation (2020-12)` — `one of the enum is valid: Invalid value. Expected one of [boolean, number, object] but got []`
  - cases: one of the enum is valid (rejected), valid object matches (rejected)
- `items.json::additional items are allowed by default (2020-12)` — `only the first item is validated: Cannot read properties of null (reading 'literal')`
  - cases: only the first item is validated (rejected)
- `items.json::additional items are allowed by default (2019) (2019-09)` — `only the first item is validated: Cannot read properties of null (reading 'literal')`
  - cases: only the first item is validated (rejected)
- `unevaluatedItems.json::unevaluatedItems with items and prefixItems (2020-12)` — `unevaluatedItems doesn't apply: Cannot read properties of null (reading 'literal')`
  - cases: unevaluatedItems doesn't apply (rejected)
- `unevaluatedItems.json::unevaluatedItems with items and additionalItems (2019-09)` — `unevaluatedItems doesn't apply: Cannot read properties of null (reading 'literal')`
  - cases: unevaluatedItems doesn't apply (rejected)
- `unevaluatedItems.json::unevaluatedItems with nested prefixItems and items (2020-12)` — `with additional items: Cannot read properties of null (reading 'literal')`
  - cases: with additional items (rejected)
- `unevaluatedItems.json::unevaluatedItems with nested items and additionalItems (2019-09)` — `with additional items: Cannot read properties of null (reading 'literal')`
  - cases: with additional items (rejected)
- `unevaluatedItems.json::unevaluatedItems with nested unevaluatedItems (prefixItems) (2020-12)` — `with additional items: Cannot read properties of null (reading 'literal')`
  - cases: with additional items (rejected)
- `unevaluatedItems.json::unevaluatedItems with nested unevaluatedItems (2019-09)` — `with additional items: Cannot read properties of null (reading 'literal')`
  - cases: with additional items (rejected)
- `unevaluatedItems.json::unevaluatedItems with if/then/else (prefixItems) (2020-12)` — `when if matches and it has no unevaluated items: Cannot read properties of null (reading 'literal')`
  - cases: when if matches and it has no unevaluated items (rejected), when if doesn't match and it has no unevaluated items (rejected)
- `unevaluatedItems.json::unevaluatedItems with if/then/else (2019-09)` — `when if matches and it has no unevaluated items: Cannot read properties of null (reading 'literal')`
  - cases: when if matches and it has no unevaluated items (rejected), when if doesn't match and it has no unevaluated items (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with adjacent patternProperties (2020-12)` — `with no unevaluated properties: Invalid value for key "foo" on Root. Expected boolean but got "foo"`
  - cases: with no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with nested properties (2020-12)` — `with no additional properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with no additional properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with nested patternProperties (2020-12)` — `with no additional properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with no additional properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with nested additionalProperties (2020-12)` — `with additional properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with additional properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with anyOf (2020-12)` — `when one matches and has no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: when one matches and has no unevaluated properties (rejected), when two match and has no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with oneOf (2020-12)` — `with no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with if/then/else (2020-12)` — `when if is true and has no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: when if is true and has no unevaluated properties (rejected), when if is false and has no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with if/then/else, then not defined (2020-12)` — `when if is true and has no unevaluated properties: Invalid value for key "foo" on Root. Expected boolean but got "then"`
  - cases: when if is true and has no unevaluated properties (rejected), when if is false and has no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with if/then/else, else not defined (2020-12)` — `when if is true and has no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: when if is true and has no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with dependentSchemas (2020-12)` — `with no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with $ref (2020-12)` — `with no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties before $ref (2020-12)` — `with no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with no unevaluated properties (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (2020) (2020-12)` — `with no unevaluated properties: Cannot read properties of null (reading 'literal')`
  - cases: with no unevaluated properties (rejected)
- `unevaluatedProperties.json::nested unevaluatedProperties, outer false, inner true, properties outside (2020-12)` — `with nested unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with nested unevaluated properties (rejected)
- `unevaluatedProperties.json::nested unevaluatedProperties, outer false, inner true, properties inside (2020-12)` — `with no nested unevaluated properties: Invalid value for key "foo" on Root. Expected boolean but got "foo"`
  - cases: with no nested unevaluated properties (rejected), with nested unevaluated properties (rejected)
- `unevaluatedProperties.json::dependentSchemas with unevaluatedProperties (2020-12)` — `unevaluatedProperties sees bar when foo2 is present: Cannot read properties of null (reading 'literal')`
  - cases: unevaluatedProperties sees bar when foo2 is present (rejected)
- `uniqueItems.json::uniqueItems=false with prefixItems (2020-12)` — `unique array extended from [false, true] is valid: Cannot read properties of null (reading 'literal')`
  - cases: unique array extended from [false, true] is valid (rejected), unique array extended from [true, false] is valid (rejected), non-unique array extended from [false, true] is valid (rejected), non-unique array extended from [true, false] is valid (rejected)
- `uniqueItems.json::uniqueItems=false with an array of items (2019-09)` — `unique array extended from [false, true] is valid: Cannot read properties of null (reading 'literal')`
  - cases: unique array extended from [false, true] is valid (rejected), unique array extended from [true, false] is valid (rejected), non-unique array extended from [false, true] is valid (rejected), non-unique array extended from [true, false] is valid (rejected)

#### 🙈 `false_accept` (191)

121 distinct first-line errors; most common:

- **14×** `accepted 'with unevaluated items' though valid: false`
- **6×** `accepted 'too long is invalid' though valid: false`
- **6×** `accepted 'too short is invalid' though valid: false`
- **5×** `accepted 'An array containing non-strings is invalid' though valid: false`
- **5×** `accepted 'empty data' though valid: false`

Per group:

- `allOf.json::allOf simple types (2020-12)` — `accepted 'mismatch one' though valid: false`
  - cases: mismatch one (accepted)
- `allOf.json::allOf combined with anyOf, oneOf (2020-12)` — `accepted 'allOf: false, anyOf: false, oneOf: false' though valid: false`
  - cases: allOf: false, anyOf: false, oneOf: false (accepted), allOf: false, anyOf: false, oneOf: true (accepted), allOf: false, anyOf: true, oneOf: false (accepted), allOf: false, anyOf: true, oneOf: true (accepted), allOf: true, anyOf: false, oneOf: false (accepted), allOf: true, anyOf: false, oneOf: true (accepted), … and 1 more
- `anyOf.json::anyOf (2020-12)` — `accepted 'neither anyOf valid' though valid: false`
  - cases: neither anyOf valid (accepted)
- `anyOf.json::anyOf with base schema (2020-12)` — `accepted 'both anyOf invalid' though valid: false`
  - cases: both anyOf invalid (accepted)
- `const.json::const validation (2020-12)` — `accepted 'another value is invalid' though valid: false`
  - cases: another value is invalid (accepted)
- `const.json::const with -2.0 matches integer and float types (2020-12)` — `accepted 'integer 2 is invalid' though valid: false`
  - cases: integer 2 is invalid (accepted), float 2.0 is invalid (accepted), float -2.00001 is invalid (accepted)
- `const.json::float and integers are equal up to 64-bit representation limits (2020-12)` — `accepted 'integer minus one is invalid' though valid: false`
  - cases: integer minus one is invalid (accepted), float minus one is invalid (accepted)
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
- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (2020) (2020-12)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (2020) (2020-12)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (2020) (2020-12)` — `accepted 'string matches /$defs/thingy, but the $dynamicRef does not stop here' though valid: false`
  - cases: string matches /$defs/thingy, but the $dynamicRef does not stop here (accepted), first_scope is not in dynamic scope for the $dynamicRef (accepted)
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (2020) (2020-12)` — `accepted 'instance with misspelled field' though valid: false`
  - cases: instance with misspelled field (accepted)
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (2020) (2020-12)` — `accepted 'incorrect extended schema' though valid: false`
  - cases: incorrect extended schema (accepted)
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (2020) (2020-12)` — `accepted 'incorrect extended schema' though valid: false`
  - cases: incorrect extended schema (accepted)
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (2020) (2020-12)` — `accepted 'incorrect extended schema' though valid: false`
  - cases: incorrect extended schema (accepted)
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (2020) (2020-12)` — `accepted 'non-number is invalid' though valid: false`
  - cases: non-number is invalid (accepted)
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (2020) (2020-12)` — `accepted 'string property fails' though valid: false`
  - cases: string property fails (accepted)
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (2020) (2020-12)` — `accepted 'data is not sufficient for schema at second#/$defs/length' though valid: false`
  - cases: data is not sufficient for schema at second#/$defs/length (accepted)
- `dynamicRef.json::A $dynamicRef to an $anchor in the same schema resource behaves like a normal $ref to an $anchor (2020-12)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- … and 141 more

## Optional

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 14 | 68 | 7 | 0 | 0 | 0 | 9 | 0 | 98 | 14.3% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 400 | 979 | 40.9% | 1006 | 39.8% |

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
| optional/bignum.json | 4 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 14 | ✅✅✅🙈🙈🙈🙈🙈🙈🙈🙈✅🙈🙈 |
| optional/content.json | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 🙈🙈🙈 |
| optional/cross-draft.json | 1 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈🚧✅🚧 |
| optional/dependencies-compatibility.json | 1 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 🙈✅🙈🙈🙈🙈🙈 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/ecmascript-regex.json | 0 | 15 | 5 | 0 | 0 | 0 | 0 | 0 | 20 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🚧🚧🚧🚧🚧 |
| optional/float-overflow.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| optional/format-assertion.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| optional/format-regex.json | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈✅✅✅ |
| optional/format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/non-bmp-regex.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| optional/non-schemas.json | 3 | 2 | 0 | 0 | 0 | 0 | 8 | 0 | 13 | ❌❌❌🙈🙈❌❌❌✅❌✅✅❌ |
| optional/zero-terminated-floats.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| **Total** | **14** | **68** | **7** | **0** | **0** | **0** | **9** | **0** | **98** |  |

### Failures

#### ❌ `generation_error` (9)

3 distinct first-line errors; most common:

- **6×** `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- **2×** `SchemaKeyNotInObject: Key unknown~1keyword not in schema object at Root#unknown~1keyword`
- **1×** `SchemaFetchError: Could not fetch schema bar, referred to from Root#/properties/bar-item`

Per group:

- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (2020) (2020-12)` — `SchemaFetchError: Could not fetch schema bar, referred to from Root#/properties/bar-item`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/$defs) (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/definitions) (7)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `optional/non-schemas.json::$id inside an enum is not a real identifier (id/definitions) (4)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($anchor) (2020-12)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($id) (7)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier (id) (4)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `optional/non-schemas.json::reference of a root arbitrary keyword with encoded ref (2020-12)` — `SchemaKeyNotInObject: Key unknown~1keyword not in schema object at Root#unknown~1keyword`
- `optional/non-schemas.json::reference of an arbitrary keyword of a sub-schema with encoded ref (2020-12)` — `SchemaKeyNotInObject: Key unknown~1keyword not in schema object at Root#unknown~1keyword`

#### 🚧 `false_reject` (7)

5 distinct first-line errors; most common:

- **2×** `ascii character in json string: Invalid value for key "l'ecole" on Root. Expected boolean but got "pas de vraie vie"`
- **2×** `ascii digits: Invalid value for key "42" on Root. Expected boolean but got "life, the universe, and everything"`
- **1×** `ascii characters match: Invalid value for key "l'ecole" on Root. Expected boolean but got "pas de vraie vie"`
- **1×** `first item is a string is valid: Invalid value. Expected string but got 1`
- **1×** `first item not a string is valid: Invalid value. Expected string but got 1`

Per group:

- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2020) (2019-09)` — `first item is a string is valid: Invalid value. Expected string but got 1`
  - cases: first item is a string is valid (rejected)
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (2019) (2020-12)` — `first item not a string is valid: Invalid value. Expected string but got 1`
  - cases: first item not a string is valid (rejected)
- `optional/ecmascript-regex.json::patterns always use unicode semantics with patternProperties (2020-12)` — `ascii character in json string: Invalid value for key "l'ecole" on Root. Expected boolean but got "pas de vraie vie"`
  - cases: ascii character in json string (rejected), literal unicode character in json string (rejected), unicode character in hex format in string (rejected)
- `optional/ecmascript-regex.json::\w in patternProperties matches [A-Za-z0-9_], not unicode letters (2020-12)` — `ascii character in json string: Invalid value for key "l'ecole" on Root. Expected boolean but got "pas de vraie vie"`
  - cases: ascii character in json string (rejected)
- `optional/ecmascript-regex.json::patternProperties with ASCII ranges (2020-12)` — `ascii characters match: Invalid value for key "l'ecole" on Root. Expected boolean but got "pas de vraie vie"`
  - cases: ascii characters match (rejected)
- `optional/ecmascript-regex.json::\d in patternProperties matches [0-9], not unicode digits (2020-12)` — `ascii digits: Invalid value for key "42" on Root. Expected boolean but got "life, the universe, and everything"`
  - cases: ascii digits (rejected)
- `optional/ecmascript-regex.json::patternProperties with non-ASCII digits (2020-12)` — `ascii digits: Invalid value for key "42" on Root. Expected boolean but got "life, the universe, and everything"`
  - cases: ascii digits (rejected), non-ascii digits (BENGALI DIGIT FOUR, BENGALI DIGIT TWO) (rejected)

#### 🙈 `false_accept` (68)

58 distinct first-line errors; most common:

- **3×** `accepted 'does not match' though valid: false`
- **2×** `accepted 'a slightly smaller decimal is invalid' though valid: false`
- **2×** `accepted 'ascii non-digits' though valid: false`
- **2×** `accepted 'comparison works for high numbers' though valid: false`
- **2×** `accepted 'comparison works for very negative numbers' though valid: false`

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
- `optional/bignum.json::float comparison with high precision (2020-12)` — `accepted 'comparison works for high numbers' though valid: false`
  - cases: comparison works for high numbers (accepted)
- `optional/bignum.json::minimum integer comparison (2020-12)` — `accepted 'just below the minimum is invalid' though valid: false`
  - cases: just below the minimum is invalid (accepted)
- `optional/bignum.json::float comparison with high precision on negative numbers (boolean) (4)` — `accepted 'comparison works for very negative numbers' though valid: false`
  - cases: comparison works for very negative numbers (accepted)
- `optional/bignum.json::float comparison with high precision on negative numbers (2020-12)` — `accepted 'comparison works for very negative numbers' though valid: false`
  - cases: comparison works for very negative numbers (accepted)
- `optional/bignum.json::enum comparison with high precision (2020-12)` — `accepted 'a slightly smaller decimal is invalid' though valid: false`
  - cases: a slightly smaller decimal is invalid (accepted), a slightly larger decimal is invalid (accepted)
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
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2019) (7)` — `accepted 'missing bar is invalid' though valid: false`
  - cases: missing bar is invalid (accepted)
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
- … and 18 more

## Compound

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 40.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 28 | 34 | 82.4% | 34 | 82.4% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| compound/externally-tagged-union.json | 2 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈🙈🙈✅✅ |
| **Total** | **2** | **3** | **0** | **0** | **0** | **0** | **0** | **0** | **5** |  |

### Failures

#### 🙈 `false_accept` (3)

- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads inline (2020-12)` — `accepted 'circle and square together match both branches, invalid' though valid: false`
  - cases: circle and square together match both branches, invalid (accepted), neither variant key is present, invalid (accepted)
- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads by $ref (2020-12)` — `accepted 'circle and square together match both branches, invalid' though valid: false`
  - cases: circle and square together match both branches, invalid (accepted), neither variant key is present, invalid (accepted)
- `compound/externally-tagged-union.json::oneOf of objects with one required key each and additionalProperties false (2020-12)` — `accepted 'circle and square together is invalid' though valid: false`
  - cases: circle and square together is invalid (accepted), an empty object is invalid (accepted)

## Upcoming

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 4 | 17 | 3 | 0 | 0 | 0 | 1 | 0 | 25 | 16.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 53 | 88 | 60.2% | 90 | 58.9% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| dynamicRef.json | 1 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 🙈🙈🙈✅🙈🙈🙈🙈🙈🙈🙈🙈 |
| format-date-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| proposals/propertyDependencies/additionalProperties.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| proposals/propertyDependencies/dynamicRef.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| proposals/propertyDependencies/propertyDependencies.json | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅🙈 |
| proposals/propertyDependencies/unevaluatedProperties.json | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 🚧🚧 |
| unevaluatedItems.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| unevaluatedProperties.json | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 🚧 |
| **Total** | **4** | **17** | **3** | **0** | **0** | **0** | **1** | **0** | **25** |  |

### Failures

#### ❌ `generation_error` (1)

- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (v1)` — `SchemaFetchError: Could not fetch schema bar, referred to from Root#/properties/bar-item`

#### 🚧 `false_reject` (3)

- `proposals/propertyDependencies/unevaluatedProperties.json::unevaluatedProperties can see inside propertyDependencies (v1)` — `allows bar if foo = foo1: Cannot read properties of null (reading 'literal')`
  - cases: allows bar if foo = foo1 (rejected)
- `proposals/propertyDependencies/unevaluatedProperties.json::propertyDependencies with unevaluatedProperties (v1)` — `unevaluatedProperties sees buz when foo2 is present: Cannot read properties of null (reading 'literal')`
  - cases: unevaluatedProperties sees buz when foo2 is present (rejected)
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (v1)` — `with no unevaluated properties: Invalid value for key "bar" on Root. Expected boolean but got "bar"`
  - cases: with no unevaluated properties (rejected)

#### 🙈 `false_accept` (17)

13 distinct first-line errors; most common:

- **3×** `accepted 'An array containing non-strings is invalid' though valid: false`
- **3×** `accepted 'incorrect extended schema' though valid: false`
- **1×** `accepted 'a leap second is not a valid time' though valid: false`
- **1×** `accepted 'an invalid date-time-ext with an empty suffix' though valid: false`
- **1×** `accepted 'bar with more than 2 properties is invalid' though valid: false`

Per group:

- `dynamicRef.json::A $dynamicRef to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (v1)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (v1)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (v1)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (v1)` — `accepted 'string matches /$defs/thingy, but the $dynamicRef does not stop here' though valid: false`
  - cases: string matches /$defs/thingy, but the $dynamicRef does not stop here (accepted), first_scope is not in dynamic scope for the $dynamicRef (accepted)
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (v1)` — `accepted 'instance with misspelled field' though valid: false`
  - cases: instance with misspelled field (accepted)
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (v1)` — `accepted 'incorrect extended schema' though valid: false`
  - cases: incorrect extended schema (accepted)
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (v1)` — `accepted 'incorrect extended schema' though valid: false`
  - cases: incorrect extended schema (accepted)
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (v1)` — `accepted 'incorrect extended schema' though valid: false`
  - cases: incorrect extended schema (accepted)
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (v1)` — `accepted 'non-number is invalid' though valid: false`
  - cases: non-number is invalid (accepted)
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (v1)` — `accepted 'string property fails' though valid: false`
  - cases: string property fails (accepted)
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (v1)` — `accepted 'data is not sufficient for schema at second#/$defs/length' though valid: false`
  - cases: data is not sufficient for schema at second#/$defs/length (accepted)
- `format-date-time.json::validation of date-time strings with RFC 9557 suffixes (v1)` — `accepted 'an invalid date-time-ext with an empty suffix' though valid: false`
  - cases: an invalid date-time-ext with an empty suffix (accepted), an invalid date-time-ext with an unclosed time-zone suffix (accepted), an invalid date-time-ext with a 15 character time-zone-part (accepted), an invalid date-time-ext with a "." time-zone-part (accepted), an invalid date-time-ext with an uppercase suffix-key (accepted), an invalid date-time-ext with two time-zone suffixes (accepted), … and 2 more
- `format-time.json::leap seconds are not valid times (v1)` — `accepted 'a leap second is not a valid time' though valid: false`
  - cases: a leap second is not a valid time (accepted), a leap second with a positive time-offset is not a valid time (accepted), a leap second with a negative time-offset is not a valid time (accepted)
- `proposals/propertyDependencies/dynamicRef.json::multiple dynamic paths to the $dynamicRef keyword (v1)` — `accepted 'number list with string values' though valid: false`
  - cases: number list with string values (accepted), string list with number values (accepted)
- `proposals/propertyDependencies/dynamicRef.json::$dynamicAnchor inside propertyDependencies (v1)` — `accepted 'expected strings - additional property as not string is invalid' though valid: false`
  - cases: expected strings - additional property as not string is invalid (accepted), expected integers - additional property as not integer is invalid (accepted)
- `proposals/propertyDependencies/propertyDependencies.json::multiple options selects the right one (v1)` — `accepted 'bar with more than 2 properties is invalid' though valid: false`
  - cases: bar with more than 2 properties is invalid (accepted), bar with fewer than 2 properties is invalid (accepted), baz with other properties is invalid (accepted), quux is disallowed (accepted)
- `unevaluatedItems.json::unevaluatedItems with $dynamicRef (v1)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)

## SchemaStore

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 510 | 114 | 93 | 5 | 0 | 24 | 15 | 8 | 769 | 66.3% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 2579 | 3340 | 77.2% | 3954 | 65.2% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| schemastore/a* | 56 | 11 | 54 | 0 | 0 | 0 | 2 | 1 | 124 | 🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧✅🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧✅🙈🙈✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅🙈🙈✅✅✅✅✅🙈✅✅✅✅✅✅✅✅✅🚧✅❌🙈✅✅✅✅✅✅❌✅🙈✅✅✅✅🙈🙈🤯🚧✅🙈✅🙈✅✅🚧🚧🚧🚧🚧🚧🚧🚧✅🚧🚧 |
| schemastore/b* | 24 | 8 | 2 | 0 | 0 | 2 | 1 | 0 | 37 | 🦀🦀✅✅✅🙈✅🚧✅✅✅✅🙈✅🙈✅✅✅✅✅🚧🙈🙈✅✅✅✅🙈✅✅🙈✅✅✅✅🙈❌ |
| schemastore/c* | 39 | 13 | 1 | 0 | 0 | 3 | 0 | 1 | 57 | 🦀✅✅🤯✅🦀✅✅✅🙈🙈🙈✅🚧🙈✅🙈✅✅✅✅🙈✅🙈✅✅🙈🙈✅🙈✅🙈✅✅✅✅🙈✅✅✅🙈✅✅✅✅✅✅✅✅✅✅✅🦀✅✅✅✅ |
| schemastore/d* | 34 | 7 | 1 | 0 | 0 | 2 | 0 | 2 | 46 | ✅✅🙈✅✅✅✅🙈🙈✅🙈✅✅✅✅✅✅✅✅🤯✅✅✅✅✅🤯✅✅✅🚧✅✅🙈✅✅✅✅✅✅✅🦀✅🦀🙈✅🙈 |
| schemastore/e* | 61 | 12 | 5 | 0 | 0 | 0 | 0 | 0 | 78 | ✅✅🚧✅🚧✅✅✅✅✅✅✅✅✅✅✅✅🙈🙈🙈🙈🙈🙈✅✅✅✅✅✅✅✅✅✅✅✅🙈🙈🙈✅✅✅✅✅✅✅✅✅🙈🙈🙈🚧🚧🚧✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅ |
| schemastore/f* | 3 | 3 | 3 | 0 | 0 | 0 | 1 | 0 | 10 | ✅🚧🚧✅🚧✅🙈🙈🙈❌ |
| schemastore/g* | 27 | 6 | 3 | 1 | 0 | 1 | 1 | 0 | 39 | ✅✅✅✅✅✅✅✅✅✅✅✅✅🤪🙈✅✅🙈✅🙈❌🙈✅✅✅🚧✅🚧✅🙈✅✅🙈✅🚧✅✅✅🦀 |
| schemastore/h* | 20 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 22 | ✅✅✅✅✅✅✅✅✅✅❌✅✅✅✅✅✅✅✅🦀✅✅ |
| schemastore/i* | 3 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | ✅🙈✅✅🙈 |
| schemastore/j* | 14 | 3 | 0 | 0 | 0 | 2 | 0 | 1 | 20 | ✅🦀✅✅🙈✅✅✅✅✅✅✅✅✅✅✅🤯🦀🙈🙈 |
| schemastore/k* | 12 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | ✅✅✅✅✅✅✅✅✅✅✅✅🙈 |
| schemastore/l* | 16 | 4 | 0 | 1 | 0 | 0 | 0 | 0 | 21 | ✅✅✅✅✅✅✅✅✅✅✅🙈✅🙈🙈✅✅🙈✅✅🤪 |
| schemastore/m* | 32 | 7 | 4 | 0 | 0 | 2 | 1 | 0 | 46 | 🙈🙈🙈🚧✅✅✅✅✅🦀🦀✅🙈🚧✅✅✅🚧✅✅✅✅✅✅✅✅✅✅✅✅🙈✅✅✅✅✅✅✅✅❌🙈🙈✅🚧✅✅ |
| schemastore/n* | 11 | 1 | 3 | 0 | 0 | 0 | 0 | 0 | 15 | ✅🙈✅🚧✅🚧🚧✅✅✅✅✅✅✅✅ |
| schemastore/o* | 13 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 15 | ✅✅✅✅✅✅✅✅✅🚧🙈✅✅✅✅ |
| schemastore/p* | 27 | 8 | 3 | 2 | 0 | 6 | 3 | 0 | 49 | ❌✅✅✅✅🙈✅✅✅✅🦀✅🦀🦀✅✅✅✅✅✅🤪✅🙈🦀✅✅🙈🙈✅❌✅🙈✅✅🙈🤪🚧🚧✅🚧✅🙈🙈✅🦀🦀✅✅❌ |
| schemastore/q* | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 4 | ✅🙈🤯✅ |
| schemastore/r* | 16 | 3 | 0 | 0 | 0 | 0 | 0 | 1 | 20 | ✅✅✅✅✅✅✅✅✅✅✅🤯🙈✅🙈✅✅🙈✅✅ |
| schemastore/s* | 44 | 4 | 2 | 0 | 0 | 3 | 3 | 0 | 56 | ✅✅✅🙈✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅❌🦀🦀🦀✅🙈✅✅✅❌✅✅✅🚧✅🙈✅✅✅✅✅✅✅✅🙈✅✅✅✅✅✅🚧❌✅✅✅ |
| schemastore/t* | 29 | 8 | 6 | 0 | 0 | 2 | 0 | 0 | 45 | ✅✅✅🚧✅✅🙈🙈🦀🙈✅✅✅✅🦀✅🚧✅🚧✅✅🚧✅✅✅✅✅✅🚧✅🙈🙈🙈✅✅✅🚧✅✅✅✅✅🙈✅🙈 |
| schemastore/u* | 6 | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 9 | ✅✅✅✅✅🙈🙈✅❌ |
| schemastore/v* | 12 | 0 | 1 | 1 | 0 | 0 | 1 | 0 | 15 | ✅✅❌✅✅✅🤪✅✅🚧✅✅✅✅✅ |
| schemastore/w* | 5 | 3 | 3 | 0 | 0 | 0 | 0 | 1 | 12 | 🙈✅🤯🚧🙈🙈✅✅✅✅🚧🚧 |
| schemastore/x* | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| schemastore/y* | 1 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈🚧✅🙈 |
| schemastore/z* | 2 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | ✅🙈🙈🙈🙈✅ |
| **Total** | **510** | **114** | **93** | **5** | **0** | **24** | **15** | **8** | **769** |  |

### Failures

#### 🤯 `generation_panic` (8)

1 distinct first-line errors; most common:

- **8×** `RangeError: Maximum call stack size exceeded`

Per group:

- `schemastore/avro-avsc.json::Avro Schema Definition (7)` — `RangeError: Maximum call stack size exceeded`
- `schemastore/cargo.json::Cargo.toml (7)` — `RangeError: Maximum call stack size exceeded`
- `schemastore/devup.json::DevupJson (7)` — `RangeError: Maximum call stack size exceeded`
- `schemastore/dofigen.json::Dofigen (7)` — `RangeError: Maximum call stack size exceeded`
- `schemastore/jsone.json::JSON-e templates (2019-09)` — `RangeError: Maximum call stack size exceeded`
- `schemastore/quikrun.json::quikrun (7)` — `RangeError: Maximum call stack size exceeded`
- `schemastore/resjson.json::JSON schema for Windows resource files (.resjson) (7)` — `RangeError: Maximum call stack size exceeded`
- `schemastore/web-types.json::JSON schema for Web-Types (7)` — `RangeError: Maximum call stack size exceeded`

#### ❌ `generation_error` (15)

10 distinct first-line errors; most common:

- **6×** `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- **1×** `SchemaFalseNotSupported: Schema "false" is not supported at Root#/allOf/1/properties/destination`
- **1×** `SchemaFalseNotSupported: Schema "false" is not supported at Root#/properties/additionalProperties`
- **1×** `SchemaFalseNotSupported: Schema "false" is not supported at Root#/properties/checkmarx`
- **1×** `SchemaFalseNotSupported: Schema "false" is not supported at Root#/properties/resources/additionalProperties/oneOf/1/properties/build`

Per group:

- `schemastore/apple-app-site-association.json::Apple Universal Links Config (7)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `schemastore/aspire-8.0.json::aspire-8.0 (7)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/properties/resources/additionalProperties/oneOf/1/properties/build`
- `schemastore/bxci.schema-3.x.json::bxci.schema-3.x (7)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#definitions/outputDockerBuildArgs/oneOf/0/properties/additionalProperties`
- `schemastore/function.json::JSON schema for Azure Functions function.json files (7)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `schemastore/github-pages-jekyll.json::GitHub Pages Jekyll config schema (7)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/allOf/1/properties/destination`
- `schemastore/hatch.json::Hatch (7)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#definitions/Build/anyOf/0/properties/dev-mode-dirs`
- `schemastore/monade-stack-config.json::Monade CLI Stack Configuration (7)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/properties/additionalProperties`
- `schemastore/package.json::JSON schema for NPM package.json files (7)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `schemastore/prek.json::prek.toml (7)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#definitions/LocalRepo/properties/rev`
- `schemastore/pyproject.json::JSON schema for Python project metadata and configuration (7)` — `SchemaFalseNotSupported: Schema "false" is not supported at https://json.schemastore.org/hatch.json#definitions/Build/anyOf/0/properties/dev-mode-dirs`
- `schemastore/schema-org-action.json::JSON schema for schema.org / Action (7)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `schemastore/sigrid-scope-file.schema.json::Sigrid scope configuration file (7)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#/properties/checkmarx`
- `schemastore/stylelintrc.json::JSON schema for the Stylelint configuration files (7)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `schemastore/uxp-manifest-5.json::Adobe UXP plug-in manifest (7)` — `IRNoEmptyUnions: Trying to make an empty union - do you have an impossible type in your schema?`
- `schemastore/vector.json::vector (2019-09)` — `SchemaFalseNotSupported: Schema "false" is not supported at Root#definitions/vector::sinks::nats::config::NatsSinkConfig/properties/jetstream/properties/headers…`

#### 🦀 `compile_fail` (24)

24 distinct first-line errors; most common:

- **1×** `g_15911847eb23c9bb.ts(11,5): error TS2411: Property 'options' of type 'Options' is not assignable to 'string' index type 'Target'.`
- **1×** `g_2077ec92207b4d91.ts(50,5): error TS2411: Property 'id' of type 'unknown' is not assignable to 'string' index type 'Attribute'.`
- **1×** `g_26ac47a4fc175b09.ts(124,5): error TS2411: Property '"otel.exporter.otlp.metrics.append_resource_attributes"' of type 'boolean' is not assignable to 'string' i…`
- **1×** `g_2b9cb52aa8e907b7.ts(11,5): error TS2411: Property '$schema' of type '"https://json.schemastore.org/popxf-corr-1.0.json"' is not assignable to 'string' index t…`
- **1×** `g_4e9298ae9ff24770.ts(78,5): error TS2411: Property '"@base"' of type 'string' is not assignable to 'string' index type 'CommonValue'.`

Per group:

- `schemastore/babelrc.json::JSON schema for Babel 6+ configuration files (7)` — `g_c643b81df9a196fd.ts(438,5): error TS2411: Property 'browsers' of type 'string | string[]' is not assignable to 'string' index type 'string | number'.`
- `schemastore/bamboo-spec.json::Bamboo CI Specification (7)` — `g_c5a7aa7a1f2e2b8c.ts(17,5): error TS2411: Property '"branch-overrides"' of type '{ [key: string]: unknown; }[]' is not assignable to 'string' index type 'Job'.`
- `schemastore/cargo-config.json::cargo configuration (7)` — `g_512c2058bf3fc53e.ts(387,5): error TS2411: Property 'ar' of type 'string' is not assignable to 'string' index type 'TargetEntry'.`
- `schemastore/catalog-info.json::catalog-info (7)` — `g_90f3042ad8fa91e9.ts(385,5): error TS2411: Property 'links' of type 'OutputLink[]' is not assignable to 'string' index type 'string'.`
- `schemastore/crucible-code-schema.json::crucible configuration (7)` — `g_d78a59224213562f.ts(174,5): error TS2411: Property 'CRUCIBLE_CODE_MOUSE_SCROLL_SPEED' of type 'string | number' is not assignable to 'string' index type 'stri…`
- `schemastore/drupal-permissions.json::JSON schema for Drupal permissions file (7)` — `g_fada3e6a663cb271.ts(11,5): error TS2411: Property 'permission_callbacks' of type 'string[]' is not assignable to 'string' index type 'PermissionDefinition'.`
- `schemastore/drupal-routing.json::JSON schema for Drupal routing file (7)` — `g_ad98cdbcfd6492c3.ts(11,5): error TS2411: Property 'route_callbacks' of type 'string[]' is not assignable to 'string' index type 'RootValue'.`
- `schemastore/grunt-watch-task.json::JSON schema for the Grunt Watch task (7)` — `g_15911847eb23c9bb.ts(11,5): error TS2411: Property 'options' of type 'Options' is not assignable to 'string' index type 'Target'.`
- `schemastore/hugo.json::Hugo static site generator config file schema (7)` — `g_b10aa3369c2286dd.ts(643,5): error TS2411: Property '_merge' of type 'MergeType' is not assignable to 'string' index type 'CacheOption'.`
- `schemastore/jdt.json::JSON schema for JSON Document Transforms (7)` — `g_cd1b4e88ae3f4ef7.ts(14,5): error TS2411: Property '"@jdt.merge"' of type 'PurpleJdtMerge[] | FluffyJdtMerge' is not assignable to 'string' index type 'JSONSch…`
- `schemastore/jsonld.json::Schema for JSON-LD (7)` — `g_ab09c5717ca7d03c.ts(21,5): error TS2411: Property '"@base"' of type 'string' is not assignable to 'string' index type 'CommonValue'.`
- `schemastore/metricshub-connector.json::metricshub-connector (7)` — `g_fc989510d72d3201.ts(815,5): error TS2411: Property 'logical_disk' of type 'LogicalDisk' is not assignable to 'string' index type 'Monitor'.`
- `schemastore/metricshub.json::metricshub (7)` — `g_26ac47a4fc175b09.ts(124,5): error TS2411: Property '"otel.exporter.otlp.metrics.append_resource_attributes"' of type 'boolean' is not assignable to 'string' i…`
- `schemastore/partial-pixi.json::'[tool.pixi]' for 'pyproject.toml' (7)` — `g_dcb5fb6ce91c3ca0.ts(161,5): error TS2411: Property 'extras' of type 'string | string[] | ExtrasPinSubpackageSpec' is not assignable to 'string' index type 'st…`
- `schemastore/pdm.json::JSON schema for PDM Python package manager configuration. https://pdm-project.org/latest/reference/configuration/ (7)` — `g_99eb80ddd64b516a.ts(55,5): error TS2411: Property 'ignore_stored_index' of type 'boolean' is not assignable to 'string' index type 'PypiDef'.`
- `schemastore/pep-723.json::pep-723 (7)` — `g_9f11169630f670af.ts(37,5): error TS2411: Property 'uv' of type 'CombinedOptions' is not assignable to 'string' index type '{ [key: string]: unknown; }'.`
- `schemastore/popxf-corr-1.0.json::popxf-corr-1.0 (7)` — `g_2b9cb52aa8e907b7.ts(11,5): error TS2411: Property '$schema' of type '"https://json.schemastore.org/popxf-corr-1.0.json"' is not assignable to 'string' index t…`
- `schemastore/pull-request-labeler-5.json::Pull Request Labeler (7)` — `g_7b7ca2992a43ad1e.ts(14,5): error TS2411: Property '"changed-files-labels-limit"' of type 'string | number' is not assignable to 'string' index type 'Label[]'.`
- `schemastore/pull-request-labeler.json::Pull Request Labeler (7)` — `g_a3bc9b9847f72049.ts(14,5): error TS2411: Property '"changed-files-labels-limit"' of type 'string | number' is not assignable to 'string' index type 'Label[]'.`
- `schemastore/schema-org-contact-point.json::JSON schema for schema.org / ContactPoint (7)` — `g_990ba833fe75ed65.ts(205,5): error TS2411: Property '"@base"' of type 'string' is not assignable to 'string' index type 'CommonValue'.`
- `schemastore/schema-org-place.json::JSON schema for schema.org / Place (7)` — `g_d444a925dbc0411d.ts(176,5): error TS2411: Property '"@base"' of type 'string' is not assignable to 'string' index type 'CommonValue'.`
- `schemastore/schema-org-thing.json::JSON schema for schema.org / Thing (7)` — `g_4e9298ae9ff24770.ts(78,5): error TS2411: Property '"@base"' of type 'string' is not assignable to 'string' index type 'CommonValue'.`
- `schemastore/tfpowershell-resource.json::Terraform PowerShell provider resource manifest (7)` — `g_2077ec92207b4d91.ts(50,5): error TS2411: Property 'id' of type 'unknown' is not assignable to 'string' index type 'Attribute'.`
- `schemastore/tox.json::tox configuration (7)` — `g_c6110dc81a5adcaa.ts(177,5): error TS2411: Property 'default' of type 'string | (string | SubsReplaceEnv)[] | PurpleFactorDict' is not assignable to 'string' i…`

#### 🤪 `mixed` (5)

- `schemastore/github-action.json::github-action (7)` — `test/github-action/composite-run-steps.json: Invalid value for key "inputs" on Root. Expected an optional object but got {"who-to-greet":{"default":"World","des…`
  - cases: test/github-action/composite-run-steps.json (rejected), test/github-action/docker.json (rejected), test/github-action/javascript.json (rejected), negative_test/github-action/composite-output-missing-value.json (accepted), negative_test/github-action/javascript-output-with-value.json (accepted)
- `schemastore/luaurc.json::luaurc (7)` — `test/luaurc/luaurc.json: Invalid value for key "aliases" on Root. Expected an optional object but got {"packages":"./packages"}`
  - cases: test/luaurc/luaurc.json (rejected), negative_test/luaurc/invalid-global.json (accepted)
- `schemastore/pnpm-workspace.json::pnpm Workspace Specification (7)` — `test/pnpm-workspace/pnpm-workspace.yaml: Invalid value for key "include" on Root. Expected an optional object but got {"../pnpm-settings.yml":"*","./config/rele…`
  - cases: test/pnpm-workspace/pnpm-workspace.yaml (rejected), negative_test/pnpm-workspace/virtual-store-type-env-empty.yaml (accepted), negative_test/pnpm-workspace/virtual-store-type-env-unbraced.yaml (accepted), negative_test/pnpm-workspace/virtual-store-type-unknown.yaml (accepted)
- `schemastore/prometheus.json::Prometheus (7)` — `test/prometheus/prometheus.json: Cannot read properties of null (reading 'literal')`
  - cases: test/prometheus/prometheus.json (rejected), negative_test/prometheus/retention-percentage-negative.yaml (accepted), negative_test/prometheus/retention-percentage-over-max.yaml (accepted)
- `schemastore/vhwdebugger-binding-schema.json::Vector CANoe Hardware Debugger Binding Configuration Schema (7)` — `test/vhwdebugger-binding-schema/success.1.0.vhwdebugger-binding.yaml: Invalid value for key "DefaultValues" on DebuggerConfigurations. Expected boolean but got …`
  - cases: test/vhwdebugger-binding-schema/success.1.0.vhwdebugger-binding.yaml (rejected), test/vhwdebugger-binding-schema/success.1.1.vhwdebugger-binding.yaml (rejected), test/vhwdebugger-binding-schema/success.1.2.vhwdebugger-binding.yaml (rejected), negative_test/vhwdebugger-binding-schema/no_debugger.vhwdebugger-binding.yaml (accepted)

#### 🚧 `false_reject` (93)

93 distinct first-line errors; most common:

- **1×** `test/abc-clinical-demand-forecast-1.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1780000000030" on ByArmSequenceKitDateMap. Expected boolea…`
- **1×** `test/abc-clinical-demand-forecast-2.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1780000000030" on ByArmSequenceKitDateMap. Expected boolea…`
- **1×** `test/abc-clinical-demand-forecast-3.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1780000000030" on ByArmSequenceKitDateMap. Expected boolea…`
- **1×** `test/abc-clinical-demand-forecast-4.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1780000000030" on ByArmSequenceKitDateMap. Expected boolea…`
- **1×** `test/abc-clinical-demand-forecast-5.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1763600274097" on ByArmSequenceKitDateMap. Expected boolea…`

Per group:

- `schemastore/abc-clinical-demand-forecast-1.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-1.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1780000000030" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-1.0.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-2.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-2.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1780000000030" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-2.0.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-3.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-3.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1780000000030" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-3.0.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-4.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-4.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1780000000030" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-4.0.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-5.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-5.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1763600274097" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-5.0.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-5.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-5.1.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1763600274097" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-5.1.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-5.2.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-5.2.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1763600274097" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-5.2.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-5.3.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-5.3.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1763600274097" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-5.3.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-6.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-6.0.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1763600274097" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-6.0.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-clinical-demand-forecast-6.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `test/abc-clinical-demand-forecast-6.1.0/abc-clinical-demand-forecast.json: Invalid value for key "arm-1763600274097" on ByArmSequenceKitDateMap. Expected boolea…`
  - cases: test/abc-clinical-demand-forecast-6.1.0/abc-clinical-demand-forecast.json (rejected)
- `schemastore/abc-inventory-module-data-1.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-1.0.0/abc-inventory-module-data.json: Invalid value for key "1GBivOszVaVBlGzr9SMW" on ABCInventoryEntries. Expected boolean but g…`
  - cases: test/abc-inventory-module-data-1.0.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-2.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-2.0.0/abc-inventory-module-data.json: Invalid value for key "1GBivOszVaVBlGzr9SMW" on ABCInventoryEntries. Expected boolean but g…`
  - cases: test/abc-inventory-module-data-2.0.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-3.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-3.0.0/abc-inventory-module-data.json: Invalid value for key "2hpDNvUCH1EJaqKRCzE5" on ABCInventoryEntries. Expected boolean but g…`
  - cases: test/abc-inventory-module-data-3.0.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-4.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-4.0.0/abc-inventory-module-data.json: Invalid value for key "AGXfoaDQvtjFUbU43s7U" on ABCInventoryEntries. Expected boolean but g…`
  - cases: test/abc-inventory-module-data-4.0.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-5.1.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-5.1.0/abc-inventory-module-data.json: Invalid value for key "AGXfoaDQvtjFUbU43s7U" on ABCInventoryEntries. Expected boolean but g…`
  - cases: test/abc-inventory-module-data-5.1.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-5.2.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-5.2.0/abc-inventory-module-data.json: Invalid value for key "AGXfoaDQvtjFUbU43s7U" on ABCInventoryEntries. Expected boolean but g…`
  - cases: test/abc-inventory-module-data-5.2.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-5.3.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-5.3.0/abc-inventory-module-data.json: Invalid value for key "AGXfoaDQvtjFUbU43s7U" on ABCInventoryEntries. Expected boolean but g…`
  - cases: test/abc-inventory-module-data-5.3.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-5.4.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-5.4.0/abc-inventory-module-data.json: Invalid value for key "AGXfoaDQvtjFUbU43s7U" on ABCInventoryEntries. Expected boolean but g…`
  - cases: test/abc-inventory-module-data-5.4.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-supply-plan-1.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-1.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-1.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-10.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-10.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-10.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-10.1.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-10.1.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-10.1.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-11.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.1.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.1.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-11.1.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.2.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.2.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-11.2.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.3.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.3.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-11.3.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.4.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.4.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-11.4.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-12.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-12.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-12.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-13.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-13.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-13.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-14.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.1.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.1.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-14.1.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.2.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.2.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-14.2.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.3.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.3.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-14.3.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.4.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.4.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-14.4.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.5.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.5.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"…`
  - cases: test/abc-supply-plan-14.5.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-2.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-2.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-2.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-3.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-3.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-3.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-4.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-4.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-4.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-5.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-5.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-5.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-6.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-6.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-6.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-7.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-7.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-7.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-8.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-8.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-8.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-9.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-9.0.0/abc-supply-plan.json: Invalid value for key "1" on ABCMaterialsMap. Expected boolean but got {"abcMaterialName":"FDP","actuals":{},"c…`
  - cases: test/abc-supply-plan-9.0.0/abc-supply-plan.json (rejected)
- `schemastore/apibuilder.json::API Builder Schema (7)` — `test/apibuilder/apibuilder-api.json: Invalid value for key "models" on Root. Expected an optional object but got {"application":{"description":"An application h…`
  - cases: test/apibuilder/apibuilder-api.json (rejected)
- `schemastore/aws-cdk-appconfig-featureflags-1.0.0.json::aws-cdk-appconfig-featureflags-1.0.0 (7)` — `test/aws-cdk-appconfig-featureflags-1.0.0/aws-example.json: Invalid value for key "allow-cryptocurrency-at-checkout" on FlagDefinitions. Expected boolean but go…`
  - cases: test/aws-cdk-appconfig-featureflags-1.0.0/aws-example.json (rejected)
- `schemastore/azure-iot-edge-deployment-1.0.json::JSON schema for Azure IoT Edge Deployment version 1.0 (7)` — `test/azure-iot-edge-deployment-1.0/deployment.json: Invalid value for key "CMODULE" on Modules. Expected boolean but got {"restartPolicy":"always","settings":{"…`
  - cases: test/azure-iot-edge-deployment-1.0/deployment.json (rejected)
- `schemastore/azure-iot-edge-deployment-2.0.json::JSON schema for Azure IoT Edge Deployment version 2.0 (7)` — `test/azure-iot-edge-deployment-2.0/deployment.json: Invalid value for key "CMODULE" on Modules. Expected boolean but got {"restartPolicy":"always","settings":{"…`
  - cases: test/azure-iot-edge-deployment-2.0/deployment.json (rejected)
- `schemastore/azure-iot-edge-deployment-template-1.0.json::JSON schema for Azure IoT Edge Deployment Template version 1.0 (7)` — `test/azure-iot-edge-deployment-template-1.0/deployment.template.json: Invalid value for key "001ModuleNameStartWithNumber" on Modules. Expected boolean but got …`
  - cases: test/azure-iot-edge-deployment-template-1.0/deployment.template.json (rejected)
- `schemastore/azure-iot-edge-deployment-template-2.0.json::JSON schema for Azure IoT Edge Deployment Template version 2.0 (7)` — `test/azure-iot-edge-deployment-template-2.0/connectivity_deployment.template.json: Invalid value for key "cloudToDeviceMessageReceiver1" on Modules. Expected bo…`
  - cases: test/azure-iot-edge-deployment-template-2.0/connectivity_deployment.template.json (rejected), test/azure-iot-edge-deployment-template-2.0/deployment.template.json (rejected), test/azure-iot-edge-deployment-template-2.0/dm_module_to_module_deployment.json (rejected), test/azure-iot-edge-deployment-template-2.0/edgehub_restart_deployment.template.json (rejected), test/azure-iot-edge-deployment-template-2.0/long_haul_deployment.template.json (rejected), test/azure-iot-edge-deployment-template-2.0/long_haul_deployment_constrained.template.json (rejected), … and 5 more
- `schemastore/azure-iot-edge-deployment-template-3.0.json::JSON schema for Azure IoT Edge Deployment Template version 3.0 (Edge Agent schema v1.1 + Edge Hub schema v1.1 ) (7)` — `test/azure-iot-edge-deployment-template-3.0/deployment.template.json: Invalid value for key "$edgeHub" on TheConfigurationForAllTheModules. Expected an optional…`
  - cases: test/azure-iot-edge-deployment-template-3.0/deployment.template.json (rejected)
- `schemastore/azure-iot-edge-deployment-template-4.0.json::JSON schema for Azure IoT Edge Deployment Template version 4.0 (Edge Agent schema v1.1 + Edge Hub schema v1.2 ) (7)` — `test/azure-iot-edge-deployment-template-4.0/deployment.template.json: Invalid value for key "$edgeHub" on TheConfigurationForAllTheModules. Expected an optional…`
  - cases: test/azure-iot-edge-deployment-template-4.0/deployment.template.json (rejected), test/azure-iot-edge-deployment-template-4.0/nestededge_bottomLayerBaseDeployment_connectivity_mqtt.template.json (rejected), test/azure-iot-edge-deployment-template-4.0/nestededge_bottomLayerBaseDeployment_long_haul_amqp.template.json (rejected), test/azure-iot-edge-deployment-template-4.0/nestededge_bottomLayerBaseDeployment_long_haul_mqtt.template.json (rejected), test/azure-iot-edge-deployment-template-4.0/nestededge_isa95_smoke_test_BaseDeployment.json (rejected), test/azure-iot-edge-deployment-template-4.0/nestededge_middleLayerBaseDeployment_amqp.json (rejected), … and 3 more
- … and 43 more

#### 🙈 `false_accept` (114)

114 distinct first-line errors; most common:

- **1×** `accepted 'negative_test/accelerator/accelerator-invalid-include-ant-pattern.yaml' though valid: false`
- **1×** `accepted 'negative_test/act3/invalid-workflow.yml' though valid: false`
- **1×** `accepted 'negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json' though valid: false`
- **1×** `accepted 'negative_test/all-contributors/empty-contributions.json' though valid: false`
- **1×** `accepted 'negative_test/allstar-config/invalid-base-config.yaml' though valid: false`

Per group:

- `schemastore/accelerator.json::accelerator (7)` — `accepted 'negative_test/accelerator/accelerator-invalid-include-ant-pattern.yaml' though valid: false`
  - cases: negative_test/accelerator/accelerator-invalid-include-ant-pattern.yaml (accepted), negative_test/accelerator/accelerator-invalid-options-datatype.yaml (accepted), negative_test/accelerator/accelerator-invalid-options-name.yaml (accepted)
- `schemastore/act3.json::act3 configuration (7)` — `accepted 'negative_test/act3/invalid-workflow.yml' though valid: false`
  - cases: negative_test/act3/invalid-workflow.yml (accepted)
- `schemastore/algovoi-compliance-receipt-v1.json::AlgoVoi Compliance Receipt v1 (7)` — `accepted 'negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json' though valid: false`
  - cases: negative_test/algovoi-compliance-receipt-v1/empty-jurisdiction-flags.json (accepted), negative_test/algovoi-compliance-receipt-v1/float-timestamp.json (accepted), negative_test/algovoi-compliance-receipt-v1/invalid-did-format.json (accepted)
- `schemastore/all-contributors.json::All Contributors configuration file (7)` — `accepted 'negative_test/all-contributors/empty-contributions.json' though valid: false`
  - cases: negative_test/all-contributors/empty-contributions.json (accepted), negative_test/all-contributors/non-uri-avatar.json (accepted), negative_test/all-contributors/non-uri-profile.json (accepted)
- `schemastore/allstar-config.json::allstar.yaml (7)` — `accepted 'negative_test/allstar-config/invalid-base-config.yaml' though valid: false`
  - cases: negative_test/allstar-config/invalid-base-config.yaml (accepted)
- `schemastore/appsettings.json::JSON schema ASP.NET Core's appsettings.json file (7)` — `accepted 'negative_test/appsettings/serilog-1.json' though valid: false`
  - cases: negative_test/appsettings/serilog-1.json (accepted), negative_test/appsettings/serilog-2.json (accepted)
- `schemastore/attw.json::attw configuration (7)` — `accepted 'negative_test/attw/incompatible-source.json' though valid: false`
  - cases: negative_test/attw/incompatible-source.json (accepted)
- `schemastore/aurora-2.0.json::Aurora Agile Meta Framework (7)` — `accepted 'negative_test/aurora-2.0/invalid-additional-api-excluded-layers-duplicate.aurora.yaml' though valid: false`
  - cases: negative_test/aurora-2.0/invalid-additional-api-excluded-layers-duplicate.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-additional-api-excluded-layers-empty.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-excluded-operation-duplicate-layers.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-excluded-operation-empty-layers.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-property-both-readonly-spellings.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-read-only-and-create-only.aurora.yaml (accepted), … and 1 more
- `schemastore/ava.json::AVA Config Schema (7)` — `accepted 'negative_test/ava/concurrency-negative.json' though valid: false`
  - cases: negative_test/ava/concurrency-negative.json (accepted), negative_test/ava/invalid_timeout_fails.json (accepted), negative_test/ava/require-empty-argument-array.json (accepted)
- `schemastore/azure-deviceupdate-import-manifest-4.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 4.0 (7)` — `accepted 'negative_test/azure-deviceupdate-import-manifest-4.0/invalidstep-importmanifest.json' though valid: false`
  - cases: negative_test/azure-deviceupdate-import-manifest-4.0/invalidstep-importmanifest.json (accepted), negative_test/azure-deviceupdate-import-manifest-4.0/nosteps-importmanifest.json (accepted), negative_test/azure-deviceupdate-import-manifest-4.0/toomanycompatinfo-importmanifest.json (accepted)
- `schemastore/azure-deviceupdate-update-manifest-4.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `accepted 'negative_test/azure-deviceupdate-update-manifest-4/toomanyfiles-mini-updatemanifest.json' though valid: false`
  - cases: negative_test/azure-deviceupdate-update-manifest-4/toomanyfiles-mini-updatemanifest.json (accepted)
- `schemastore/bigquery-table.json::bigquery-table (7)` — `accepted 'negative_test/bigquery-table/range-missing-element-type.bigquery.json' though valid: false`
  - cases: negative_test/bigquery-table/range-missing-element-type.bigquery.json (accepted)
- `schemastore/bosh-deploy-config.json::bosh-deploy-config (7)` — `accepted 'negative_test/bosh-deploy-config/invalid-flag-and-exclude.yaml' though valid: false`
  - cases: negative_test/bosh-deploy-config/invalid-flag-and-exclude.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-and-include.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-only.yaml (accepted)
- `schemastore/bosh-ops-file.json::BOSH Ops File (7)` — `accepted 'negative_test/bosh-ops-file/replace-missing-value.yaml' though valid: false`
  - cases: negative_test/bosh-ops-file/replace-missing-value.yaml (accepted)
- `schemastore/buf.gen.json::buf.gen.yaml (7)` — `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml (accepted), negative_test/buf.gen/buf.gen.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.json::buf.yaml (7)` — `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf/buf.unknown-top-level-key.yaml (accepted), negative_test/buf/buf.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/bukkit-plugin.json::JSON schema for Bukkit Plugin YAML (7)` — `accepted 'negative_test/bukkit-plugin/provides-invalid-name.yml' though valid: false`
  - cases: negative_test/bukkit-plugin/provides-invalid-name.yml (accepted)
- `schemastore/bunfig.json::Bun configuration (7)` — `accepted 'negative_test/bunfig/minimum-release-age-string.toml' though valid: false`
  - cases: negative_test/bunfig/minimum-release-age-string.toml (accepted)
- `schemastore/bxci.schema-2.x.json::bxci.schema-2.x (7)` — `accepted 'negative_test/bxci.schema-2.x/bxci-output-docker-wrong-args.yml' though valid: false`
  - cases: negative_test/bxci.schema-2.x/bxci-output-docker-wrong-args.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-parallel-stage-no-stages.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-singe-stage-no-steps.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-wrong-fail-fast.yml (accepted), negative_test/bxci.schema-2.x/bxci-wrong-commit-threshold.yml (accepted)
- `schemastore/chart.json::Helm Chart.yaml (7)` — `accepted 'negative_test/chart/v2-with-depends-on.json' though valid: false`
  - cases: negative_test/chart/v2-with-depends-on.json (accepted), negative_test/chart/v2-with-depends-on.yaml (accepted)
- `schemastore/cheatsheets.json::A cheatsheet config schema (7)` — `accepted 'negative_test/cheatsheets/duplicate-tags.yml' though valid: false`
  - cases: negative_test/cheatsheets/duplicate-tags.yml (accepted), negative_test/cheatsheets/empty-name.yml (accepted), negative_test/cheatsheets/empty-path.yml (accepted)
- `schemastore/chezmoi.json::chezmoi configuration (7)` — `accepted 'negative_test/chezmoi/env-and-script-env.toml' though valid: false`
  - cases: negative_test/chezmoi/env-and-script-env.toml (accepted), negative_test/chezmoi/git-template-conflict.toml (accepted), negative_test/chezmoi/hook-command-and-script.toml (accepted), negative_test/chezmoi/invalid-output-format-jsonc.toml (accepted), negative_test/chezmoi/invalid-output-format-toml.toml (accepted)
- `schemastore/chrome-manifest.json::JSON schema for Google Chrome extension manifest files (7)` — `accepted 'negative_test/chrome-manifest/v3_browser_action_is_no_longer_in_the_root_issue_1986.json' though valid: false`
  - cases: negative_test/chrome-manifest/v3_browser_action_is_no_longer_in_the_root_issue_1986.json (accepted), negative_test/chrome-manifest/v3_global_command_key_must_end_in_number.json (accepted), negative_test/chrome-manifest/v3_global_command_key_must_include_shift.json (accepted), negative_test/chrome-manifest/v3_page_action_is_no_longer_in_the_root_issue_1986.json (accepted), negative_test/chrome-manifest/v3_unknown_media_key.json (accepted)
- `schemastore/cibuildwheel.json::cibuildwheel (7)` — `accepted 'negative_test/cibuildwheel/cibuildwheel-bad-override.toml' though valid: false`
  - cases: negative_test/cibuildwheel/cibuildwheel-bad-override.toml (accepted)
- `schemastore/clangd.json::clangd (7)` — `accepted 'negative_test/clangd/external-file-and-server.yml' though valid: false`
  - cases: negative_test/clangd/external-file-and-server.yml (accepted)
- `schemastore/claude-code-keybindings.json::Claude Code Keybindings (7)` — `accepted 'negative_test/claude-code-keybindings/invalid-action.json' though valid: false`
  - cases: negative_test/claude-code-keybindings/invalid-action.json (accepted), negative_test/claude-code-keybindings/invalid-command-pattern.json (accepted), negative_test/claude-code-keybindings/removed-doctor-action.json (accepted)
- `schemastore/claude-code-plugin-manifest.json::Claude Code Plugin Manifest (7)` — `accepted 'negative_test/claude-code-plugin-manifest/user-config-options-empty-value.json' though valid: false`
  - cases: negative_test/claude-code-plugin-manifest/user-config-options-empty-value.json (accepted)
- `schemastore/claude-code-settings.json::Claude Code Settings (7)` — `accepted 'negative_test/claude-code-settings/invalid-blocked-marketplace-git-url.json' though valid: false`
  - cases: negative_test/claude-code-settings/invalid-blocked-marketplace-git-url.json (accepted), negative_test/claude-code-settings/invalid-env-variable-name.json (accepted), negative_test/claude-code-settings/invalid-inline-marketplace-source.json (accepted), negative_test/claude-code-settings/invalid-marketplace-host-pattern.json (accepted), negative_test/claude-code-settings/invalid-mcp-server-name.json (accepted), negative_test/claude-code-settings/invalid-permission-rule.json (accepted), … and 3 more
- `schemastore/cloud-run-v1.json::Cloud Run Admin API (7)` — `accepted 'negative_test/cloud-run-v1/incorrect-name.yaml' though valid: false`
  - cases: negative_test/cloud-run-v1/incorrect-name.yaml (accepted), negative_test/cloud-run-v1/incorrect-port.yaml (accepted)
- `schemastore/cloudbuild.json::Google Cloud Build build config file (7)` — `accepted 'negative_test/cloudbuild/go-modules-missing-project-id.yaml' though valid: false`
  - cases: negative_test/cloudbuild/go-modules-missing-project-id.yaml (accepted)
- `schemastore/codex-hooks.json::Codex hooks configuration (7)` — `accepted 'negative_test/codex-hooks/fractional-timeout.json' though valid: false`
  - cases: negative_test/codex-hooks/fractional-timeout.json (accepted), negative_test/codex-hooks/missing-command.json (accepted)
- `schemastore/commit-check.json::commit-check (7)` — `accepted 'negative_test/commit-check/minimum-violation.toml' though valid: false`
  - cases: negative_test/commit-check/minimum-violation.toml (accepted)
- `schemastore/databricks-metric-view.json::Databricks Unity Catalog metric view (7)` — `accepted 'negative_test/databricks-metric-view/missing-currency-code.metric_view.yaml' though valid: false`
  - cases: negative_test/databricks-metric-view/missing-currency-code.metric_view.yaml (accepted), negative_test/databricks-metric-view/no-columns.metric_view.yaml (accepted)
- `schemastore/dep-sync.json::dep_sync workspace manifest (7)` — `accepted 'negative_test/dep-sync/absolute-clone-root.yaml' though valid: false`
  - cases: negative_test/dep-sync/absolute-clone-root.yaml (accepted), negative_test/dep-sync/escaping-clone-root.yaml (accepted), negative_test/dep-sync/package-glob.yaml (accepted)
- `schemastore/dependabot-2.0.json::GitHub Dependabot v2 config (7)` — `accepted 'negative_test/dependabot-2.0/allow-no-subkeys-present.json' though valid: false`
  - cases: negative_test/dependabot-2.0/allow-no-subkeys-present.json (accepted), negative_test/dependabot-2.0/assignees-duplicate-values.json (accepted), negative_test/dependabot-2.0/assignees-no-values.json (accepted), negative_test/dependabot-2.0/assignees-value-is-empty-string.json (accepted), negative_test/dependabot-2.0/commit-message-no-subkeys.json (accepted), negative_test/dependabot-2.0/commit-message.prefix-development-max-length-exceeded.json (accepted), … and 117 more
- `schemastore/deployed.json::deployed cli (7)` — `accepted 'negative_test/deployed/.deployed.json' though valid: false`
  - cases: negative_test/deployed/.deployed.json (accepted)
- `schemastore/drupal-info.json::JSON schema for Drupal extension info file (7)` — `accepted 'negative_test/drupal-info/theme-info-wrong-library-name.yml' though valid: false`
  - cases: negative_test/drupal-info/theme-info-wrong-library-name.yml (accepted)
- `schemastore/drupal-services.json::JSON schema for Drupal services file (7)` — `accepted 'negative_test/drupal-services/drupal-services-alias.yml' though valid: false`
  - cases: negative_test/drupal-services/drupal-services-alias.yml (accepted)
- `schemastore/dust.json::Dust configuration (7)` — `accepted 'negative_test/dust/negative-integer.toml' though valid: false`
  - cases: negative_test/dust/negative-integer.toml (accepted)
- `schemastore/enonic-xp-cms-8.0.0-B4.json::enonic-xp-cms-8.0.0-B4 (2020-12)` — `accepted 'negative_test/enonic-xp-cms-8.0.0-B4/invalid-cms-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-cms-8.0.0-B4/invalid-cms-descriptor.yaml (accepted)
- `schemastore/enonic-xp-cms-8.0.0-B5.json::enonic-xp-cms-8.0.0-B5 (2020-12)` — `accepted 'negative_test/enonic-xp-cms-8.0.0-B5/invalid-cms-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-cms-8.0.0-B5/invalid-cms-descriptor.yaml (accepted)
- `schemastore/enonic-xp-cms-8.0.0.json::enonic-xp-cms-8.0.0 (2020-12)` — `accepted 'negative_test/enonic-xp-cms-8.0.0/invalid-cms-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-cms-8.0.0/invalid-cms-descriptor.yaml (accepted)
- `schemastore/enonic-xp-content-type-8.0.0-B4.json::enonic-xp-content-type-8.0.0-B4 (2020-12)` — `accepted 'negative_test/enonic-xp-content-type-8.0.0-B4/invalid-content-type-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-content-type-8.0.0-B4/invalid-content-type-descriptor.yaml (accepted)
- `schemastore/enonic-xp-content-type-8.0.0-B5.json::enonic-xp-content-type-8.0.0-B5 (2020-12)` — `accepted 'negative_test/enonic-xp-content-type-8.0.0-B5/invalid-content-type-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-content-type-8.0.0-B5/invalid-content-type-descriptor.yaml (accepted)
- `schemastore/enonic-xp-content-type-8.0.0.json::enonic-xp-content-type-8.0.0 (2020-12)` — `accepted 'negative_test/enonic-xp-content-type-8.0.0/invalid-content-type-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-content-type-8.0.0/invalid-content-type-descriptor.yaml (accepted)
- `schemastore/enonic-xp-mixin-8.0.0-B4.json::enonic-xp-mixin-8.0.0-B4 (2020-12)` — `accepted 'negative_test/enonic-xp-mixin-8.0.0-B4/invalid-mixin-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-mixin-8.0.0-B4/invalid-mixin-descriptor.yaml (accepted)
- `schemastore/enonic-xp-mixin-8.0.0-B5.json::enonic-xp-mixin-8.0.0-B5 (2020-12)` — `accepted 'negative_test/enonic-xp-mixin-8.0.0-B5/invalid-mixin-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-mixin-8.0.0-B5/invalid-mixin-descriptor.yaml (accepted)
- `schemastore/enonic-xp-mixin-8.0.0.json::enonic-xp-mixin-8.0.0 (2020-12)` — `accepted 'negative_test/enonic-xp-mixin-8.0.0/invalid-mixin-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-mixin-8.0.0/invalid-mixin-descriptor.yaml (accepted)
- `schemastore/enonic-xp-site-8.0.0-B4.json::enonic-xp-site-8.0.0-B4 (2020-12)` — `accepted 'negative_test/enonic-xp-site-8.0.0-B4/invalid-site-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-site-8.0.0-B4/invalid-site-descriptor.yaml (accepted)
- `schemastore/enonic-xp-site-8.0.0-B5.json::enonic-xp-site-8.0.0-B5 (2020-12)` — `accepted 'negative_test/enonic-xp-site-8.0.0-B5/invalid-site-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-site-8.0.0-B5/invalid-site-descriptor.yaml (accepted)
- … and 64 more

