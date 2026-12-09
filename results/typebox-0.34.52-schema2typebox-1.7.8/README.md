# typebox 0.34.52 + schema2typebox 1.7.8

TypeBox is a TypeScript type builder: one `Type.Object({...})` definition is
both a JSON Schema fragment and a static type, and `TypeCompiler` checks
instances against it. Its design center is the TypeScript end of the wire,
so its checker refuses schemas it didn't build. Going from JSON Schema to
TypeBox needs a separate generator; this row uses schema2typebox, the one
TypeBox's readme points at. Most of what it can't express becomes
`Type.Unknown()`.

_generated 2026-12-09T07:13:00Z_

**59 of 540 standard groups pass (10.9%)**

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
| 59 | 30 | 6 | 3 | 0 | 23 | 417 | 2 | 540 | 10.9% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 243 | 308 | 78.9% | 1664 | 14.6% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| additionalProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 9 | ❌❌❌❌❌❌❌❌❌ |
| allOf.json | 5 | 0 | 0 | 0 | 0 | 3 | 4 | 0 | 12 | ❌❌❌🦀🦀🦀✅✅✅✅✅❌ |
| anchor-legacy.json | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 0 | 14 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| anchor.json | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 9 | ❌❌❌❌❌❌❌❌❌ |
| anyOf.json | 2 | 0 | 0 | 0 | 0 | 3 | 3 | 0 | 8 | ❌❌🦀🦀🦀❌✅✅ |
| boolean_schema.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| const.json | 10 | 0 | 3 | 0 | 0 | 0 | 4 | 0 | 17 | ✅❌🚧❌✅✅🚧🚧❌❌✅✅✅✅✅✅✅ |
| contains.json | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 0 | 21 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| content.json | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 4 | ❌❌❌❌ |
| default.json | 1 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 3 | ❌❌✅ |
| dependentRequired.json | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 8 | ❌❌❌❌❌❌❌❌ |
| dependentSchemas.json | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 8 | ❌❌❌❌❌❌❌❌ |
| dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 0 | 21 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| enum.json | 11 | 0 | 0 | 0 | 0 | 5 | 1 | 0 | 17 | ✅🦀✅✅❌✅🦀✅🦀✅🦀✅🦀✅✅✅✅ |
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
| id-legacy.json | 2 | 0 | 0 | 0 | 0 | 0 | 38 | 0 | 40 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌✅❌✅❌❌❌❌❌❌❌❌❌ |
| id.json | 0 | 0 | 0 | 0 | 0 | 0 | 25 | 0 | 25 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| if-then-else.json | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 12 | ❌❌❌❌❌❌❌❌❌❌❌❌ |
| infinite-loop-detection-legacy.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| infinite-loop-detection.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| items.json | 1 | 1 | 0 | 0 | 0 | 2 | 24 | 0 | 28 | ❌❌❌❌❌❌❌🙈🦀🦀✅❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| maxItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| maxLength.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| maxProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 3 | ❌❌❌ |
| maximum.json | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 5 | ❌❌❌❌❌ |
| minItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| minLength.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| minProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| minimum.json | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 5 | ❌❌❌❌❌ |
| multipleOf.json | 1 | 0 | 1 | 0 | 0 | 0 | 4 | 0 | 6 | ❌❌❌❌✅🚧 |
| not.json | 5 | 0 | 0 | 0 | 0 | 2 | 2 | 0 | 9 | ✅✅✅❌✅🦀🦀✅❌ |
| oneOf.json | 2 | 1 | 0 | 0 | 0 | 4 | 4 | 0 | 11 | ❌❌🦀🦀🦀🦀❌✅🙈❌✅ |
| pattern.json | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 4 | ❌❌🚧🚧 |
| patternProperties.json | 0 | 1 | 0 | 0 | 0 | 0 | 5 | 0 | 6 | ❌❌❌❌❌🙈 |
| properties.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| propertyNames.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| recursiveRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 10 | ❌❌❌❌❌❌❌❌❌❌ |
| ref-legacy.json | 0 | 0 | 0 | 1 | 0 | 2 | 11 | 0 | 14 | ❌❌❌❌❌🤪🦀🦀❌❌❌❌❌❌ |
| ref.json | 4 | 0 | 0 | 1 | 0 | 0 | 17 | 1 | 23 | 🤯❌❌❌❌❌❌❌🤪❌❌❌❌❌✅✅✅✅❌❌❌❌❌ |
| required.json | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 5 | ❌❌❌❌❌ |
| type.json | 7 | 4 | 0 | 1 | 0 | 0 | 0 | 0 | 12 | 🙈✅✅✅🙈✅✅✅✅🤪🙈🙈 |
| unevaluatedItems.json | 0 | 0 | 0 | 0 | 0 | 1 | 46 | 0 | 47 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌🦀❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| unevaluatedProperties.json | 6 | 23 | 0 | 0 | 0 | 1 | 14 | 1 | 45 | ✅🙈🙈🙈🙈🦀✅🙈🙈✅✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈❌❌❌❌✅✅🙈🙈🙈🙈🙈🙈🙈🤯❌❌❌❌❌❌❌❌❌❌ |
| uniqueItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 10 | ❌❌❌❌❌❌❌❌❌❌ |
| vocabulary.json | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 4 | ❌✅❌✅ |
| **Total** | **59** | **30** | **6** | **3** | **0** | **23** | **417** | **2** | **540** |  |

### Failures

#### 🤯 `generation_panic` (2)

- `ref.json::root pointer ref (2020-12)` — `TypeError: Converting circular structure to JSON`
- `unevaluatedProperties.json::unevaluatedProperties + single cyclic ref (2020-12)` — `RangeError: Maximum call stack size exceeded`

#### ❌ `generation_error` (417)

313 distinct first-line errors; most common:

- **8×** `ResolverError: Error reading "<repo>/generators/typebox/folderInteger.json": the bakeoff forbids filesystem access`
- **6×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$recursiveRef":"#"}`
- **6×** `ResolverError: Error downloading http://localhost:1234/locationIndependentIdentifier.json`
- **5×** `ResolverError: Error reading "<repo>/generators/typebox/list": the bakeoff forbids filesystem access`
- **4×** `ResolverError: Error downloading http://localhost:1234/subSchemas.json`

Per group:

- `additionalProperties.json::additionalProperties being false does not allow other properties (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"additionalProperties":false,"patternProperties":{"^v":{}},"properties":{"bar":{}…`
- `additionalProperties.json::non-ASCII pattern with additionalProperties (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"additionalProperties":false,"patternProperties":{"^á":{}},"$id":"T"}`
- `additionalProperties.json::additionalProperties with schema (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"additionalProperties":{"type":"boolean"},"properties":{"bar":{},"foo":{}},"$id":…`
- `additionalProperties.json::additionalProperties can exist by itself (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"additionalProperties":{"type":"boolean"},"$id":"T"}`
- `additionalProperties.json::additionalProperties are allowed by default (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"bar":{},"foo":{}},"$id":"T"}`
- `additionalProperties.json::additionalProperties does not look in applicators (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"foo":{}}}`
- `additionalProperties.json::additionalProperties with null valued instance properties (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"additionalProperties":{"type":"null"},"$id":"T"}`
- `additionalProperties.json::additionalProperties with propertyNames (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"additionalProperties":{"type":"number"},"propertyNames":{"maxLength":5},"$id":"T…`
- `additionalProperties.json::dependentSchemas with additionalProperties (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"additionalProperties":false,"dependentSchemas":{"foo":{},"foo2":{"properties":{"…`
- `allOf.json::allOf (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"bar":{"type":"integer"}},"required":["bar"]}`
- `allOf.json::allOf with base schema (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"foo":{"type":"string"}},"required":["foo"]}`
- `allOf.json::allOf simple types (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"maximum":30}`
- `allOf.json::allOf combined with anyOf, oneOf (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"multipleOf":3}`
- `anchor-legacy.json::Location-independent identifier (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$ref":"#foo"}`
- `anchor-legacy.json::Location-independent identifier (id) (4)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"definitions":{"A":{"id":"#foo","type":"integer"}},"properties":{"foo":{"$ref":"#…`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (7)` — `ResolverError: Error downloading http://localhost:1234/nested.json`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (id) (4)` — `ResolverError: Error downloading http://localhost:1234/nested.json`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (7)` — `ResolverError: Error downloading https://example.com/schema-with-anchor`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (id) (4)` — `ResolverError: Error downloading https://example.com/schema-with-anchor`
- `anchor-legacy.json::URN base URI with URN and anchor ref (7)` — `TypeError: The argument 'url' urn:uuid:deadbeef-1234-ff00-00ff-4321feebdaed#something. Received 'Invalid port in url'`
- `anchor-legacy.json::URN base URI with URN and anchor ref (id) (4)` — `TypeError: The argument 'url' urn:uuid:deadbeef-1234-ff00-00ff-4321feebdaed#something. Received 'Invalid port in url'`
- `anchor-legacy.json::anchor within remote ref (7)` — `ResolverError: Error downloading http://localhost:1234/locationIndependentIdentifier.json`
- `anchor-legacy.json::anchor within remote ref (id) (4)` — `ResolverError: Error downloading http://localhost:1234/locationIndependentIdentifier.json`
- `anchor-legacy.json::Location-independent identifier in remote ref (7)` — `ResolverError: Error downloading http://localhost:1234/locationIndependentIdentifier.json`
- `anchor-legacy.json::Location-independent identifier in remote ref (id) (4)` — `ResolverError: Error downloading http://localhost:1234/locationIndependentIdentifier.json`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (7)` — `ResolverError: Error downloading http://localhost:1234/detached-ref.json`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (id) (4)` — `ResolverError: Error downloading http://localhost:1234/detached-ref.json`
- `anchor.json::Location-independent identifier (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$defs":{"A":{"$anchor":"foo","type":"integer"}},"$ref":"#foo","$id":"T"}`
- `anchor.json::Location-independent identifier with absolute URI (2020-12)` — `ResolverError: Error downloading http://localhost:1234/bar`
- `anchor.json::Location-independent identifier with base URI change in subschema (2020-12)` — `ResolverError: Error downloading http://localhost:1234/nested.json`
- `anchor.json::same $anchor with different base uri (2020-12)` — `ResolverError: Error reading "<repo>/generators/typebox/child1": the bakeoff forbids filesystem access`
- `anchor.json::Reference an anchor with a non-relative URI (2020-12)` — `ResolverError: Error downloading https://example.com/schema-with-anchor`
- `anchor.json::URN base URI with URN and anchor ref (2020-12)` — `TypeError: The argument 'url' urn:uuid:deadbeef-1234-ff00-00ff-4321feebdaed#something. Received 'Invalid port in url'`
- `anchor.json::anchor within remote ref (2020-12)` — `ResolverError: Error downloading http://localhost:1234/locationIndependentIdentifier.json`
- `anchor.json::Location-independent identifier in remote ref (2020-12)` — `ResolverError: Error downloading http://localhost:1234/locationIndependentIdentifier.json`
- `anchor.json::$ref to $ref finds detached $anchor (2020-12)` — `ResolverError: Error downloading http://localhost:1234/detached-ref.json`
- `anyOf.json::anyOf (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"minimum":2}`
- `anyOf.json::anyOf with base schema (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"maxLength":2}`
- `anyOf.json::anyOf complex types (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"bar":{"type":"integer"}},"required":["bar"]}`
- `boolean_schema.json::boolean schema 'true' (2020-12)` — `ResolverError: Error reading "<repo>/generators/typebox/": the bakeoff forbids filesystem access`
- `boolean_schema.json::boolean schema 'false' (2020-12)` — `Error: Expected a file path, URL, or object. Got false`
- `const.json::const with object (2020-12)` — `SyntaxError: Argument expression expected. (6:28)`
- `const.json::const with null (2020-12)` — `SyntaxError: Argument expression expected. (6:28)`
- `const.json::const with {"a": false} does not match {"a": 0} (2020-12)` — `SyntaxError: Argument expression expected. (6:28)`
- `const.json::const with {"a": true} does not match {"a": 1} (2020-12)` — `SyntaxError: Argument expression expected. (6:28)`
- `contains.json::contains keyword validation (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"contains":{"minimum":5},"$id":"T"}`
- `contains.json::contains keyword with const keyword (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"contains":{"const":5},"$id":"T"}`
- `contains.json::contains keyword with boolean schema true (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"contains":true,"$id":"T"}`
- `contains.json::contains keyword with boolean schema false (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"contains":false,"$id":"T"}`
- `contains.json::items + contains (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"contains":{"multipleOf":3},"items":{"multipleOf":2},"$id":"T"}`
- … and 367 more

#### 🦀 `compile_fail` (23)

23 distinct first-line errors; most common:

- **1×** `g_15eb9179f5086255.ts(14,27): error TS2345: Argument of type 'TUnknown' is not assignable to parameter of type 'TSchema[]'.`
- **1×** `g_1e8a293ea52fa9f5.ts(12,34): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- **1×** `g_2f296854df82b484.ts(12,41): error TS2345: Argument of type 'TLiteral<1>[]' is not assignable to parameter of type 'TSchema'.`
- **1×** `g_2f906fee05d2629f.ts(41,25): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- **1×** `g_2fcdc92229a336a7.ts(41,25): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`

Per group:

- `allOf.json::allOf with boolean schemas, all true (2020-12)` — `g_f0fe2cef59ac90ed.ts(12,34): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `allOf.json::allOf with boolean schemas, some false (2020-12)` — `g_5624b7cd9a68a5bf.ts(12,34): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `allOf.json::allOf with boolean schemas, all false (2020-12)` — `g_5c62acb2ae1997f7.ts(12,34): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `anyOf.json::anyOf with boolean schemas, all true (2020-12)` — `g_b299a37e3fc7af52.ts(12,30): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `anyOf.json::anyOf with boolean schemas, some true (2020-12)` — `g_adc44db4991b0ae7.ts(12,30): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `anyOf.json::anyOf with boolean schemas, all false (2020-12)` — `g_7b301e9e3da8497b.ts(12,30): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `enum.json::heterogeneous enum validation (2020-12)` — `g_b34998acf2b40351.ts(16,16): error TS2345: Argument of type 'undefined[]' is not assignable to parameter of type 'TSchema'.`
- `enum.json::enum with [false] does not match [0] (2020-12)` — `g_655bb30e54889f06.ts(12,41): error TS2345: Argument of type 'TLiteral<false>[]' is not assignable to parameter of type 'TSchema'.`
- `enum.json::enum with [true] does not match [1] (2020-12)` — `g_892d3ba33e2431b2.ts(12,41): error TS2345: Argument of type 'TLiteral<true>[]' is not assignable to parameter of type 'TSchema'.`
- `enum.json::enum with [0] does not match [false] (2020-12)` — `g_f780844c45d0ef11.ts(12,41): error TS2345: Argument of type 'TLiteral<0>[]' is not assignable to parameter of type 'TSchema'.`
- `enum.json::enum with [1] does not match [true] (2020-12)` — `g_2f296854df82b484.ts(12,41): error TS2345: Argument of type 'TLiteral<1>[]' is not assignable to parameter of type 'TSchema'.`
- `items.json::items and subitems (2019) (2019-09)` — `g_15eb9179f5086255.ts(14,27): error TS2345: Argument of type 'TUnknown' is not assignable to parameter of type 'TSchema[]'.`
- `items.json::items and subitems (7) (7)` — `g_9bca0a22a508d20a.ts(16,9): error TS2345: Argument of type 'TObject<{ foo: TOptional<TNull>; }>' is not assignable to parameter of type 'TSchema[]'.`
- `not.json::forbid everything with boolean schema true (2020-12)` — `g_c0116031e28355ec.ts(12,27): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `not.json::allow everything with boolean schema false (2020-12)` — `g_8ecb68b040209552.ts(12,27): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `oneOf.json::oneOf with boolean schemas, all true (2020-12)` — `g_f45eece91576a5c4.ts(41,25): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `oneOf.json::oneOf with boolean schemas, one true (2020-12)` — `g_2f906fee05d2629f.ts(41,25): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `oneOf.json::oneOf with boolean schemas, more than one true (2020-12)` — `g_2fcdc92229a336a7.ts(41,25): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `oneOf.json::oneOf with boolean schemas, all false (2020-12)` — `g_37593ec9196a739b.ts(41,25): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `ref-legacy.json::$ref to boolean schema true (7)` — `g_1e8a293ea52fa9f5.ts(12,34): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `ref-legacy.json::$ref to boolean schema false (7)` — `g_b7463fde41823089.ts(12,34): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `unevaluatedItems.json::unevaluatedItems with boolean schemas (2020-12)` — `g_c20efb2813aa28c5.ts(12,34): error TS2322: Type 'boolean' is not assignable to type 'TSchema'.`
- `unevaluatedProperties.json::unevaluatedProperties with adjacent bool additionalProperties (2020-12)` — `g_7c9f81c5875a0314.ts(14,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`

#### 🤪 `mixed` (3)

- `ref-legacy.json::naive replacement of $ref with its destination is not correct (7)` — `accepted 'do not evaluate the $ref inside the enum, definition exact match' though valid: false`
  - cases: do not evaluate the $ref inside the enum, definition exact match (accepted), match the enum exactly (rejected)
- `ref.json::naive replacement of $ref with its destination is not correct (2020-12)` — `accepted 'do not evaluate the $ref inside the enum, definition exact match' though valid: false`
  - cases: do not evaluate the $ref inside the enum, definition exact match (accepted), match the enum exactly (rejected)
- `type.json::multiple types can be specified in an array (2020-12)` — `a string is valid: the value does not match the type`
  - cases: a string is valid (rejected), a float is invalid (accepted)

#### 🚧 `false_reject` (6)

6 distinct first-line errors; most common:

- **1×** `ASCII letters match: Expected string to match '^\p{Letter}+$' at <root>`
- **1×** `[false] is valid: Expected false at <root>`
- **1×** `[true] is valid: Expected true at <root>`
- **1×** `a valid case with a Unicode letter: Expected string to match '^\p{Letter}+$' at <root>`
- **1×** `any integer is a multiple of 1e-8: Expected number to be a multiple of 1e-8 at <root>`

Per group:

- `const.json::const with array (2020-12)` — `same array is valid: Expected object at <root>`
  - cases: same array is valid (rejected)
- `const.json::const with [false] does not match [0] (2020-12)` — `[false] is valid: Expected false at <root>`
  - cases: [false] is valid (rejected)
- `const.json::const with [true] does not match [1] (2020-12)` — `[true] is valid: Expected true at <root>`
  - cases: [true] is valid (rejected)
- `multipleOf.json::small multiple of large integer (2020-12)` — `any integer is a multiple of 1e-8: Expected number to be a multiple of 1e-8 at <root>`
  - cases: any integer is a multiple of 1e-8 (rejected)
- `pattern.json::pattern with Unicode property escape requires unicode mode (2020-12)` — `ASCII letters match: Expected string to match '^\p{Letter}+$' at <root>`
  - cases: ASCII letters match (rejected), Non-ASCII letters match (rejected)
- `pattern.json::pattern with Unicode property escape (2020-12)` — `a valid case with a Unicode letter: Expected string to match '^\p{Letter}+$' at <root>`
  - cases: a valid case with a Unicode letter (rejected), another valid case with multiple Unicode letters (rejected)

#### 🙈 `false_accept` (30)

15 distinct first-line errors; most common:

- **9×** `accepted 'with unevaluated properties' though valid: false`
- **3×** `accepted 'when if is true and has unevaluated properties' though valid: false`
- **2×** `accepted 'base case: both properties present' though valid: false`
- **2×** `accepted 'number is invalid' though valid: false`
- **2×** `accepted 'with additional properties' though valid: false`

Per group:

- `items.json::items and subitems (2020-12)` — `accepted 'too many items' though valid: false`
  - cases: too many items (accepted), too many sub-items (accepted), wrong item (accepted), wrong sub-item (accepted)
- `oneOf.json::oneOf with required (2020-12)` — `accepted 'both invalid - invalid' though valid: false`
  - cases: both invalid - invalid (accepted), both valid - invalid (accepted)
- `patternProperties.json::patternProperties with Unicode property escape (2020-12)` — `accepted 'Unicode letter property name matches but value type is incorrect' though valid: false`
  - cases: Unicode letter property name matches but value type is incorrect (accepted)
- `type.json::integer type matches integers (2020-12)` — `accepted 'a float is not an integer' though valid: false`
  - cases: a float is not an integer (accepted)
- `type.json::object type matches objects (2020-12)` — `accepted 'an integer is not an object' though valid: false`
  - cases: an integer is not an object (accepted), a float is not an object (accepted), a string is not an object (accepted), an array is not an object (accepted), a boolean is not an object (accepted), null is not an object (accepted)
- `type.json::type: array or object (2020-12)` — `accepted 'number is invalid' though valid: false`
  - cases: number is invalid (accepted), string is invalid (accepted), null is invalid (accepted)
- `type.json::type: array, object or null (2020-12)` — `accepted 'number is invalid' though valid: false`
  - cases: number is invalid (accepted), string is invalid (accepted)
- `unevaluatedProperties.json::unevaluatedProperties schema (2020-12)` — `accepted 'with invalid unevaluated properties' though valid: false`
  - cases: with invalid unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties false (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with adjacent properties (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with adjacent patternProperties (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with nested properties (2020-12)` — `accepted 'with additional properties' though valid: false`
  - cases: with additional properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with nested patternProperties (2020-12)` — `accepted 'with additional properties' though valid: false`
  - cases: with additional properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with anyOf (2020-12)` — `accepted 'when one matches and has unevaluated properties' though valid: false`
  - cases: when one matches and has unevaluated properties (accepted), when two match and has unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with oneOf (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with not (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with if/then/else (2020-12)` — `accepted 'when if is true and has unevaluated properties' though valid: false`
  - cases: when if is true and has unevaluated properties (accepted), when if is false and has unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with if/then/else, then not defined (2020-12)` — `accepted 'when if is true and has unevaluated properties' though valid: false`
  - cases: when if is true and has unevaluated properties (accepted), when if is false and has unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with if/then/else, else not defined (2020-12)` — `accepted 'when if is true and has unevaluated properties' though valid: false`
  - cases: when if is true and has unevaluated properties (accepted), when if is false and has no unevaluated properties (accepted), when if is false and has unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with dependentSchemas (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with boolean schemas (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with $ref (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::unevaluatedProperties before $ref (2020-12)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)
- `unevaluatedProperties.json::nested unevaluatedProperties, outer true, inner false, properties outside (2020-12)` — `accepted 'with no nested unevaluated properties' though valid: false`
  - cases: with no nested unevaluated properties (accepted), with nested unevaluated properties (accepted)
- `unevaluatedProperties.json::nested unevaluatedProperties, outer true, inner false, properties inside (2020-12)` — `accepted 'with nested unevaluated properties' though valid: false`
  - cases: with nested unevaluated properties (accepted)
- `unevaluatedProperties.json::cousin unevaluatedProperties, true and false, true with properties (2020-12)` — `accepted 'with no nested unevaluated properties' though valid: false`
  - cases: with no nested unevaluated properties (accepted), with nested unevaluated properties (accepted)
- `unevaluatedProperties.json::cousin unevaluatedProperties, true and false, false with properties (2020-12)` — `accepted 'with nested unevaluated properties' though valid: false`
  - cases: with nested unevaluated properties (accepted)
- `unevaluatedProperties.json::property is evaluated in an uncle schema to unevaluatedProperties (2020-12)` — `accepted 'uncle keyword evaluation is not significant' though valid: false`
  - cases: uncle keyword evaluation is not significant (accepted)
- `unevaluatedProperties.json::in-place applicator siblings, allOf has unevaluated (2020-12)` — `accepted 'base case: both properties present' though valid: false`
  - cases: base case: both properties present (accepted), in place applicator siblings, foo is missing (accepted)
- `unevaluatedProperties.json::in-place applicator siblings, anyOf has unevaluated (2020-12)` — `accepted 'base case: both properties present' though valid: false`
  - cases: base case: both properties present (accepted), in place applicator siblings, bar is missing (accepted)

## Optional

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 15 | 8 | 0 | 0 | 0 | 0 | 75 | 0 | 98 | 15.3% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 57 | 71 | 80.3% | 1006 | 5.7% |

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
| optional/bignum.json | 4 | 2 | 0 | 0 | 0 | 0 | 8 | 0 | 14 | ✅✅✅❌❌❌❌❌❌🙈🙈✅❌❌ |
| optional/content.json | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 3 | ❌❌❌ |
| optional/cross-draft.json | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 4 | ❌❌❌❌ |
| optional/dependencies-compatibility.json | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 0 | 7 | ❌❌❌❌❌❌❌ |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/ecmascript-regex.json | 10 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 20 | ✅✅✅✅✅✅✅✅✅✅❌❌❌❌❌🙈🙈🙈🙈🙈 |
| optional/float-overflow.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| optional/format-assertion.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| optional/format-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| optional/format-time.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/non-bmp-regex.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| optional/non-schemas.json | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 0 | 13 | ❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| optional/zero-terminated-floats.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| **Total** | **15** | **8** | **0** | **0** | **0** | **0** | **75** | **0** | **98** |  |

### Failures

#### ❌ `generation_error` (75)

60 distinct first-line errors; most common:

- **7×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"regex","$id":"T"}`
- **3×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$ref":"#my_anchor"}`
- **3×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"hostname","$id":"T"}`
- **2×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"email","$id":"T"}`
- **2×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"idn-hostname","$id":"T"}`

Per group:

- `format-date-time.json::validation of date-time strings (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"date-time","$id":"T"}`
- `format-date.json::validation of date strings (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"date","$id":"T"}`
- `format-duration.json::validation of duration strings (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"duration","$id":"T"}`
- `format-email.json::validation of e-mail addresses (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"email","$id":"T"}`
- `format-email.json::validation of e-mail addresses against the RFC 5321 Mailbox rule (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"email","$id":"T"}`
- `format-hostname.json::validation of host names (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"hostname","$id":"T"}`
- `format-hostname.json::validation of host names without IDNA rules (6)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"hostname","$id":"T"}`
- `format-hostname.json::validation of A-label (punycode) host names (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"hostname","$id":"T"}`
- `format-idn-email.json::validation of an internationalized e-mail addresses (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"idn-email","$id":"T"}`
- `format-idn-hostname.json::validation of internationalized host names (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"idn-hostname","$id":"T"}`
- `format-idn-hostname.json::validation of separators in internationalized host names (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"idn-hostname","$id":"T"}`
- `format-ipv4.json::validation of IP addresses (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"ipv4","$id":"T"}`
- `format-ipv6.json::validation of IPv6 addresses (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"ipv6","$id":"T"}`
- `format-iri-reference.json::validation of IRI References (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"iri-reference","$id":"T"}`
- `format-iri.json::validation of IRIs (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"iri","$id":"T"}`
- `format-json-pointer.json::validation of JSON-pointers (JSON String Representation) (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"json-pointer","$id":"T"}`
- `format-regex.json::validation of regular expressions (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"regex","$id":"T"}`
- `format-relative-json-pointer.json::validation of Relative JSON Pointers (RJP) (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"relative-json-pointer","$id":"T"}`
- `format-time.json::validation of time strings (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"time","$id":"T"}`
- `format-uri-reference.json::validation of URI References (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"uri-reference","$id":"T"}`
- `format-uri-template.json::validation of URI-Templates (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"uri-template","$id":"T"}`
- `format-uri.json::validation of URIs (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"uri","$id":"T"}`
- `format-uuid.json::uuid format (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"uuid","$id":"T"}`
- `optional/bignum.json::maximum integer comparison (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"maximum":18446744073709552000,"$id":"T"}`
- `optional/bignum.json::float comparison with high precision (boolean) (4)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"exclusiveMaximum":true,"maximum":9.727837981879871e+26,"$id":"T"}`
- `optional/bignum.json::float comparison with high precision (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"exclusiveMaximum":9.727837981879871e+26,"$id":"T"}`
- `optional/bignum.json::minimum integer comparison (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"minimum":-18446744073709552000,"$id":"T"}`
- `optional/bignum.json::float comparison with high precision on negative numbers (boolean) (4)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"exclusiveMinimum":true,"minimum":-9.727837981879871e+26,"$id":"T"}`
- `optional/bignum.json::float comparison with high precision on negative numbers (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"exclusiveMinimum":-9.727837981879871e+26,"$id":"T"}`
- `optional/bignum.json::uniqueItems comparison with high precision (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"uniqueItems":true,"$id":"T"}`
- `optional/bignum.json::multipleOf with integers above 2^53 (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"multipleOf":3,"$id":"T"}`
- `optional/content.json::validation of string-encoded content based on media type (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"contentMediaType":"application/json","$id":"T"}`
- `optional/content.json::validation of binary string-encoding (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"contentEncoding":"base64","$id":"T"}`
- `optional/content.json::validation of binary-encoded media type documents (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"contentEncoding":"base64","contentMediaType":"application/json","$id":"T"}`
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2019) (7)` — `ResolverError: Error downloading http://localhost:1234/draft2019-09/dependentRequired.json`
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2020) (2019-09)` — `ResolverError: Error downloading http://localhost:1234/draft2020-12/prefixItems.json`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (7) (2020-12)` — `ResolverError: Error downloading http://localhost:1234/draft7/ignore-dependentRequired.json`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (2019) (2020-12)` — `ResolverError: Error downloading http://localhost:1234/draft2019-09/ignore-prefixItems.json`
- `optional/dependencies-compatibility.json::single dependency (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"dependencies":{"bar":["foo"]},"$id":"T"}`
- `optional/dependencies-compatibility.json::empty dependents (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"dependencies":{"bar":[]},"$id":"T"}`
- `optional/dependencies-compatibility.json::multiple dependents required (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"dependencies":{"quux":["foo","bar"]},"$id":"T"}`
- `optional/dependencies-compatibility.json::dependencies with escaped characters (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"dependencies":{"foo\nbar":["foo\rbar"],"foo\"bar":["foo'bar"]},"$id":"T"}`
- `optional/dependencies-compatibility.json::single schema dependency (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"dependencies":{"bar":{"properties":{"bar":{"type":"integer"},"foo":{"type":"inte…`
- `optional/dependencies-compatibility.json::boolean subschemas (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"dependencies":{"bar":false,"foo":true},"$id":"T"}`
- `optional/dependencies-compatibility.json::schema dependencies with escaped characters (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"dependencies":{"foo\tbar":{"minProperties":4},"foo'bar":{"required":["foo\"bar"]…`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (2020) (2020-12)` — `ResolverError: Error reading "<repo>/generators/typebox/item": the bakeoff forbids filesystem access`
- `optional/ecmascript-regex.json::patterns always use unicode semantics with pattern (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"pattern":"\\p{Letter}cole","$id":"T"}`
- `optional/ecmascript-regex.json::\w in patterns matches [A-Za-z0-9_], not unicode letters (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"pattern":"\\wcole","$id":"T"}`
- `optional/ecmascript-regex.json::pattern with ASCII ranges (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"pattern":"[a-z]cole","$id":"T"}`
- `optional/ecmascript-regex.json::\d in pattern matches [0-9], not unicode digits (2020-12)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"pattern":"^\\d+$","$id":"T"}`
- … and 25 more

#### 🙈 `false_accept` (8)

5 distinct first-line errors; most common:

- **2×** `accepted 'a slightly smaller decimal is invalid' though valid: false`
- **2×** `accepted 'ascii non-digits' though valid: false`
- **2×** `accepted 'literal unicode character in json string' though valid: false`
- **1×** `accepted 'a float is not an integer even without fractional part' though valid: false`
- **1×** `accepted 'unicode matching is case-sensitive' though valid: false`

Per group:

- `optional/bignum.json::enum comparison with high precision (2020-12)` — `accepted 'a slightly smaller decimal is invalid' though valid: false`
  - cases: a slightly smaller decimal is invalid (accepted), a slightly larger decimal is invalid (accepted)
- `optional/bignum.json::const comparison with high precision (2020-12)` — `accepted 'a slightly smaller decimal is invalid' though valid: false`
  - cases: a slightly smaller decimal is invalid (accepted), a slightly larger decimal is invalid (accepted)
- `optional/ecmascript-regex.json::patterns always use unicode semantics with patternProperties (2020-12)` — `accepted 'unicode matching is case-sensitive' though valid: false`
  - cases: unicode matching is case-sensitive (accepted)
- `optional/ecmascript-regex.json::\w in patternProperties matches [A-Za-z0-9_], not unicode letters (2020-12)` — `accepted 'literal unicode character in json string' though valid: false`
  - cases: literal unicode character in json string (accepted), unicode character in hex format in string (accepted), unicode matching is case-sensitive (accepted)
- `optional/ecmascript-regex.json::patternProperties with ASCII ranges (2020-12)` — `accepted 'literal unicode character in json string' though valid: false`
  - cases: literal unicode character in json string (accepted), unicode character in hex format in string (accepted)
- `optional/ecmascript-regex.json::\d in patternProperties matches [0-9], not unicode digits (2020-12)` — `accepted 'ascii non-digits' though valid: false`
  - cases: ascii non-digits (accepted), non-ascii digits (BENGALI DIGIT FOUR, BENGALI DIGIT TWO) (accepted)
- `optional/ecmascript-regex.json::patternProperties with non-ASCII digits (2020-12)` — `accepted 'ascii non-digits' though valid: false`
  - cases: ascii non-digits (accepted)
- `optional/zero-terminated-floats.json::some languages do not distinguish between different types of numeric value (4)` — `accepted 'a float is not an integer even without fractional part' though valid: false`
  - cases: a float is not an integer even without fractional part (accepted)

## Compound

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 100.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 34 | 34 | 100.0% | 34 | 100.0% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| compound/externally-tagged-union.json | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | ✅✅✅✅✅ |
| **Total** | **5** | **0** | **0** | **0** | **0** | **0** | **0** | **0** | **5** |  |

### Failures

_none: every group passed._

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

19 distinct first-line errors; most common:

- **3×** `ResolverError: Error reading "<repo>/generators/typebox/extendible-dynamic-ref.json": the bakeoff forbids filesystem access`
- **2×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"propertyDependencies":{"foo":{"bar":false}},"$id":"T"}`
- **2×** `ResolverError: Error reading "<repo>/generators/typebox/baseSchema": the bakeoff forbids filesystem access`
- **2×** `ResolverError: Error reading "<repo>/generators/typebox/item": the bakeoff forbids filesystem access`
- **2×** `ResolverError: Error reading "<repo>/generators/typebox/list": the bakeoff forbids filesystem access`

Per group:

- `dynamicRef.json::A $dynamicRef to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$dynamicRef":"items"}`
- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/list": the bakeoff forbids filesystem access`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/intermediate-scope": the bakeoff forbids filesystem access`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/list": the bakeoff forbids filesystem access`
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/inner_scope": the bakeoff forbids filesystem access`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/tree.json": the bakeoff forbids filesystem access`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/extendible-dynamic-ref.json": the bakeoff forbids filesystem access`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/extendible-dynamic-ref.json": the bakeoff forbids filesystem access`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/extendible-dynamic-ref.json": the bakeoff forbids filesystem access`
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (v1)` — `ResolverError: Error downloading http://localhost:1234/detached-dynamicref.json`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/item": the bakeoff forbids filesystem access`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/first": the bakeoff forbids filesystem access`
- `format-date-time.json::validation of date-time strings with RFC 9557 suffixes (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"date-time","$id":"T"}`
- `format-time.json::leap seconds are not valid times (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"format":"time","$id":"T"}`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/item": the bakeoff forbids filesystem access`
- `proposals/propertyDependencies/additionalProperties.json::propertyDependencies with additionalProperties (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"additionalProperties":false,"properties":{"foo2":{}},"propertyDependencies":{"fo…`
- `proposals/propertyDependencies/dynamicRef.json::multiple dynamic paths to the $dynamicRef keyword (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/genericList": the bakeoff forbids filesystem access`
- `proposals/propertyDependencies/dynamicRef.json::$dynamicAnchor inside propertyDependencies (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/inner": the bakeoff forbids filesystem access`
- `proposals/propertyDependencies/propertyDependencies.json::propertyDependencies doesn't act on non-objects (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"propertyDependencies":{"foo":{"bar":false}},"$id":"T"}`
- `proposals/propertyDependencies/propertyDependencies.json::propertyDependencies doesn't act on non-string property values (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"propertyDependencies":{"foo":{"bar":false}},"$id":"T"}`
- `proposals/propertyDependencies/propertyDependencies.json::multiple options selects the right one (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"propertyDependencies":{"foo":{"bar":{"maxProperties":2,"minProperties":2},"baz":…`
- `proposals/propertyDependencies/unevaluatedProperties.json::unevaluatedProperties can see inside propertyDependencies (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"foo":{"type":"string"}},"propertyDependencies":{"foo":{"foo1":{"pr…`
- `proposals/propertyDependencies/unevaluatedProperties.json::propertyDependencies with unevaluatedProperties (v1)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"foo2":{}},"propertyDependencies":{"foo":{},"foo2":{"bar":{"propert…`
- `unevaluatedItems.json::unevaluatedItems with $dynamicRef (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/baseSchema": the bakeoff forbids filesystem access`
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (v1)` — `ResolverError: Error reading "<repo>/generators/typebox/baseSchema": the bakeoff forbids filesystem access`

## SchemaStore

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 272 | 30 | 71 | 5 | 0 | 78 | 198 | 117 | 771 | 35.3% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 1247 | 1478 | 84.4% | 3970 | 31.4% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| schemastore/a* | 28 | 3 | 37 | 0 | 0 | 4 | 33 | 19 | 124 | 🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🚧🚧🚧🚧🚧🚧🚧🚧❌🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🚧🦀🤯🦀✅✅❌❌❌✅✅✅❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌🙈🚧🤯✅✅✅✅✅✅🙈✅✅❌🦀✅❌🦀❌❌✅❌🚧🤯🤯🚧✅✅✅✅🙈✅🤯🤯🤯🤯✅🤯✅✅❌❌❌❌❌✅🚧❌❌❌❌✅🚧✅✅✅ |
| schemastore/b* | 9 | 3 | 5 | 2 | 0 | 4 | 10 | 4 | 37 | 🤯🤯🚧✅🦀🤯❌❌✅❌❌❌❌❌❌❌🚧🦀🦀✅🙈🙈🙈✅✅✅✅🤯✅✅❌🦀🚧🚧🚧🤪🤪 |
| schemastore/c* | 15 | 7 | 1 | 1 | 0 | 14 | 16 | 3 | 57 | 🙈🤯🦀❌❌✅❌✅🚧🤪❌🦀✅🙈🦀🦀❌❌🦀🦀🦀❌✅✅🦀❌❌🦀🦀🙈✅🙈❌🤯✅🙈🦀❌🦀🦀🦀❌✅❌✅✅❌🤯✅❌🙈✅🙈✅✅✅❌ |
| schemastore/d* | 28 | 1 | 3 | 1 | 0 | 4 | 5 | 4 | 46 | ❌❌🤯✅✅🚧✅✅❌✅✅✅✅✅✅✅✅✅✅🤯✅✅❌✅✅🤯🚧🦀✅❌✅🤯🙈🦀✅✅✅✅✅✅✅🦀✅🤪🚧🦀 |
| schemastore/e* | 27 | 3 | 3 | 0 | 0 | 8 | 6 | 31 | 78 | 🦀🦀🚧✅🚧✅✅✅✅✅✅✅✅✅✅✅✅🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯✅✅✅🙈🙈🙈✅✅✅🤯🤯🤯✅✅✅🦀✅✅❌❌✅✅✅🚧🤯🦀🦀🦀🦀🦀❌❌❌❌ |
| schemastore/f* | 1 | 0 | 1 | 0 | 0 | 0 | 7 | 1 | 10 | ❌🚧❌✅🤯❌❌❌❌❌ |
| schemastore/g* | 16 | 1 | 3 | 0 | 0 | 7 | 10 | 2 | 39 | 🚧🦀✅✅❌❌❌✅✅✅🦀✅✅❌🦀🦀✅🚧✅🙈❌🦀✅✅✅🤯✅🚧❌🦀🦀✅🤯❌❌❌❌✅✅ |
| schemastore/h* | 13 | 0 | 2 | 0 | 0 | 3 | 4 | 0 | 22 | 🚧✅✅❌🦀✅🦀✅✅❌❌✅✅✅🦀✅✅✅🚧❌✅✅ |
| schemastore/i* | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 5 | ✅✅✅✅🤯 |
| schemastore/j* | 6 | 1 | 0 | 0 | 0 | 1 | 9 | 3 | 20 | ✅🤯❌❌❌✅❌❌❌❌✅🦀❌✅✅❌🤯🤯✅🙈 |
| schemastore/k* | 2 | 0 | 1 | 0 | 0 | 0 | 10 | 0 | 13 | ❌❌❌❌❌❌❌❌✅🚧❌✅❌ |
| schemastore/l* | 12 | 1 | 2 | 0 | 0 | 2 | 3 | 3 | 23 | ✅🦀🚧❌✅✅✅✅❌✅✅❌✅✅🤯🤯🦀🤯🚧✅✅✅🙈 |
| schemastore/m* | 20 | 1 | 0 | 1 | 0 | 5 | 14 | 5 | 46 | 🦀🤯🤪🤯✅❌❌❌❌❌✅✅🙈✅❌❌✅🦀✅✅✅🤯✅🤯❌✅🤯✅✅✅❌✅✅✅✅🦀❌🦀❌🦀✅❌✅❌❌✅ |
| schemastore/n* | 7 | 0 | 0 | 0 | 0 | 1 | 5 | 2 | 15 | ✅🤯❌❌❌❌🤯❌✅✅✅✅🦀✅✅ |
| schemastore/o* | 6 | 1 | 0 | 0 | 0 | 5 | 1 | 2 | 15 | ✅🦀✅🦀🤯🤯✅✅❌🙈🦀🦀🦀✅✅ |
| schemastore/p* | 17 | 3 | 1 | 0 | 0 | 6 | 16 | 6 | 49 | ❌✅✅❌❌❌❌❌🤯✅🤯✅❌❌❌🦀✅✅✅✅🦀🤯❌✅✅✅🦀❌✅🦀🙈❌🦀❌🤯❌✅✅🤯✅✅❌🚧✅🙈🙈🤯🦀❌ |
| schemastore/q* | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | 4 | ✅🦀🤯✅ |
| schemastore/r* | 8 | 0 | 3 | 0 | 0 | 0 | 8 | 1 | 20 | 🚧✅❌✅❌❌✅❌❌✅❌❌🚧🚧🤯✅✅✅❌✅ |
| schemastore/s* | 19 | 0 | 2 | 0 | 0 | 5 | 11 | 19 | 56 | ✅✅✅🚧✅🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯🤯❌🚧❌❌❌❌🦀❌🦀✅🦀🦀✅✅❌✅❌❌✅✅✅🦀🤯✅🤯🤯🤯✅✅✅✅❌🤯✅❌✅🤯✅ |
| schemastore/t* | 11 | 1 | 3 | 0 | 0 | 6 | 21 | 3 | 45 | ❌✅🦀❌🚧❌❌❌❌🚧❌✅❌✅🤯✅✅✅✅✅🚧🦀❌✅❌❌❌🦀❌❌🙈❌❌🦀🦀🦀❌✅🤯🤯✅❌❌❌❌ |
| schemastore/u* | 1 | 0 | 3 | 0 | 0 | 1 | 2 | 2 | 9 | 🦀❌🤯🚧✅🚧🤯❌🚧 |
| schemastore/v* | 11 | 1 | 0 | 0 | 0 | 0 | 2 | 1 | 15 | ✅✅✅✅✅✅🙈🤯❌❌✅✅✅✅✅ |
| schemastore/w* | 7 | 3 | 0 | 0 | 0 | 0 | 1 | 1 | 12 | ✅✅🤯❌✅🙈✅✅✅✅🙈🙈 |
| schemastore/x* | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 🚧 |
| schemastore/y* | 2 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 4 | ✅❌✅🦀 |
| schemastore/z* | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 3 | 6 | ❌🤯🤯❌❌🤯 |
| **Total** | **272** | **30** | **71** | **5** | **0** | **78** | **198** | **117** | **771** |  |

### Failures

#### 🤯 `generation_panic` (117)

2 distinct first-line errors; most common:

- **115×** `TypeError: Converting circular structure to JSON`
- **2×** `RangeError: Maximum call stack size exceeded`

Per group:

- `schemastore/abc-clinical-demand-forecast-1.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-2.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-3.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-4.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-5.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-5.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-5.2.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-5.3.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-6.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/abc-clinical-demand-forecast-6.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/accelerator.json::accelerator (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/allstar-action.json::Allstar Action policy configuration (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/appveyor.json::JSON schema for AppVeyor CI configuration files (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/architectfx.json::ArchitectFX Documents Schema (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/aurora-1.1.json::Aurora Agile Meta Framework (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/aurora-1.2.json::Aurora Agile Meta Framework (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/aurora-1.3.json::Aurora Agile Meta Framework (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/aurora-2.0.json::Aurora Agile Meta Framework (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/avro-avsc.json::Avro Schema Definition (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/babelrc.json::JSON schema for Babel 6+ configuration files (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/bamboo-spec.json::Bamboo CI Specification (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/bigquery-table.json::bigquery-table (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/bukkit-plugin.json::JSON schema for Bukkit Plugin YAML (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/cargo-make.json::Makefile.toml (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/cloudify.json::Blueprint (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/component.json::JSON schema for component.json files (7)` — `RangeError: Maximum call stack size exceeded`
- `schemastore/databricks-metric-view.json::Databricks Unity Catalog metric view (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/devup.json::DevupJson (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/dofigen.json::Dofigen (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/drupal-config.json::JSON schema for Drupal configuration schema file (7)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-cms-8.0.0-B4.json::enonic-xp-cms-8.0.0-B4 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-cms-8.0.0-B5.json::enonic-xp-cms-8.0.0-B5 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-cms-8.0.0.json::enonic-xp-cms-8.0.0 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-content-type-8.0.0-B4.json::enonic-xp-content-type-8.0.0-B4 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-content-type-8.0.0-B5.json::enonic-xp-content-type-8.0.0-B5 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-content-type-8.0.0.json::enonic-xp-content-type-8.0.0 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-form-fragment-8.0.0-B4.json::enonic-xp-form-fragment-8.0.0-B4 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-form-fragment-8.0.0-B5.json::enonic-xp-form-fragment-8.0.0-B5 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-form-fragment-8.0.0.json::enonic-xp-form-fragment-8.0.0 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-idprovider-8.0.0-B4.json::enonic-xp-idprovider-8.0.0-B4 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-idprovider-8.0.0-B5.json::enonic-xp-idprovider-8.0.0-B5 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-idprovider-8.0.0.json::enonic-xp-idprovider-8.0.0 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-layout-8.0.0-B4.json::enonic-xp-layout-8.0.0-B4 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-layout-8.0.0-B5.json::enonic-xp-layout-8.0.0-B5 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-layout-8.0.0.json::enonic-xp-layout-8.0.0 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-macro-8.0.0-B4.json::enonic-xp-macro-8.0.0-B4 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-macro-8.0.0-B5.json::enonic-xp-macro-8.0.0-B5 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-macro-8.0.0.json::enonic-xp-macro-8.0.0 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-mixin-8.0.0-B4.json::enonic-xp-mixin-8.0.0-B4 (2020-12)` — `TypeError: Converting circular structure to JSON`
- `schemastore/enonic-xp-mixin-8.0.0-B5.json::enonic-xp-mixin-8.0.0-B5 (2020-12)` — `TypeError: Converting circular structure to JSON`
- … and 67 more

#### ❌ `generation_error` (198)

143 distinct first-line errors; most common:

- **12×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- **8×** `ResolverError: Error reading "<repo>/generators/typebox/base.json": the bakeoff forbids filesystem access`
- **4×** `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"pattern":"\\.icon$"}`
- **4×** `ResolverError: Error downloading https://www.schemastore.org/partial-typo3-imports.json`
- **4×** `ResolverError: Error reading "<repo>/generators/typebox/grunt-task": the bakeoff forbids filesystem access`

Per group:

- `schemastore/abc-rest-api-replace-supply-plan-contents-response-1.0.0.json::ABC-Plan REST API: replace Supply Plan contents response (7)` — `SyntaxError: '=' expected. (5:27)`
- `schemastore/agripparc-1.3.json::JSON schema for the Agrippa config file (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"Whether to generate React Native components"}`
- `schemastore/agripparc-1.4.json::JSON schema for the Agrippa config file (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"Whether to generate React Native components"}`
- `schemastore/aiconfig-1.0.json::aiconfig-1.0 (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"Data representing the attachment"}`
- `schemastore/aiproj-1.1.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.10.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.11.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.12.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.2.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.3.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.4.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.5.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.6.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.7.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.8.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/aiproj-1.9.json::aiproj (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"properties":{"EmailRecipients":{"maxItems":10,"minItems":0,"type":"array"},"Enab…`
- `schemastore/airlock-microgateway-3.0.json::airlock-microgateway-3.0 (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"The regular expression that must match the value of the specified …`
- `schemastore/airlock-microgateway-3.1.json::airlock-microgateway-3.1 (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"The regular expression that must match the value of the specified …`
- `schemastore/airlock-microgateway-3.2.json::airlock-microgateway-3.2 (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"The regular expression that must match the value of the specified …`
- `schemastore/amplify.json::AWS Amplify build specification (amplify.yml) (7)` — `SyntaxError: '=' expected. (5:42)`
- `schemastore/anywork-ac-1.0.json::AnyWork Automation config (7)` — `ResolverError: Error reading "<repo>/generators/typebox/base.json": the bakeoff forbids filesystem access`
- `schemastore/apibuilder.json::API Builder Schema (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"The default value for this header. If specified, generated clients…`
- `schemastore/app-config.json::Application Configuration Schema (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"The interval at which the catalog should process its entities."}`
- `schemastore/appsettings.json::JSON schema ASP.NET Core's appsettings.json file (7)` — `SyntaxError: '=' expected. (5:33)`
- `schemastore/azure-deviceupdate-import-manifest-4.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 4.0 (7)` — `ResolverError: Error reading "<repo>/generators/typebox/azure-deviceupdate-manifest-definitions-4.0.json": the bakeoff forbids filesystem access`
- `schemastore/azure-deviceupdate-import-manifest-5.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 5.0 (7)` — `ResolverError: Error reading "<repo>/generators/typebox/azure-deviceupdate-manifest-definitions-5.0.json": the bakeoff forbids filesystem access`
- `schemastore/azure-deviceupdate-update-manifest-4.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `ResolverError: Error reading "<repo>/generators/typebox/azure-deviceupdate-manifest-definitions-4.0.json": the bakeoff forbids filesystem access`
- `schemastore/azure-deviceupdate-update-manifest-5.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `ResolverError: Error reading "<repo>/generators/typebox/azure-deviceupdate-manifest-definitions-5.0.json": the bakeoff forbids filesystem access`
- `schemastore/azure-devops-extension-manifest-1.0.json::azure-devops-extension-manifest-1.0 (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"description":"Properties that are fed to the contribution filter class"}`
- `schemastore/azure-iot-edge-deployment-template-1.0.json::JSON schema for Azure IoT Edge Deployment Template version 1.0 (7)` — `ResolverError: Error reading "<repo>/generators/typebox/azure-iot-edge-deployment-1.0.json": the bakeoff forbids filesystem access`
- `schemastore/azure-iot-edge-deployment-template-2.0.json::JSON schema for Azure IoT Edge Deployment Template version 2.0 (7)` — `ResolverError: Error reading "<repo>/generators/typebox/azure-iot-edge-deployment-2.0.json": the bakeoff forbids filesystem access`
- `schemastore/azure-iot-edge-deployment-template-3.0.json::JSON schema for Azure IoT Edge Deployment Template version 3.0 (Edge Agent schema v1.1 + Edge Hub schema v1.1 ) (7)` — `ResolverError: Error reading "<repo>/generators/typebox/azure-iot-edgeagent-deployment-1.1.json": the bakeoff forbids filesystem access`
- `schemastore/azure-iot-edge-deployment-template-4.0.json::JSON schema for Azure IoT Edge Deployment Template version 4.0 (Edge Agent schema v1.1 + Edge Hub schema v1.2 ) (7)` — `ResolverError: Error reading "<repo>/generators/typebox/azure-iot-edgeagent-deployment-1.1.json": the bakeoff forbids filesystem access`
- `schemastore/bitrise-step.json::bitrise-step (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$id":"https://json.schemastore.org/bitrise-step.json","$schema":"http://json-sch…`
- `schemastore/bitrise.json::bitrise (7)` — `ResolverError: Error reading "<repo>/generators/typebox/bitrise-step.json": the bakeoff forbids filesystem access`
- `schemastore/bootstraprc.json::JSON schema for Webpack's bootstrap-loader configuration file (7)` — `SyntaxError: '=' expected. (5:33)`
- `schemastore/bosh-bpm-config.json::bosh-bpm-config (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$comment":"Schema built from [BPM docs](https://github.com/cloudfoundry/bpm-rele…`
- `schemastore/bosh-cpi-config.json::bosh-cpi-config (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$comment":"This schema was built from information on https://bosh.io/docs/cpi-co…`
- `schemastore/bosh-deploy-config.json::bosh-deploy-config (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$comment":"This schema was built from information on https://bosh.io/docs/deploy…`
- `schemastore/bosh-job-spec.json::BOSH Job Spec (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$comment":"Schema built from https://bosh.io/docs/jobs/.","$id":"https://json.sc…`
- `schemastore/bosh-ops-file.json::BOSH Ops File (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$comment":"Schema built from https://bosh.io/docs/cli-ops-files/.","$id":"https:…`
- `schemastore/bosh-package-spec.json::BOSH Package Spec (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"$id":"https://www.schemastore.org/bosh-package-spec.json","$schema":"http://json…`
- `schemastore/bunfig.json::Bun configuration (7)` — `Error: Unsupported schema. Did not match any type of the parsers. Schema was: {"pattern":"\\*"}`
- `schemastore/cargo.json::Cargo.toml (7)` — `ResolverError: Error downloading https://www.schemastore.org/cargo-lints-cargo.json`
- `schemastore/case_schema.json::case (7)` — `SyntaxError: 'case' is not allowed as a variable declaration name. (6:14)`
- `schemastore/cdk.json::Schema for AWS CDK context files (cdk.json) (7)` — `SyntaxError: '=' expected. (5:41)`
- `schemastore/cheatsheets.json::A cheatsheet config schema (7)` — `ResolverError: Error reading "<repo>/generators/typebox/base.json": the bakeoff forbids filesystem access`
- `schemastore/cibuildwheel.json::cibuildwheel (7)` — `ResolverError: Error reading "<repo>/generators/typebox/partial-cibuildwheel.json": the bakeoff forbids filesystem access`
- `schemastore/cinnamon-spice.info.json::Cinnamon Spice info.json schema (7)` — `ResolverError: Error reading "<repo>/generators/typebox/base.json": the bakeoff forbids filesystem access`
- `schemastore/clangd.json::clangd (7)` — `ResolverError: Error reading "<repo>/generators/typebox/base.json": the bakeoff forbids filesystem access`
- … and 148 more

#### 🦀 `compile_fail` (78)

78 distinct first-line errors; most common:

- **1×** `g_014210b5950528f5.ts(180,44): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- **1×** `g_070d85aabfc0d5db.ts(1763,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- **1×** `g_087f8b323f5b7fa2.ts(1164,42): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- **1×** `g_0c0b1b4ea5d40a2d.ts(130,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- **1×** `g_0cd0ac049befb220.ts(71,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`

Per group:

- `schemastore/abtop.json::abtop configuration (7)` — `g_0cd0ac049befb220.ts(71,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/act3.json::act3 configuration (7)` — `g_a9f5c825662b7124.ts(45,38): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/amx-muse.json::amx-muse (7)` — `g_c60d7cc27162b9f7.ts(55,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/anywork-ac-1.1.json::AnyWork Automation Configuration schema (7)` — `g_bbefe4330f2a015a.ts(26,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/bigconfig.json::Bigconfig (7)` — `g_38b2be13bd971884.ts(1291,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/bowerrc.json::JSON schema for .bowerrc files (7)` — `g_7534ba0b97419a8c.ts(169,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/boyka-config.json::boyka-config (7)` — `g_b1a5d4a680c67610.ts(1132,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/bungee-plugin.json::JSON schema for BungeeCord Plugin YAML (7)` — `g_69b6ec20abb17ee2.ts(40,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/cargo-mutants-config.json::cargo-mutants config (7)` — `g_6e1a8ba99ca8902d.ts(179,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/chezmoi.json::chezmoi configuration (7)` — `g_1bf0ea4e28548ba2.ts(69,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/chrome-manifest.json::JSON schema for Google Chrome extension manifest files (7)` — `g_de4ebc092689b90b.ts(755,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/chutzpah.json::JSON schema for Chutzpah test runner settings files (7)` — `g_65d4c0c256553ee4.ts(447,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/clang-format-18.x.json::.clang-format config (7)` — `g_803a0d18fddcfad8.ts(1315,11): error TS2739: Type '{ enum: string[]; type: string; }' is missing the following properties from type 'TSchema': params, static, …`
- `schemastore/clang-format-21.x.json::.clang-format config (7)` — `g_5165e76f11eaf9ae.ts(1562,11): error TS2739: Type '{ const: string; }' is missing the following properties from type 'TSchema': params, static, [Kind]`
- `schemastore/clang-tidy.json::clang-tidy (7)` — `g_7269b275c71513b9.ts(184,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/claude-code-launch.json::launch configuration (7)` — `g_3b5d3acf6f5b0517.ts(86,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/claude-code-settings.json::Claude Code Settings (7)` — `g_860402ed3e24f6c4.ts(13625,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/clib.json::clib (7)` — `g_2838aaa420d51b8b.ts(78,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/codex-hooks.json::Codex hooks configuration (7)` — `g_2e3778c7c5e6a9e3.ts(59,50): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/codex-skill-metadata.json::Codex skill metadata (7)` — `g_4ef36db3d2acd7ea.ts(59,44): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/coffeelint.json::JSON schema for coffeelint.json files (7)` — `g_e532957473675c62.ts(701,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/commit-check.json::commit-check (7)` — `g_910c6d801b604665.ts(101,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/dotnet-tools.json::dotnet-tools (7)` — `g_d9f4b25b5497a74f.ts(24,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/drupal-layouts.json::JSON schema for Drupal layouts file (7)` — `g_b040feaa04620bb8.ts(32,40): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/drupal-recipe.json::New recipe (7)` — `g_53ecc2bf1ef9c04d.ts(55,21): error TS2345: Argument of type 'TObject<{ property_name: TString; value: TUnion<[TString, TNumber, TBoolean, TArray<TUnknown>]>; }…`
- `schemastore/dust.json::Dust configuration (7)` — `g_105815a2f95b494f.ts(179,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/easyvcr-net.json::EasyVCR .NET cassette (7)` — `g_d5a80f0c29e3e654.ts(84,32): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/elgato-stream-deck-plugin.json::Elgato Stream Deck Manifest (7)` — `g_2bda93d71e175e9d.ts(369,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/epr-manifest.json::JSON schema for Entry Point Regulation manifest files (7)` — `g_2f1dca1f0c9056f8.ts(71,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/expo-40.0.0.json::JSON schema for Expo SDK 40 app manifest (7)` — `g_60a368215df27b49.ts(528,58): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/expo-42.0.0.json::JSON schema for Expo SDK 42 app manifest (7)` — `g_8489d085414c530d.ts(21,71): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/expo-46.0.0.json::JSON schema for Expo SDK 46 app manifest (7)` — `g_d9c5c96150b1c66c.ts(21,71): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/expo-52.0.0.json::expo-52.0.0 (7)` — `g_65c11cfb63da5eff.ts(49,73): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/expo-53.0.0.json::JSON schema for Expo SDK 53 app manifest (7)` — `g_70247f3901f35c83.ts(51,73): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/gama.json::GAMA configuration (7)` — `g_37d9e69f9ff7e7c5.ts(24,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/git-cliff.json::git-cliff configuration (7)` — `g_c42ba4bac019929c.ts(100,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/github-cli-config.json::GitHub CLI configuration (7)` — `g_1f770ee8be07822c.ts(126,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/github-cli-hosts.json::GitHub CLI hosts configuration (7)` — `g_9fb5744c1cb07b78.ts(116,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/github-prompt.json::GitHub Models prompt file (7)` — `g_bcb3cffd92259170.ts(30,44): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/global.json::JSON schema for the .NET global configuration file (7)` — `g_d0695eb1e7cb7220.ts(104,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/gollama.json::gollama configuration (7)` — `g_8b93a5f18bdf6624.ts(53,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/haijun-code-settings.json::haijun-code-settings (7)` — `g_ce99995cd6a3299b.ts(3643,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/haijun-tracks-discovery.json::Haijun Tracks Discovery Index (7)` — `g_c984a4cec8eefa29.ts(67,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/host-meta.json::JSON schema for host-meta files (7)` — `g_94b09c66d67cc73b.ts(42,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/jscpd.json::jscpd (7)` — `g_070d85aabfc0d5db.ts(1763,36): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/language-configuration.json::Language configuration (7)` — `g_6319a27d4662e1b1.ts(23,33): error TS2345: Argument of type 'TString' is not assignable to parameter of type 'TSchema[]'.`
- `schemastore/litertlm_manifest.json::litertlm deployment manifest (7)` — `g_8221ee9d77328b6e.ts(177,34): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/madge.json::Madge configuration (7)` — `g_487b4c0dd4d186cb.ts(105,46): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/minecraft-custom-main-menu-mod.json::Minecraft Custom Main Menu Mod Schema (7)` — `g_956bd36f0cef2b0a.ts(21,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- `schemastore/mocharc.json::Mocha JS Configuration File Schema (7)` — `g_0d75bb8e3b47c317.ts(170,30): error TS2345: Argument of type 'boolean' is not assignable to parameter of type 'TSchema'.`
- … and 28 more

#### 🤪 `mixed` (5)

- `schemastore/bxci.schema-2.x.json::bxci.schema-2.x (7)` — `test/bxci.schema-2.x/bxci-cache.yml: Unknown format 'uri' at /config/cache/repository/address`
  - cases: test/bxci.schema-2.x/bxci-cache.yml (rejected), test/bxci.schema-2.x/bxci-vulnerability-scan.yml (rejected), test/bxci.schema-2.x/bxci.yml (rejected), negative_test/bxci.schema-2.x/bxci-output-docker-wrong-args.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-parallel-stage-no-stages.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-singe-stage-no-steps.yml (accepted), … and 1 more
- `schemastore/bxci.schema-3.x.json::bxci.schema-3.x (7)` — `test/bxci.schema-3.x/bxci.yml: Unknown format 'uri' at /output/docker/publish/0/registry`
  - cases: test/bxci.schema-3.x/bxci.yml (rejected), negative_test/bxci.schema-3.x/bxci-output-docker-image-missing-properties.yml (accepted), negative_test/bxci.schema-3.x/bxci-stages-parallel-stage-no-stages.yml (accepted), negative_test/bxci.schema-3.x/bxci-stages-singe-stage-no-steps.yml (accepted), negative_test/bxci.schema-3.x/bxci-stages-wrong-fail-fast.yml (accepted)
- `schemastore/chart.json::Helm Chart.yaml (7)` — `test/chart/full.json: Expected union value at /dependencies/0/repository`
  - cases: test/chart/full.json (rejected), negative_test/chart/v2-with-depends-on.json (accepted), negative_test/chart/v2-with-depends-on.yaml (accepted)
- `schemastore/drupal-services.json::JSON schema for Drupal services file (7)` — `test/drupal-services/drupal-services.yml: Expected kind 'ExtendedOneOf' at /services/example.with_module_handler`
  - cases: test/drupal-services/drupal-services.yml (rejected), negative_test/drupal-services/drupal-services-arguments.yml (accepted)
- `schemastore/mail-servers-config.json::Mail Servers Configuration (7)` — `test/mail-servers-config/valid-complete.json: Unknown format 'hostname' at /gmail.com/imap/host`
  - cases: test/mail-servers-config/valid-complete.json (rejected), test/mail-servers-config/valid-default-ports.json (rejected), test/mail-servers-config/valid-minimal-imap-smtp.json (rejected), test/mail-servers-config/valid-multiple-protocols.json (rejected), test/mail-servers-config/valid-pop-only.json (rejected), negative_test/mail-servers-config/empty-object.json (accepted)

#### 🚧 `false_reject` (71)

71 distinct first-line errors; most common:

- **1×** `test/abc-inventory-module-data-1.0.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
- **1×** `test/abc-inventory-module-data-2.0.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
- **1×** `test/abc-inventory-module-data-3.0.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
- **1×** `test/abc-inventory-module-data-4.0.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
- **1×** `test/abc-inventory-module-data-5.1.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`

Per group:

- `schemastore/abc-inventory-module-data-1.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-1.0.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
  - cases: test/abc-inventory-module-data-1.0.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-2.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-2.0.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
  - cases: test/abc-inventory-module-data-2.0.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-3.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-3.0.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
  - cases: test/abc-inventory-module-data-3.0.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-4.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-4.0.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
  - cases: test/abc-inventory-module-data-4.0.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-5.1.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-5.1.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
  - cases: test/abc-inventory-module-data-5.1.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-5.2.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-5.2.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
  - cases: test/abc-inventory-module-data-5.2.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-5.3.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-5.3.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
  - cases: test/abc-inventory-module-data-5.3.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-inventory-module-data-5.4.0.json::ABCInventoryModuleData JSON Schema (7)` — `test/abc-inventory-module-data-5.4.0/abc-inventory-module-data.json: Expected kind 'ExtendedOneOf' at /ABCTransactions/0`
  - cases: test/abc-inventory-module-data-5.4.0/abc-inventory-module-data.json (rejected)
- `schemastore/abc-supply-plan-1.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-1.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-1.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-10.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-10.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-10.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-10.1.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-10.1.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-10.1.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-11.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.1.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.1.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-11.1.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.2.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.2.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-11.2.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.3.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.3.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-11.3.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-11.4.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-11.4.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-11.4.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-12.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-12.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-12.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-13.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-13.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-13.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-14.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.1.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.1.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-14.1.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.2.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.2.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-14.2.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.3.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.3.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-14.3.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.4.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.4.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-14.4.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-14.5.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-14.5.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-14.5.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-2.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-2.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-2.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-3.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-3.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-3.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-4.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-4.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-4.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-5.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-5.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-5.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-6.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-6.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-6.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-7.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-7.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-7.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-8.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-8.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-8.0.0/abc-supply-plan.json (rejected)
- `schemastore/abc-supply-plan-9.0.0.json::ABCSupplyPlan JSON Schema (7)` — `test/abc-supply-plan-9.0.0/abc-supply-plan.json: Unknown format 'date' at /planDate`
  - cases: test/abc-supply-plan-9.0.0/abc-supply-plan.json (rejected)
- `schemastore/all-contributors.json::All Contributors configuration file (7)` — `test/all-contributors/commit-type.json: Unknown format 'uri' at /contributors/0/avatar_url`
  - cases: test/all-contributors/commit-type.json (rejected), test/all-contributors/complete.json (rejected), test/all-contributors/custom-contribution-type.json (rejected)
- `schemastore/appsscript.json::JSON schema for Google Apps Script manifest files (7)` — `test/appsscript/appsscript.json: Unknown format 'uri' at /addOns/common/logoUrl`
  - cases: test/appsscript/appsscript.json (rejected)
- `schemastore/artifacthub-repo.json::An Artifact Hub config file (7)` — `test/artifacthub-repo/full.json: Unknown format 'email' at /owners/0/email`
  - cases: test/artifacthub-repo/full.json (rejected), test/artifacthub-repo/owners.json (rejected), test/artifacthub-repo/repositoryID.json (rejected)
- `schemastore/azure-iot-edge-deployment-2.0.json::JSON schema for Azure IoT Edge Deployment version 2.0 (7)` — `test/azure-iot-edge-deployment-2.0/deployment.json: Unexpected property at /modulesContent/$edgeAgent/properties.desired/systemModules/edgeAgent/settings/create…`
  - cases: test/azure-iot-edge-deployment-2.0/deployment.json (rejected)
- `schemastore/azure-iot-edgeagent-deployment-1.1.json::JSON schema for Azure IoT EdgeAgent Deployment version 1.1 (7)` — `test/azure-iot-edgeagent-deployment-1.1/deployment.json: Unexpected property at /$edgeAgent/properties.desired/systemModules/edgeAgent/settings/createOptions`
  - cases: test/azure-iot-edgeagent-deployment-1.1/deployment.json (rejected)
- `schemastore/band-manifest.json::JSON schema for Microsoft Band manifests (7)` — `test/band-manifest/getting-started.json: Unknown format 'email' at /contactEmail`
  - cases: test/band-manifest/getting-started.json (rejected), test/band-manifest/stockticker.json (rejected)
- `schemastore/bower.json::JSON schema for Bower configuration files (7)` — `test/bower/bower-test.json: Unknown format 'uri' at /homepage`
  - cases: test/bower/bower-test.json (rejected), test/bower/bower-test3.json (rejected)
- `schemastore/bxci.schema-1.0.1.json::bxci.schema-1.0.1 (7)` — `test/bxci.schema-1.0.1/bxci-no-config.yml: Unknown format 'uri' at /output/docker/publish/registry`
  - cases: test/bxci.schema-1.0.1/bxci-no-config.yml (rejected), test/bxci.schema-1.0.1/bxci-no-jenkins.yml (rejected)
- `schemastore/bxci.schema-1.0.json::bxci.schema-1.0 (7)` — `test/bxci.schema-1.0/bxci.yml: Unknown format 'uri' at /output/docker/publish/registry`
  - cases: test/bxci.schema-1.0/bxci.yml (rejected)
- `schemastore/bxci.schema-2.0.0.json::bxci.schema-2.0.0 (7)` — `test/bxci.schema-2.0.0/bxci.yml: Unknown format 'uri' at /output/docker/publish/0/registry`
  - cases: test/bxci.schema-2.0.0/bxci.yml (rejected)
- `schemastore/chart-lock.json::Helm Chart.lock (7)` — `test/chart-lock/chart.lock.json: Unknown format 'uri' at /dependencies/0/repository`
  - cases: test/chart-lock/chart.lock.json (rejected)
- `schemastore/debugsettings.json::JSON schema for the ASP.NET DebugSettings.json files. (7)` — `test/debugsettings/commandName.json: Unknown format 'uri' at /profiles/0/launchUrl`
  - cases: test/debugsettings/commandName.json (rejected), test/debugsettings/executablePath.json (rejected), test/debugsettings/none.json (rejected)
- `schemastore/dotnet-releases-index.json::JSON schema for .NET product collection manifests (7)` — `test/dotnet-releases-index/latest.json: Unknown format 'uri' at /releases-index/0/releases.json`
  - cases: test/dotnet-releases-index/latest.json (rejected)
- `schemastore/dtool-dataset-metadata-1.0.json::DToolDataset (7)` — `test/dtool-dataset-metadata-1.0/dtool-dataset-metadata-1.0.json: Unknown format 'uuid' at /uuid`
  - cases: test/dtool-dataset-metadata-1.0/dtool-dataset-metadata-1.0.json (rejected)
- `schemastore/elm.json::elm (7)` — `test/elm/elm.json: Expected union value at <root>`
  - cases: test/elm/elm.json (rejected)
- `schemastore/emmet.json::Emmet Snippets (7)` — `test/emmet/emmet.json: Unexpected property at /css`
  - cases: test/emmet/emmet.json (rejected)
- `schemastore/evidence-bundle.json::EvidenceBundle (2020-12)` — `test/evidence-bundle/sample-bundle.json: Unknown format 'date-time' at /control_evaluations/0/evaluated_at`
  - cases: test/evidence-bundle/sample-bundle.json (rejected)
- `schemastore/feed-1.json::JSON schema for the JSON Feed format (7)` — `test/feed-1/microblog.json: Unknown format 'uri' at /author/avatar`
  - cases: test/feed-1/microblog.json (rejected), test/feed-1/podcast.json (rejected), test/feed-1/simple.json (rejected)
- … and 21 more

#### 🙈 `false_accept` (30)

30 distinct first-line errors; most common:

- **1×** `accepted 'negative_test/algovoi-compliance-receipt-v1/float-timestamp.json' though valid: false`
- **1×** `accepted 'negative_test/allstar-scorecard/invalid-sarif-type.yaml' though valid: false`
- **1×** `accepted 'negative_test/attw/incompatible-source.json' though valid: false`
- **1×** `accepted 'negative_test/browser.i18n/key_cannot_start_with_two_at.json' though valid: false`
- **1×** `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`

Per group:

- `schemastore/algovoi-compliance-receipt-v1.json::AlgoVoi Compliance Receipt v1 (7)` — `accepted 'negative_test/algovoi-compliance-receipt-v1/float-timestamp.json' though valid: false`
  - cases: negative_test/algovoi-compliance-receipt-v1/float-timestamp.json (accepted)
- `schemastore/allstar-scorecard.json::Allstar Scorecard policy configuration (7)` — `accepted 'negative_test/allstar-scorecard/invalid-sarif-type.yaml' though valid: false`
  - cases: negative_test/allstar-scorecard/invalid-sarif-type.yaml (accepted)
- `schemastore/attw.json::attw configuration (7)` — `accepted 'negative_test/attw/incompatible-source.json' though valid: false`
  - cases: negative_test/attw/incompatible-source.json (accepted)
- `schemastore/browser.i18n.json::browser.i18n messages.json translation file (7)` — `accepted 'negative_test/browser.i18n/key_cannot_start_with_two_at.json' though valid: false`
  - cases: negative_test/browser.i18n/key_cannot_start_with_two_at.json (accepted)
- `schemastore/buf.gen.json::buf.gen.yaml (7)` — `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml (accepted), negative_test/buf.gen/buf.gen.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.json::buf.yaml (7)` — `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf/buf.unknown-top-level-key.yaml (accepted), negative_test/buf/buf.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/cargo-config.json::cargo configuration (7)` — `accepted 'negative_test/cargo-config/conflicting-source.toml' though valid: false`
  - cases: negative_test/cargo-config/conflicting-source.toml (accepted), negative_test/cargo-config/jobs-type.toml (accepted)
- `schemastore/chrome-extension-locales-messages.json::chrome-extension-locales-messages (7)` — `accepted 'negative_test/chrome-extension-locales-messages/invalid-message-key.json' though valid: false`
  - cases: negative_test/chrome-extension-locales-messages/invalid-message-key.json (accepted)
- `schemastore/cloud-run-v1.json::Cloud Run Admin API (7)` — `accepted 'negative_test/cloud-run-v1/incorrect-name.yaml' though valid: false`
  - cases: negative_test/cloud-run-v1/incorrect-name.yaml (accepted), negative_test/cloud-run-v1/incorrect-port.yaml (accepted)
- `schemastore/cloudbuild.json::Google Cloud Build build config file (7)` — `accepted 'negative_test/cloudbuild/go-modules-missing-project-id.yaml' though valid: false`
  - cases: negative_test/cloudbuild/go-modules-missing-project-id.yaml (accepted)
- `schemastore/codecov.json::JSON schema for Codecov configuration files (7)` — `accepted 'negative_test/codecov/missing-default.json' though valid: false`
  - cases: negative_test/codecov/missing-default.json (accepted)
- `schemastore/contextive-glossary.json::contextive-glossary (7)` — `accepted 'negative_test/contextive-glossary/empty-imports.yml' though valid: false`
  - cases: negative_test/contextive-glossary/empty-imports.yml (accepted), negative_test/contextive-glossary/missing-context-and-imports.yml (accepted), negative_test/contextive-glossary/missing-context-terms.yml (accepted), negative_test/contextive-glossary/missing-term-name.yml (accepted)
- `schemastore/crucible-code-schema.json::crucible configuration (7)` — `accepted 'negative_test/crucible-code-schema/an-agent-with-no-executable.json' though valid: false`
  - cases: negative_test/crucible-code-schema/an-agent-with-no-executable.json (accepted), negative_test/crucible-code-schema/an-mcp-server-with-no-command.json (accepted), negative_test/crucible-code-schema/not-a-catalog-key.json (accepted), negative_test/crucible-code-schema/not-a-cloud-project.json (accepted), negative_test/crucible-code-schema/not-a-rung.json (accepted), negative_test/crucible-code-schema/not-a-scroll-speed.json (accepted), … and 10 more
- `schemastore/drupal-info.json::JSON schema for Drupal extension info file (7)` — `accepted 'negative_test/drupal-info/theme-info-wrong-library-name.yml' though valid: false`
  - cases: negative_test/drupal-info/theme-info-wrong-library-name.yml (accepted)
- `schemastore/enonic-xp-site-8.0.0-B4.json::enonic-xp-site-8.0.0-B4 (2020-12)` — `accepted 'negative_test/enonic-xp-site-8.0.0-B4/invalid-site-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-site-8.0.0-B4/invalid-site-descriptor.yaml (accepted)
- `schemastore/enonic-xp-site-8.0.0-B5.json::enonic-xp-site-8.0.0-B5 (2020-12)` — `accepted 'negative_test/enonic-xp-site-8.0.0-B5/invalid-site-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-site-8.0.0-B5/invalid-site-descriptor.yaml (accepted)
- `schemastore/enonic-xp-site-8.0.0.json::enonic-xp-site-8.0.0 (2020-12)` — `accepted 'negative_test/enonic-xp-site-8.0.0/invalid-site-descriptor.yaml' though valid: false`
  - cases: negative_test/enonic-xp-site-8.0.0/invalid-site-descriptor.yaml (accepted)
- `schemastore/github-issue-forms.json::GitHub issue forms config file schema (7)` — `accepted 'negative_test/github-issue-forms/check_additionalProperties_at_attribute.json' though valid: false`
  - cases: negative_test/github-issue-forms/check_additionalProperties_at_attribute.json (accepted), negative_test/github-issue-forms/check_additionalProperties_at_body.json (accepted), negative_test/github-issue-forms/wrong_render_name.yml (accepted)
- `schemastore/jsontron-0.2.json::Jsontron 0.2 (2020-12)` — `accepted 'negative_test/jsontron-0.2/let-invalid-identifier.json' though valid: false`
  - cases: negative_test/jsontron-0.2/let-invalid-identifier.json (accepted), negative_test/jsontron-0.2/let-reserved-root.json (accepted), negative_test/jsontron-0.2/rule-missing-asserts.json (accepted)
- `schemastore/luaurc.json::luaurc (7)` — `accepted 'negative_test/luaurc/invalid-alias.json' though valid: false`
  - cases: negative_test/luaurc/invalid-alias.json (accepted), negative_test/luaurc/invalid-alias1.json (accepted), negative_test/luaurc/invalid-alias2.json (accepted)
- `schemastore/mikrotik-mcp.json::MikroTik MCP configuration (7)` — `accepted 'negative_test/mikrotik-mcp/invalid-address.json' though valid: false`
  - cases: negative_test/mikrotik-mcp/invalid-address.json (accepted), negative_test/mikrotik-mcp/invalid-approval-risk.json (accepted), negative_test/mikrotik-mcp/invalid-boolean.json (accepted), negative_test/mikrotik-mcp/invalid-credential-reference.json (accepted), negative_test/mikrotik-mcp/invalid-devices.json (accepted), negative_test/mikrotik-mcp/invalid-digest-hour.json (accepted), … and 6 more
- `schemastore/openhab-5.1.json::openHAB 5.1 (2020-12)` — `accepted 'negative_test/openhab-5.1/002_dimension_invalid_item.yml' though valid: false`
  - cases: negative_test/openhab-5.1/002_dimension_invalid_item.yml (accepted), negative_test/openhab-5.1/003_dimension_invalid_group.yml (accepted), negative_test/openhab-5.1/004_thing_channel_dimension.yml (accepted), negative_test/openhab-5.1/005_thing_channel_type_invalid1.yml (accepted), negative_test/openhab-5.1/006_thing_channel_type_invalid2.yml (accepted), negative_test/openhab-5.1/007_thing_channel_type_invalid3.yml (accepted)
- `schemastore/prettierrc.json::Schema for .prettierrc (7)` — `accepted 'negative_test/prettierrc/.prettierrc.yaml' though valid: false`
  - cases: negative_test/prettierrc/.prettierrc.yaml (accepted)
- `schemastore/pull-request-labeler-5.json::Pull Request Labeler (7)` — `accepted 'negative_test/pull-request-labeler-5/bad-changed-files.yml' though valid: false`
  - cases: negative_test/pull-request-labeler-5/bad-changed-files.yml (accepted), negative_test/pull-request-labeler-5/bad-toplevel.yml (accepted), negative_test/pull-request-labeler-5/bad-type.yml (accepted)
- `schemastore/pull-request-labeler.json::Pull Request Labeler (7)` — `accepted 'negative_test/pull-request-labeler/unknown-title-rule.yml' though valid: false`
  - cases: negative_test/pull-request-labeler/unknown-title-rule.yml (accepted)
- `schemastore/ttheme-marketplace.json::ttheme marketplace (7)` — `accepted 'negative_test/ttheme-marketplace/built-in-without-fallback.toml' though valid: false`
  - cases: negative_test/ttheme-marketplace/built-in-without-fallback.toml (accepted), negative_test/ttheme-marketplace/no-owner.toml (accepted), negative_test/ttheme-marketplace/rename-from-a-non-slug.toml (accepted)
- `schemastore/vhwdebugger-binding-schema.json::Vector CANoe Hardware Debugger Binding Configuration Schema (7)` — `accepted 'negative_test/vhwdebugger-binding-schema/empty.vhwdebugger-binding.yaml' though valid: false`
  - cases: negative_test/vhwdebugger-binding-schema/empty.vhwdebugger-binding.yaml (accepted), negative_test/vhwdebugger-binding-schema/float_version.vhwdebugger-binding.yaml (accepted), negative_test/vhwdebugger-binding-schema/gdb_empty_client_path.vhwdebugger-binding.yaml (accepted), negative_test/vhwdebugger-binding-schema/gdb_empty_symbol_path.vhwdebugger-binding.yaml (accepted), negative_test/vhwdebugger-binding-schema/gdb_feature_unavailable.vhwdebugger-binding.yaml (accepted), negative_test/vhwdebugger-binding-schema/gdb_invalid_run.vhwdebugger-binding.yaml (accepted), … and 31 more
- `schemastore/webjob-publish-settings.json::JSON schema for Azure Webjobs configuration files (7)` — `accepted 'negative_test/webjob-publish-settings/scheduled-missing-fields.json' though valid: false`
  - cases: negative_test/webjob-publish-settings/scheduled-missing-fields.json (accepted)
- `schemastore/winutil-applications.json::applications (7)` — `accepted 'negative_test/winutil-applications/invalid-properties.json' though valid: false`
  - cases: negative_test/winutil-applications/invalid-properties.json (accepted)
- `schemastore/winutil-presets.json::presets (7)` — `accepted 'negative_test/winutil-presets/invalid-items.json' though valid: false`
  - cases: negative_test/winutil-presets/invalid-items.json (accepted)

