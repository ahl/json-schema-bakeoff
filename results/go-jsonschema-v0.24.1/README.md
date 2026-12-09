# go-jsonschema v0.24.1

Go structs from JSON Schema, plus hand-written `UnmarshalJSON` methods that
re-check the schema's keywords while decoding. Its design center is a config
file with a known shape: a root that declares `type: object` becomes a tagged
struct, and `required`, `enum`, lengths, patterns and bounds are enforced in
the unmarshaller rather than left to the type system. The flip side is that a
root with no `type` keyword produces no root type at all, and the combinators
collapse into a merged type or `interface{}`.

_generated 2026-12-09T07:12:15Z_

**14 of 540 standard groups pass (2.6%)**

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
| 14 | 38 | 2 | 2 | 0 | 356 | 128 | 0 | 540 | 2.6% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 131 | 197 | 66.5% | 1664 | 7.9% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| additionalProperties.json | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 9 | 🦀🦀🦀🦀🦀🦀🦀🦀🦀 |
| allOf.json | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 12 | 🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀 |
| anchor-legacy.json | 0 | 0 | 0 | 0 | 0 | 14 | 0 | 0 | 14 | 🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀 |
| anchor.json | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 9 | 🦀🦀🦀🦀🦀🦀🦀🦀🦀 |
| anyOf.json | 0 | 1 | 0 | 0 | 0 | 7 | 0 | 0 | 8 | 🦀🙈🦀🦀🦀🦀🦀🦀 |
| boolean_schema.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| const.json | 0 | 0 | 0 | 0 | 0 | 17 | 0 | 0 | 17 | 🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀 |
| contains.json | 0 | 0 | 0 | 0 | 0 | 1 | 20 | 0 | 21 | ❌❌❌❌🦀❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| content.json | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 4 | ❌❌❌❌ |
| default.json | 0 | 0 | 1 | 0 | 0 | 2 | 0 | 0 | 3 | 🦀🦀🚧 |
| dependentRequired.json | 0 | 0 | 0 | 0 | 0 | 4 | 4 | 0 | 8 | 🦀❌🦀❌🦀❌🦀❌ |
| dependentSchemas.json | 0 | 0 | 0 | 0 | 0 | 5 | 3 | 0 | 8 | 🦀❌🦀❌🦀❌🦀🦀 |
| dynamicRef.json | 0 | 2 | 0 | 0 | 0 | 12 | 7 | 0 | 21 | 🙈🦀❌🦀❌🦀🦀🦀🦀🦀❌🦀🙈❌🦀🦀🦀❌❌❌🦀 |
| enum.json | 1 | 0 | 0 | 0 | 0 | 16 | 0 | 0 | 17 | 🦀🦀🦀✅🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀 |
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-date.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-duration.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-email.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-hostname.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-idn-email.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-idn-hostname.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-ipv4.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-ipv6.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-iri-reference.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-iri.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-regex.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-relative-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-unknown.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-uri-reference.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-uri-template.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-uri.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-uuid.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| id-legacy.json | 0 | 0 | 0 | 0 | 0 | 35 | 5 | 0 | 40 | 🦀❌❌❌❌🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀❌🦀🦀🦀🦀🦀🦀 |
| id.json | 0 | 0 | 0 | 0 | 0 | 21 | 4 | 0 | 25 | 🦀❌❌🦀🦀🦀🦀🦀❌🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀❌🦀🦀🦀🦀 |
| if-then-else.json | 0 | 0 | 0 | 0 | 0 | 1 | 11 | 0 | 12 | ❌❌❌❌❌❌🦀❌❌❌❌❌ |
| infinite-loop-detection-legacy.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| infinite-loop-detection.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| items.json | 1 | 1 | 0 | 0 | 0 | 12 | 14 | 0 | 28 | 🦀❌❌🦀🦀❌❌🙈❌❌✅🦀❌❌🦀🦀🦀❌🦀❌❌🦀❌🦀❌🦀❌🦀 |
| maxItems.json | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 2 | 🦀❌ |
| maxLength.json | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 2 | 🦀❌ |
| maxProperties.json | 0 | 0 | 0 | 0 | 0 | 2 | 1 | 0 | 3 | 🦀❌🦀 |
| maximum.json | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 🦀🦀🦀🦀🦀 |
| minItems.json | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 2 | 🦀❌ |
| minLength.json | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 2 | 🦀❌ |
| minProperties.json | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 2 | 🦀❌ |
| minimum.json | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 🦀🦀🦀🦀🦀 |
| multipleOf.json | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 🦀🦀🦀🦀🦀🦀 |
| not.json | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 9 | 🦀🦀🦀🦀🦀🦀🦀🦀🦀 |
| oneOf.json | 0 | 2 | 0 | 0 | 0 | 9 | 0 | 0 | 11 | 🦀🙈🦀🦀🦀🦀🦀🦀🙈🦀🦀 |
| pattern.json | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 4 | 🦀🦀✅✅ |
| patternProperties.json | 0 | 1 | 0 | 0 | 0 | 5 | 0 | 0 | 6 | 🦀🦀🦀🦀🦀🙈 |
| properties.json | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 🦀🦀🦀🦀🦀🦀 |
| propertyNames.json | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 6 | ❌❌❌❌❌❌ |
| recursiveRef.json | 0 | 0 | 0 | 0 | 0 | 7 | 3 | 0 | 10 | 🦀🦀🦀🦀🦀🦀🦀❌❌❌ |
| ref-legacy.json | 0 | 1 | 0 | 0 | 0 | 12 | 1 | 0 | 14 | ❌🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🙈🦀 |
| ref.json | 0 | 1 | 0 | 0 | 0 | 21 | 1 | 0 | 23 | 🦀🦀❌🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🙈🦀 |
| required.json | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 🦀🦀🦀🦀🦀 |
| type.json | 1 | 8 | 1 | 2 | 0 | 0 | 0 | 0 | 12 | 🙈🚧🙈🙈🙈🙈🙈🙈✅🤪🤪🙈 |
| unevaluatedItems.json | 0 | 0 | 0 | 0 | 0 | 19 | 28 | 0 | 47 | ❌❌❌🦀❌❌🦀❌🦀🦀🦀❌🦀🦀🦀❌🦀❌🦀❌🦀❌🦀❌❌❌🦀🦀❌🦀❌🦀❌🦀❌🦀❌❌🦀❌❌❌❌❌❌❌❌ |
| unevaluatedProperties.json | 7 | 21 | 0 | 0 | 0 | 12 | 5 | 0 | 45 | ✅🙈🙈🙈🙈✅✅🙈🙈✅✅🙈🙈🙈🙈🙈🙈🙈🙈🦀🦀🦀🦀🦀🦀✅✅🙈🙈🙈🙈🙈🙈🙈❌🦀🦀❌❌❌❌🦀🦀🦀🦀 |
| uniqueItems.json | 0 | 0 | 0 | 0 | 0 | 6 | 4 | 0 | 10 | 🦀🦀🦀❌🦀❌🦀❌🦀❌ |
| vocabulary.json | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 4 | 🦀✅🦀✅ |
| **Total** | **14** | **38** | **2** | **2** | **0** | **356** | **128** | **0** | **540** |  |

### Failures

#### ❌ `generation_error` (128)

13 distinct first-line errors; most common:

- **74×** `schema has no root`
- **39×** `error parsing from file <schema>: cannot load schema`
- **3×** `could not follow $ref "folderInteger.json" to file "folderInteger.json": cannot load schema`
- **2×** `cannot add struct field: could not generate type with scope 'ExtendedBar': could not follow $ref "bar" to file "bar": cannot load schema`
- **2×** `cannot add struct field: could not generate type with scope 'RootList': definition does not exist in schema: "baz/definitions/bar" (from ref "#/definitions/baz/…`

Per group:

- `boolean_schema.json::boolean schema 'true' (2020-12)` — `error parsing from file <schema>: cannot load schema`
- `boolean_schema.json::boolean schema 'false' (2020-12)` — `error parsing from file <schema>: cannot load schema`
- `contains.json::contains keyword validation (2020-12)` — `schema has no root`
- `contains.json::contains keyword with const keyword (2020-12)` — `schema has no root`
- `contains.json::contains keyword with boolean schema true (2020-12)` — `schema has no root`
- `contains.json::contains keyword with boolean schema false (2020-12)` — `schema has no root`
- `contains.json::contains with false if subschema (2020-12)` — `schema has no root`
- `contains.json::contains with null instance elements (2020-12)` — `schema has no root`
- `contains.json::minContains without contains is ignored (2020-12)` — `schema has no root`
- `contains.json::minContains=1 with contains (2020-12)` — `schema has no root`
- `contains.json::minContains=2 with contains (2020-12)` — `schema has no root`
- `contains.json::minContains=2 with contains with a decimal value (2020-12)` — `schema has no root`
- `contains.json::maxContains = minContains (2020-12)` — `schema has no root`
- `contains.json::maxContains < minContains (2020-12)` — `schema has no root`
- `contains.json::minContains = 0 (2020-12)` — `schema has no root`
- `contains.json::minContains = 0 with no maxContains (2019-09)` — `schema has no root`
- `contains.json::minContains = 0 with maxContains (2020-12)` — `schema has no root`
- `contains.json::maxContains without contains is ignored (2020-12)` — `schema has no root`
- `contains.json::maxContains with contains (2020-12)` — `schema has no root`
- `contains.json::maxContains with contains, value with a decimal (2020-12)` — `schema has no root`
- `contains.json::minContains < maxContains (2020-12)` — `schema has no root`
- `contains.json::maxContains = 0 with minContains = 0 (2020-12)` — `schema has no root`
- `content.json::validation of string-encoded content based on media type (2020-12)` — `schema has no root`
- `content.json::validation of binary string-encoding (2020-12)` — `schema has no root`
- `content.json::validation of binary-encoded media type documents (2020-12)` — `schema has no root`
- `content.json::validation of binary-encoded media type documents with schema (2020-12)` — `schema has no root`
- `dependentRequired.json::single dependency (dependencies) (7)` — `schema has no root`
- `dependentRequired.json::empty dependents (dependencies) (7)` — `schema has no root`
- `dependentRequired.json::multiple dependents required (dependencies) (7)` — `schema has no root`
- `dependentRequired.json::dependencies with escaped characters (dependencies) (7)` — `schema has no root`
- `dependentSchemas.json::single dependency (dependencies) (7)` — `schema has no root`
- `dependentSchemas.json::boolean subschemas (dependencies) (7)` — `schema has no root`
- `dependentSchemas.json::dependents with escaped characters (dependencies) (7)` — `schema has no root`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (2020) (2020-12)` — `could not follow $ref "list" to file "list": cannot load schema`
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (2020) (2020-12)` — `schema has no root`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (2020) (2020-12)` — `could not follow $ref "item" to file "item": cannot load schema`
- `dynamicRef.json::A $ref to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (2020-12)` — `cannot generate referenced type: value must point to definition within file: '#items'`
- `dynamicRef.json::A $dynamicRef that initially resolves to a schema with a matching $dynamicAnchor resolves to the first $dynamicAnchor in the dynamic scope (2020-12)` — `cannot add struct field: could not generate type with scope 'ExtendedBar': could not follow $ref "bar" to file "bar": cannot load schema`
- `dynamicRef.json::A $dynamicRef that initially resolves to a schema without a matching $dynamicAnchor behaves like a normal $ref to $anchor (2020-12)` — `cannot add struct field: could not generate type with scope 'ExtendedBar': could not follow $ref "bar" to file "bar": cannot load schema`
- `dynamicRef.json::multiple dynamic paths to the $dynamicRef keyword (2020) (2020-12)` — `schema has no root`
- `id-legacy.json::base URI change - change folder (7)` — `could not follow $ref "folderInteger.json" to file "folderInteger.json": cannot load schema`
- `id-legacy.json::base URI change - change folder (id) (4)` — `could not follow $ref "folderInteger.json" to file "folderInteger.json": cannot load schema`
- `id-legacy.json::base URI change - change folder in subschema (7)` — `cannot add struct field: could not generate type with scope 'RootList': definition does not exist in schema: "baz/definitions/bar" (from ref "#/definitions/baz/…`
- `id-legacy.json::base URI change - change folder in subschema (id) (4)` — `cannot add struct field: could not generate type with scope 'RootList': definition does not exist in schema: "baz/definitions/bar" (from ref "#/definitions/baz/…`
- `id-legacy.json::URN ref with nested pointer ref (id) (4)` — `cannot add struct field: could not generate type with scope 'FooBar': definition does not exist in schema: "bar" (from ref "#/definitions/bar")`
- `id.json::base URI change - change folder (2020-12)` — `could not follow $ref "folderInteger.json" to file "folderInteger.json": cannot load schema`
- `id.json::base URI change - change folder in subschema (2020-12)` — `cannot add struct field: could not generate type with scope 'RootList': could not follow $ref "baseUriChangeFolderInSubschema/#/$defs/bar" to file "baseUriChang…`
- `id.json::order of evaluation: $id and $ref on nested schema (2020-12)` — `could not follow $ref "./bar.json" to file "./bar.json": cannot load schema`
- `id.json::URN ref with nested pointer ref (2020-12)` — `definition does not exist in schema: "bar" (from ref "#/$defs/bar")`
- `if-then-else.json::ignore if without then or else (2020-12)` — `schema has no root`
- … and 78 more

#### 🦀 `compile_fail` (356)

335 distinct first-line errors; most common:

- **2×** `g_0a70441cdda6c460/g_0a70441cdda6c460.go:9:8: undefined: Root`
- **2×** `g_0af2878ecdd01217/g_0af2878ecdd01217.go:9:8: undefined: Root`
- **2×** `g_0bed1ad10d1984ae/g_0bed1ad10d1984ae.go:9:8: undefined: Root`
- **2×** `g_1c10cd3ae3e713e5/g_1c10cd3ae3e713e5.go:11:8: undefined: Root`
- **2×** `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`

Per group:

- `additionalProperties.json::additionalProperties being false does not allow other properties (2020-12)` — `g_c5735ec66ee06485/g_c5735ec66ee06485.go:9:8: undefined: Root`
- `additionalProperties.json::non-ASCII pattern with additionalProperties (2020-12)` — `g_1e597764768f0a93/g_1e597764768f0a93.go:9:8: undefined: Root`
- `additionalProperties.json::additionalProperties with schema (2020-12)` — `g_cafa094c406951dc/g_cafa094c406951dc.go:9:8: undefined: Root`
- `additionalProperties.json::additionalProperties can exist by itself (2020-12)` — `g_077d92850537efc9/g_077d92850537efc9.go:9:8: undefined: Root`
- `additionalProperties.json::additionalProperties are allowed by default (2020-12)` — `g_7b59774687a919db/g_7b59774687a919db.go:9:8: undefined: Root`
- `additionalProperties.json::additionalProperties does not look in applicators (2020-12)` — `g_ddb75c735f7c4b1a/g_ddb75c735f7c4b1a.go:9:8: undefined: Root`
- `additionalProperties.json::additionalProperties with null valued instance properties (2020-12)` — `g_5e530a6ed87d7426/g_5e530a6ed87d7426.go:9:8: undefined: Root`
- `additionalProperties.json::additionalProperties with propertyNames (2020-12)` — `g_ba5c324f80636c8a/g_ba5c324f80636c8a.go:9:8: undefined: Root`
- `additionalProperties.json::dependentSchemas with additionalProperties (2020-12)` — `g_cab8c37f83bef044/g_cab8c37f83bef044.go:9:8: undefined: Root`
- `allOf.json::allOf (2020-12)` — `g_e71e4d78180d36dd/g_e71e4d78180d36dd.go:9:8: undefined: Root`
- `allOf.json::allOf with base schema (2020-12)` — `g_f192e579f6973902/g_f192e579f6973902.go:9:8: undefined: Root`
- `allOf.json::allOf simple types (2020-12)` — `g_0e7058a7b9e9f3be/g_0e7058a7b9e9f3be.go:9:8: undefined: Root`
- `allOf.json::allOf with boolean schemas, all true (2020-12)` — `g_af0f90eb0721f351/g_af0f90eb0721f351.go:9:8: undefined: Root`
- `allOf.json::allOf with boolean schemas, some false (2020-12)` — `g_ff3db7dbaae62c5f/g_ff3db7dbaae62c5f.go:9:8: undefined: Root`
- `allOf.json::allOf with boolean schemas, all false (2020-12)` — `g_7caaeb6b1a5582e9/g_7caaeb6b1a5582e9.go:9:8: undefined: Root`
- `allOf.json::allOf with one empty schema (2020-12)` — `g_3a559a5b72af5ac0/g_3a559a5b72af5ac0.go:9:8: undefined: Root`
- `allOf.json::allOf with two empty schemas (2020-12)` — `g_f3f699a80cb69ebc/g_f3f699a80cb69ebc.go:9:8: undefined: Root`
- `allOf.json::allOf with the first empty schema (2020-12)` — `g_7f4915c0478e96f9/g_7f4915c0478e96f9.go:9:8: undefined: Root`
- `allOf.json::allOf with the last empty schema (2020-12)` — `g_aebfda358f575c9d/g_aebfda358f575c9d.go:9:8: undefined: Root`
- `allOf.json::nested allOf, to check validation semantics (2020-12)` — `g_c881a006028cbeaf/g_c881a006028cbeaf.go:9:8: undefined: Root`
- `allOf.json::allOf combined with anyOf, oneOf (2020-12)` — `g_db999cafabfbd80f/g_db999cafabfbd80f.go:9:8: undefined: Root`
- `anchor-legacy.json::Location-independent identifier (7)` — `g_09fe2c8c486b950a/g_09fe2c8c486b950a.go:11:8: undefined: Root`
- `anchor-legacy.json::Location-independent identifier (id) (4)` — `g_ff7ef39c75d69f03/g_ff7ef39c75d69f03.go:11:8: undefined: Root`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (7)` — `g_d21b5c151461641d/g_d21b5c151461641d.go:11:8: undefined: Root`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (id) (4)` — `g_c0407cd72e2aaf96/g_c0407cd72e2aaf96.go:11:8: undefined: Root`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (7)` — `g_967599391e2d4fd5/g_967599391e2d4fd5.go:11:8: undefined: Root`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (id) (4)` — `g_7058b7e625cfb223/g_7058b7e625cfb223.go:11:8: undefined: Root`
- `anchor-legacy.json::URN base URI with URN and anchor ref (7)` — `g_f4069ff1f1b77e00/g_f4069ff1f1b77e00.go:11:8: undefined: Root`
- `anchor-legacy.json::URN base URI with URN and anchor ref (id) (4)` — `g_7746a57eab417e9d/g_7746a57eab417e9d.go:11:8: undefined: Root`
- `anchor-legacy.json::anchor within remote ref (7)` — `g_efb550b24c725af2/g_efb550b24c725af2.go:9:8: undefined: Root`
- `anchor-legacy.json::anchor within remote ref (id) (4)` — `g_a95573f8d0e55ccb/g_a95573f8d0e55ccb.go:9:8: undefined: Root`
- `anchor-legacy.json::Location-independent identifier in remote ref (7)` — `g_f73731d033c94837/g_f73731d033c94837.go:9:8: undefined: Root`
- `anchor-legacy.json::Location-independent identifier in remote ref (id) (4)` — `g_75f21fe3eee5ecac/g_75f21fe3eee5ecac.go:9:8: undefined: Root`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (7)` — `g_cf882989e3c68b4e/g_cf882989e3c68b4e.go:9:8: undefined: Root`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (id) (4)` — `g_cbd27f1e5ae1b9f3/g_cbd27f1e5ae1b9f3.go:9:8: undefined: Root`
- `anchor.json::Location-independent identifier (2020-12)` — `g_246e7a90d3c082e1/g_246e7a90d3c082e1.go:11:8: undefined: Root`
- `anchor.json::Location-independent identifier with absolute URI (2020-12)` — `g_0ed2dd949d3aa806/g_0ed2dd949d3aa806.go:11:8: undefined: Root`
- `anchor.json::Location-independent identifier with base URI change in subschema (2020-12)` — `g_322d163e6f7fc139/g_322d163e6f7fc139.go:11:8: undefined: Root`
- `anchor.json::same $anchor with different base uri (2020-12)` — `g_59c195833d9e63cd/g_59c195833d9e63cd.go:11:8: undefined: Root`
- `anchor.json::Reference an anchor with a non-relative URI (2020-12)` — `g_66b4079e630b727d/g_66b4079e630b727d.go:11:8: undefined: Root`
- `anchor.json::URN base URI with URN and anchor ref (2020-12)` — `g_3e5bd15b44b6f4ec/g_3e5bd15b44b6f4ec.go:11:8: undefined: Root`
- `anchor.json::anchor within remote ref (2020-12)` — `g_c43e5a78a9143458/g_c43e5a78a9143458.go:9:8: undefined: Root`
- `anchor.json::Location-independent identifier in remote ref (2020-12)` — `g_a97e74e4d6831149/g_a97e74e4d6831149.go:9:8: undefined: Root`
- `anchor.json::$ref to $ref finds detached $anchor (2020-12)` — `g_2d9fa248ed6e3b18/g_2d9fa248ed6e3b18.go:9:8: undefined: Root`
- `anyOf.json::anyOf (2020-12)` — `g_0d0db68fabed6b6f/g_0d0db68fabed6b6f.go:9:8: undefined: Root`
- `anyOf.json::anyOf with boolean schemas, all true (2020-12)` — `g_0a1b60215f3d45be/g_0a1b60215f3d45be.go:9:8: undefined: Root`
- `anyOf.json::anyOf with boolean schemas, some true (2020-12)` — `g_1b01dd21a320fd3f/g_1b01dd21a320fd3f.go:9:8: undefined: Root`
- `anyOf.json::anyOf with boolean schemas, all false (2020-12)` — `g_f416c92cde251fb8/g_f416c92cde251fb8.go:9:8: undefined: Root`
- `anyOf.json::anyOf complex types (2020-12)` — `g_6b8608af14790a01/g_6b8608af14790a01.go:9:8: undefined: Root`
- `anyOf.json::anyOf with one empty schema (2020-12)` — `g_1bfa5511972291db/g_1bfa5511972291db.go:9:8: undefined: Root`
- … and 306 more

#### 🤪 `mixed` (2)

- `type.json::multiple types can be specified in an array (2020-12)` — `an integer is valid: json: cannot unmarshal number into Go value of type g_5d7ec011b3ba22be.Root`
  - cases: an integer is valid (rejected), null is invalid (accepted)
- `type.json::type: array or object (2020-12)` — `array is valid: json: cannot unmarshal array into Go value of type g_4fd47997f5844cf7.Root`
  - cases: array is valid (rejected), null is invalid (accepted)

#### 🚧 `false_reject` (2)

- `default.json::the default keyword does not do anything if the property is missing (2020-12)` — `missing properties are not filled in with the default: field alpha: must be <= 3`
  - cases: missing properties are not filled in with the default (rejected)
- `type.json::integer type matches integers (6) (2020-12)` — `a float with zero fractional part is an integer: json: cannot unmarshal number 1.0 into Go value of type g_c7901d42c855e895.Root`
  - cases: a float with zero fractional part is an integer (rejected)

#### 🙈 `false_accept` (38)

24 distinct first-line errors; most common:

- **7×** `accepted 'with unevaluated properties' though valid: false`
- **3×** `accepted 'when if is true and has unevaluated properties' though valid: false`
- **2×** `accepted 'An array containing non-strings is invalid' though valid: false`
- **2×** `accepted 'base case: both properties present' though valid: false`
- **2×** `accepted 'object is invalid' though valid: false`

Per group:

- `anyOf.json::anyOf with base schema (2020-12)` — `accepted 'both anyOf invalid' though valid: false`
  - cases: both anyOf invalid (accepted)
- `dynamicRef.json::A $dynamicRef to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (2020) (2020-12)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `dynamicRef.json::A $dynamicRef to an $anchor in the same schema resource behaves like a normal $ref to an $anchor (2020-12)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)
- `items.json::items and subitems (2020-12)` — `accepted 'too many items' though valid: false`
  - cases: too many items (accepted), too many sub-items (accepted), wrong item (accepted), wrong sub-item (accepted)
- `oneOf.json::oneOf with base schema (2020-12)` — `accepted 'both oneOf valid' though valid: false`
  - cases: both oneOf valid (accepted)
- `oneOf.json::oneOf with required (2020-12)` — `accepted 'both invalid - invalid' though valid: false`
  - cases: both invalid - invalid (accepted), both valid - invalid (accepted)
- `patternProperties.json::patternProperties with Unicode property escape (2020-12)` — `accepted 'Unicode letter property name matches but value type is incorrect' though valid: false`
  - cases: Unicode letter property name matches but value type is incorrect (accepted)
- `ref-legacy.json::root ref in remote ref (7)` — `accepted 'object is invalid' though valid: false`
  - cases: object is invalid (accepted)
- `ref.json::root ref in remote ref (2020-12)` — `accepted 'object is invalid' though valid: false`
  - cases: object is invalid (accepted)
- `type.json::integer type matches integers (2020-12)` — `accepted 'null is not an integer' though valid: false`
  - cases: null is not an integer (accepted)
- `type.json::number type matches numbers (2020-12)` — `accepted 'null is not a number' though valid: false`
  - cases: null is not a number (accepted)
- `type.json::string type matches strings (2020-12)` — `accepted 'null is not a string' though valid: false`
  - cases: null is not a string (accepted)
- `type.json::object type matches objects (2020-12)` — `accepted 'null is not an object' though valid: false`
  - cases: null is not an object (accepted)
- `type.json::array type matches arrays (2020-12)` — `accepted 'null is not an array' though valid: false`
  - cases: null is not an array (accepted)
- `type.json::boolean type matches booleans (2020-12)` — `accepted 'null is not a boolean' though valid: false`
  - cases: null is not a boolean (accepted)
- `type.json::null type matches only the null object (2020-12)` — `accepted 'an integer is not null' though valid: false`
  - cases: an integer is not null (accepted), a float is not null (accepted), zero is not null (accepted), a string is not null (accepted), an empty string is not null (accepted), an object is not null (accepted), … and 3 more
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
| 10 | 7 | 6 | 0 | 0 | 58 | 17 | 0 | 98 | 10.2% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 43 | 69 | 62.3% | 1006 | 4.3% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-date.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-duration.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-email.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-hostname.json | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 🦀🦀🦀 |
| format-idn-email.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-idn-hostname.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| format-ipv4.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-ipv6.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-iri-reference.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-iri.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-regex.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-relative-json-pointer.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-uri-reference.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-uri-template.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-uri.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-uuid.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| optional/bignum.json | 2 | 0 | 1 | 0 | 0 | 11 | 0 | 0 | 14 | 🚧✅✅🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀 |
| optional/content.json | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 3 | ❌❌❌ |
| optional/cross-draft.json | 1 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈🚧✅🚧 |
| optional/dependencies-compatibility.json | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 0 | 7 | ❌❌❌❌❌❌❌ |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/ecmascript-regex.json | 6 | 6 | 3 | 0 | 0 | 5 | 0 | 0 | 20 | ✅✅🚧🚧✅✅✅✅🚧🙈🦀🦀🦀🦀🦀🙈🙈🙈🙈🙈 |
| optional/float-overflow.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| optional/format-assertion.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| optional/format-regex.json | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 🦀🦀🦀🦀🦀🦀 |
| optional/format-time.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| optional/non-bmp-regex.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| optional/non-schemas.json | 0 | 0 | 0 | 0 | 0 | 7 | 6 | 0 | 13 | ❌❌❌🦀🦀❌❌❌🦀🦀🦀🦀🦀 |
| optional/zero-terminated-floats.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| **Total** | **10** | **7** | **6** | **0** | **0** | **58** | **17** | **0** | **98** |  |

### Failures

#### ❌ `generation_error` (17)

7 distinct first-line errors; most common:

- **10×** `schema has no root`
- **2×** `enum has non-primitive value map[$id:https://localhost:1234/id/my_identifier.json type:null]`
- **1×** `could not follow $ref "item" to file "item": cannot load schema`
- **1×** `enum has non-primitive value map[$anchor:my_anchor type:null]`
- **1×** `enum has non-primitive value map[$id:#my_anchor type:null]`

Per group:

- `optional/content.json::validation of string-encoded content based on media type (7)` — `schema has no root`
- `optional/content.json::validation of binary string-encoding (7)` — `schema has no root`
- `optional/content.json::validation of binary-encoded media type documents (7)` — `schema has no root`
- `optional/dependencies-compatibility.json::single dependency (2020-12)` — `schema has no root`
- `optional/dependencies-compatibility.json::empty dependents (2020-12)` — `schema has no root`
- `optional/dependencies-compatibility.json::multiple dependents required (2020-12)` — `schema has no root`
- `optional/dependencies-compatibility.json::dependencies with escaped characters (2020-12)` — `schema has no root`
- `optional/dependencies-compatibility.json::single schema dependency (2020-12)` — `schema has no root`
- `optional/dependencies-compatibility.json::boolean subschemas (2020-12)` — `schema has no root`
- `optional/dependencies-compatibility.json::schema dependencies with escaped characters (2020-12)` — `schema has no root`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (2020) (2020-12)` — `could not follow $ref "item" to file "item": cannot load schema`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/$defs) (2020-12)` — `enum has non-primitive value map[$id:https://localhost:1234/id/my_identifier.json type:null]`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/definitions) (7)` — `enum has non-primitive value map[$id:https://localhost:1234/id/my_identifier.json type:null]`
- `optional/non-schemas.json::$id inside an enum is not a real identifier (id/definitions) (4)` — `enum has non-primitive value map[id:https://localhost:1234/my_identifier.json type:null]`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($anchor) (2020-12)` — `enum has non-primitive value map[$anchor:my_anchor type:null]`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($id) (7)` — `enum has non-primitive value map[$id:#my_anchor type:null]`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier (id) (4)` — `enum has non-primitive value map[id:#my_anchor type:null]`

#### 🦀 `compile_fail` (58)

47 distinct first-line errors; most common:

- **7×** `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`
- **2×** `g_0a70441cdda6c460/g_0a70441cdda6c460.go:9:8: undefined: Root`
- **2×** `g_6334eca8743723cb/g_6334eca8743723cb.go:9:8: undefined: Root`
- **2×** `g_e4f4208a13d9bd48/g_e4f4208a13d9bd48.go:9:8: undefined: Root`
- **2×** `g_ec3f9b746484dcc3/g_ec3f9b746484dcc3.go:21:25: cannot use plain (variable of float64 type Plain) as float64 value in argument to math.Mod`

Per group:

- `format-date-time.json::validation of date-time strings (2020-12)` — `g_0bed1ad10d1984ae/g_0bed1ad10d1984ae.go:9:8: undefined: Root`
- `format-date.json::validation of date strings (2020-12)` — `g_a706e604ade06cac/g_a706e604ade06cac.go:9:8: undefined: Root`
- `format-duration.json::validation of duration strings (2020-12)` — `g_eb650cec3fb08419/g_eb650cec3fb08419.go:9:8: undefined: Root`
- `format-email.json::validation of e-mail addresses (2020-12)` — `g_0a70441cdda6c460/g_0a70441cdda6c460.go:9:8: undefined: Root`
- `format-email.json::validation of e-mail addresses against the RFC 5321 Mailbox rule (2020-12)` — `g_0a70441cdda6c460/g_0a70441cdda6c460.go:9:8: undefined: Root`
- `format-hostname.json::validation of host names (2020-12)` — `g_f709aa440ddddac4/g_f709aa440ddddac4.go:9:8: undefined: Root`
- `format-hostname.json::validation of host names without IDNA rules (6)` — `g_875a447979f4c34a/g_875a447979f4c34a.go:9:8: undefined: Root`
- `format-hostname.json::validation of A-label (punycode) host names (2020-12)` — `g_f709aa440ddddac4/g_f709aa440ddddac4.go:9:8: undefined: Root`
- `format-idn-email.json::validation of an internationalized e-mail addresses (2020-12)` — `g_b9cf9d7278084f15/g_b9cf9d7278084f15.go:9:8: undefined: Root`
- `format-idn-hostname.json::validation of internationalized host names (2020-12)` — `g_6334eca8743723cb/g_6334eca8743723cb.go:9:8: undefined: Root`
- `format-idn-hostname.json::validation of separators in internationalized host names (2020-12)` — `g_6334eca8743723cb/g_6334eca8743723cb.go:9:8: undefined: Root`
- `format-ipv4.json::validation of IP addresses (2020-12)` — `g_af3296113624745d/g_af3296113624745d.go:9:8: undefined: Root`
- `format-ipv6.json::validation of IPv6 addresses (2020-12)` — `g_ab64fe1cee11b181/g_ab64fe1cee11b181.go:9:8: undefined: Root`
- `format-iri-reference.json::validation of IRI References (2020-12)` — `g_0af2878ecdd01217/g_0af2878ecdd01217.go:9:8: undefined: Root`
- `format-iri.json::validation of IRIs (2020-12)` — `g_fc1cac2fb059b641/g_fc1cac2fb059b641.go:9:8: undefined: Root`
- `format-json-pointer.json::validation of JSON-pointers (JSON String Representation) (2020-12)` — `g_6d59aba3c53588e3/g_6d59aba3c53588e3.go:9:8: undefined: Root`
- `format-regex.json::validation of regular expressions (2020-12)` — `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`
- `format-relative-json-pointer.json::validation of Relative JSON Pointers (RJP) (2020-12)` — `g_f25242752638c41f/g_f25242752638c41f.go:9:8: undefined: Root`
- `format-time.json::validation of time strings (2020-12)` — `g_e4f4208a13d9bd48/g_e4f4208a13d9bd48.go:9:8: undefined: Root`
- `format-uri-reference.json::validation of URI References (2020-12)` — `g_65d0a5e4edcfd875/g_65d0a5e4edcfd875.go:9:8: undefined: Root`
- `format-uri-template.json::validation of URI-Templates (2020-12)` — `g_53ba86c19daa36bc/g_53ba86c19daa36bc.go:9:8: undefined: Root`
- `format-uri.json::validation of URIs (2020-12)` — `g_9ca67e3acafe2e69/g_9ca67e3acafe2e69.go:9:8: undefined: Root`
- `format-uuid.json::uuid format (2020-12)` — `g_7b68bf652e5704c8/g_7b68bf652e5704c8.go:9:8: undefined: Root`
- `optional/bignum.json::maximum integer comparison (2020-12)` — `g_09bd9c4763974ad9/g_09bd9c4763974ad9.go:9:8: undefined: Root`
- `optional/bignum.json::float comparison with high precision (boolean) (4)` — `g_e1bf1302f53e619d/g_e1bf1302f53e619d.go:9:8: undefined: Root`
- `optional/bignum.json::float comparison with high precision (2020-12)` — `g_603b032589ae2a69/g_603b032589ae2a69.go:9:8: undefined: Root`
- `optional/bignum.json::minimum integer comparison (2020-12)` — `g_b46e983d93588436/g_b46e983d93588436.go:9:8: undefined: Root`
- `optional/bignum.json::float comparison with high precision on negative numbers (boolean) (4)` — `g_3c8a22c935dec77e/g_3c8a22c935dec77e.go:9:8: undefined: Root`
- `optional/bignum.json::float comparison with high precision on negative numbers (2020-12)` — `g_e3abdd01ed373805/g_e3abdd01ed373805.go:9:8: undefined: Root`
- `optional/bignum.json::enum comparison with high precision (2020-12)` — `g_cf3e8506f422af02/g_cf3e8506f422af02.go:9:8: undefined: Root`
- `optional/bignum.json::const comparison with high precision (2020-12)` — `g_09aefa7b9f5ce96c/g_09aefa7b9f5ce96c.go:9:8: undefined: Root`
- `optional/bignum.json::all integers are multiples of 0.5, if overflow is handled (2020-12)` — `g_ec3f9b746484dcc3/g_ec3f9b746484dcc3.go:21:25: cannot use plain (variable of float64 type Plain) as float64 value in argument to math.Mod`
- `optional/bignum.json::uniqueItems comparison with high precision (2020-12)` — `g_9eab10a3d7d2ad08/g_9eab10a3d7d2ad08.go:9:8: undefined: Root`
- `optional/bignum.json::multipleOf with integers above 2^53 (2020-12)` — `g_6608680d06556832/g_6608680d06556832.go:9:8: undefined: Root`
- `optional/ecmascript-regex.json::patterns always use unicode semantics with pattern (2020-12)` — `g_6fb40d8c9a91145b/g_6fb40d8c9a91145b.go:9:8: undefined: Root`
- `optional/ecmascript-regex.json::\w in patterns matches [A-Za-z0-9_], not unicode letters (2020-12)` — `g_18805e3dd9a5ba30/g_18805e3dd9a5ba30.go:9:8: undefined: Root`
- `optional/ecmascript-regex.json::pattern with ASCII ranges (2020-12)` — `g_b37be1be33e6b1ff/g_b37be1be33e6b1ff.go:9:8: undefined: Root`
- `optional/ecmascript-regex.json::\d in pattern matches [0-9], not unicode digits (2020-12)` — `g_7d7e1436afa47c98/g_7d7e1436afa47c98.go:9:8: undefined: Root`
- `optional/ecmascript-regex.json::pattern with non-ASCII digits (2020-12)` — `g_5a18b4fff0e5234f/g_5a18b4fff0e5234f.go:9:8: undefined: Root`
- `optional/float-overflow.json::all integers are multiples of 0.5, if overflow is handled (2020-12)` — `g_ec3f9b746484dcc3/g_ec3f9b746484dcc3.go:21:25: cannot use plain (variable of float64 type Plain) as float64 value in argument to math.Mod`
- `optional/format-assertion.json::schema that uses custom metaschema with format-assertion: false (2020-12)` — `g_739aab1f136613f1/g_739aab1f136613f1.go:9:8: undefined: Root`
- `optional/format-assertion.json::schema that uses custom metaschema with format-assertion: true (2020-12)` — `g_82c45f7b7e8f211e/g_82c45f7b7e8f211e.go:9:8: undefined: Root`
- `optional/format-regex.json::\a is not an ECMA 262 control escape (2020-12)` — `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`
- `optional/format-regex.json::Python-specific regular expression syntax is not valid ECMA 262 (2020-12)` — `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`
- `optional/format-regex.json::global inline flag groups are not valid ECMA 262 (2020-12)` — `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`
- `optional/format-regex.json::ECMA 262 named groups and backreferences are valid (2020-12)` — `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`
- `optional/format-regex.json::ECMA 262 lookbehind is valid, including variable width (2020-12)` — `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`
- `optional/format-regex.json::ECMA 262 character classes and escapes (2020-12)` — `g_1ce2e62ba49e2d6d/g_1ce2e62ba49e2d6d.go:9:8: undefined: Root`
- `optional/format-time.json::validation of time strings (2020-12)` — `g_e4f4208a13d9bd48/g_e4f4208a13d9bd48.go:9:8: undefined: Root`
- `optional/non-bmp-regex.json::Proper UTF-16 surrogate pair handling: pattern (2020-12)` — `g_17b5500880e0cbff/g_17b5500880e0cbff.go:9:8: undefined: Root`
- … and 8 more

#### 🚧 `false_reject` (6)

6 distinct first-line errors; most common:

- **1×** `Line tabulation matches: field  pattern match: must match ^\s$`
- **1×** `a bignum is an integer: json: cannot unmarshal number 12345678910111213141516171819202122232425262728293031 into Go value of type g_c7901d42c855e895.Root`
- **1×** `first item is a string is valid: json: cannot unmarshal array into Go value of type g_9b0b814a04e3e281.Root`
- **1×** `first item not a string is valid: json: cannot unmarshal array into Go value of type g_3ba614f45426e578.Root`
- **1×** `matches: field  pattern match: must match ^\cC$`

Per group:

- `optional/bignum.json::integer (2020-12)` — `a bignum is an integer: json: cannot unmarshal number 12345678910111213141516171819202122232425262728293031 into Go value of type g_c7901d42c855e895.Root`
  - cases: a bignum is an integer (rejected), a negative bignum is an integer (rejected)
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2020) (2019-09)` — `first item is a string is valid: json: cannot unmarshal array into Go value of type g_9b0b814a04e3e281.Root`
  - cases: first item is a string is valid (rejected)
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (2019) (2020-12)` — `first item not a string is valid: json: cannot unmarshal array into Go value of type g_3ba614f45426e578.Root`
  - cases: first item not a string is valid (rejected)
- `optional/ecmascript-regex.json::ECMA 262 regex escapes control codes with \c and upper letter (2020-12)` — `matches: field  pattern match: must match ^\cC$`
  - cases: matches (rejected)
- `optional/ecmascript-regex.json::ECMA 262 regex escapes control codes with \c and lower letter (2020-12)` — `matches: field  pattern match: must match ^\cc$`
  - cases: matches (rejected)
- `optional/ecmascript-regex.json::ECMA 262 \s matches whitespace (2020-12)` — `Line tabulation matches: field  pattern match: must match ^\s$`
  - cases: Line tabulation matches (rejected), latin-1 non-breaking-space matches (rejected), zero-width whitespace matches (rejected), paragraph separator matches (line terminator) (rejected), EM SPACE matches (Space_Separator) (rejected)

#### 🙈 `false_accept` (7)

5 distinct first-line errors; most common:

- **2×** `accepted 'ascii non-digits' though valid: false`
- **2×** `accepted 'literal unicode character in json string' though valid: false`
- **1×** `accepted 'Line tabulation does not match' though valid: false`
- **1×** `accepted 'missing bar is invalid' though valid: false`
- **1×** `accepted 'unicode matching is case-sensitive' though valid: false`

Per group:

- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2019) (7)` — `accepted 'missing bar is invalid' though valid: false`
  - cases: missing bar is invalid (accepted)
- `optional/ecmascript-regex.json::ECMA 262 \S matches everything but whitespace (2020-12)` — `accepted 'Line tabulation does not match' though valid: false`
  - cases: Line tabulation does not match (accepted), latin-1 non-breaking-space does not match (accepted), zero-width whitespace does not match (accepted), paragraph separator does not match (line terminator) (accepted), EM SPACE does not match (Space_Separator) (accepted)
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

## Compound

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 0.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 0 | 0 | - | 34 | 0.0% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| compound/externally-tagged-union.json | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 🦀🦀🦀🦀🦀 |
| **Total** | **0** | **0** | **0** | **0** | **0** | **5** | **0** | **0** | **5** |  |

### Failures

#### 🦀 `compile_fail` (5)

- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads inline (2020-12)` — `g_94ffcf31d372f737/g_94ffcf31d372f737.go:9:8: undefined: Root`
- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads by $ref (2020-12)` — `g_843b6373e23b50f2/g_843b6373e23b50f2.go:19:8: undefined: Root`
- `compound/externally-tagged-union.json::oneOf of objects with one required key each and additionalProperties false (2020-12)` — `g_04a324efb2aea652/g_04a324efb2aea652.go:19:8: undefined: Root`
- `compound/externally-tagged-union.json::oneOf mixing a unit variant and a data variant (2020-12)` — `g_fc504fa40c3825f8/g_fc504fa40c3825f8.go:9:8: undefined: Root`
- `compound/externally-tagged-union.json::a string enum sent the map form of a unit variant (2020-12)` — `g_916acbd036c65c97/g_916acbd036c65c97.go:9:8: undefined: Root`

## Upcoming

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 1 | 0 | 0 | 0 | 15 | 9 | 0 | 25 | 0.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 1 | 2 | 50.0% | 90 | 1.1% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| dynamicRef.json | 0 | 1 | 0 | 0 | 0 | 8 | 3 | 0 | 12 | 🙈🦀❌🦀❌🦀🦀🦀🦀🦀❌🦀 |
| format-date-time.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| format-time.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| proposals/propertyDependencies/additionalProperties.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| proposals/propertyDependencies/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| proposals/propertyDependencies/propertyDependencies.json | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 3 | ❌❌❌ |
| proposals/propertyDependencies/unevaluatedProperties.json | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 🦀🦀 |
| unevaluatedItems.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| unevaluatedProperties.json | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| **Total** | **0** | **1** | **0** | **0** | **0** | **15** | **9** | **0** | **25** |  |

### Failures

#### ❌ `generation_error` (9)

3 distinct first-line errors; most common:

- **6×** `schema has no root`
- **2×** `could not follow $ref "item" to file "item": cannot load schema`
- **1×** `could not follow $ref "list" to file "list": cannot load schema`

Per group:

- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (v1)` — `could not follow $ref "list" to file "list": cannot load schema`
- `dynamicRef.json::after leaving a dynamic scope, it is not used by a $dynamicRef (v1)` — `schema has no root`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (v1)` — `could not follow $ref "item" to file "item": cannot load schema`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (v1)` — `could not follow $ref "item" to file "item": cannot load schema`
- `proposals/propertyDependencies/dynamicRef.json::multiple dynamic paths to the $dynamicRef keyword (v1)` — `schema has no root`
- `proposals/propertyDependencies/dynamicRef.json::$dynamicAnchor inside propertyDependencies (v1)` — `schema has no root`
- `proposals/propertyDependencies/propertyDependencies.json::propertyDependencies doesn't act on non-objects (v1)` — `schema has no root`
- `proposals/propertyDependencies/propertyDependencies.json::propertyDependencies doesn't act on non-string property values (v1)` — `schema has no root`
- `proposals/propertyDependencies/propertyDependencies.json::multiple options selects the right one (v1)` — `schema has no root`

#### 🦀 `compile_fail` (15)

15 distinct first-line errors; most common:

- **1×** `g_06ea4463440466cb/g_06ea4463440466cb.go:9:8: undefined: Root`
- **1×** `g_2aad3cb46c870a54/g_2aad3cb46c870a54.go:9:8: undefined: Root`
- **1×** `g_4b76b6fcdb66ec40/g_4b76b6fcdb66ec40.go:9:8: undefined: Root`
- **1×** `g_54235078ea3f79a0/g_54235078ea3f79a0.go:9:8: undefined: Root`
- **1×** `g_582cca5de59d76cf/g_582cca5de59d76cf.go:13:8: undefined: Root`

Per group:

- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (v1)` — `g_582cca5de59d76cf/g_582cca5de59d76cf.go:13:8: undefined: Root`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (v1)` — `g_ef4280dae372374b/g_ef4280dae372374b.go:13:8: undefined: Root`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (v1)` — `g_897068878fa9077d/g_897068878fa9077d.go:9:8: undefined: Root`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (v1)` — `g_8a0d428d6b2671fa/g_8a0d428d6b2671fa.go:35:8: undefined: Root`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (v1)` — `g_06ea4463440466cb/g_06ea4463440466cb.go:9:8: undefined: Root`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (v1)` — `g_f92f8c30ec6f3e4d/g_f92f8c30ec6f3e4d.go:9:8: undefined: Root`
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (v1)` — `g_c7b96f9a8f4b3e99/g_c7b96f9a8f4b3e99.go:9:8: undefined: Root`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (v1)` — `g_d5a19f549ac9c849/g_d5a19f549ac9c849.go:15:8: undefined: Root`
- `format-date-time.json::validation of date-time strings with RFC 9557 suffixes (v1)` — `g_731ee363111decbc/g_731ee363111decbc.go:9:8: undefined: Root`
- `format-time.json::leap seconds are not valid times (v1)` — `g_2aad3cb46c870a54/g_2aad3cb46c870a54.go:9:8: undefined: Root`
- `proposals/propertyDependencies/additionalProperties.json::propertyDependencies with additionalProperties (v1)` — `g_54235078ea3f79a0/g_54235078ea3f79a0.go:9:8: undefined: Root`
- `proposals/propertyDependencies/unevaluatedProperties.json::unevaluatedProperties can see inside propertyDependencies (v1)` — `g_6219d3ec5af5d3a8/g_6219d3ec5af5d3a8.go:9:8: undefined: Root`
- `proposals/propertyDependencies/unevaluatedProperties.json::propertyDependencies with unevaluatedProperties (v1)` — `g_4b76b6fcdb66ec40/g_4b76b6fcdb66ec40.go:9:8: undefined: Root`
- `unevaluatedItems.json::unevaluatedItems with $dynamicRef (v1)` — `g_9c49639909472337/g_9c49639909472337.go:13:8: undefined: Root`
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (v1)` — `g_b3c1a6353012b543/g_b3c1a6353012b543.go:19:8: undefined: Root`

#### 🙈 `false_accept` (1)

- `dynamicRef.json::A $dynamicRef to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (v1)` — `accepted 'An array containing non-strings is invalid' though valid: false`
  - cases: An array containing non-strings is invalid (accepted)

## SchemaStore

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 348 | 149 | 33 | 7 | 0 | 117 | 111 | 6 | 771 | 45.1% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 1553 | 2089 | 74.3% | 3970 | 39.1% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| schemastore/a* | 63 | 31 | 4 | 1 | 0 | 11 | 13 | 1 | 124 | ✅✅✅✅✅✅✅✅✅🙈✅✅✅✅✅✅❌❌✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅🤯✅🙈✅✅✅🦀✅🦀🦀✅✅✅🙈✅✅✅✅✅✅✅✅🦀🦀🦀🙈🙈✅✅✅✅✅🙈✅✅✅✅✅✅🦀✅✅✅❌🚧❌✅🦀✅✅❌✅✅✅🙈✅🚧🚧🚧🤪🦀🦀🦀✅❌❌❌❌✅✅✅❌❌❌❌✅✅✅✅✅ |
| schemastore/b* | 11 | 8 | 2 | 0 | 0 | 11 | 5 | 0 | 37 | ❌❌✅🦀🦀🙈🦀🦀✅❌🦀🦀🦀🦀🦀🦀🚧✅✅✅🙈🙈🙈✅🦀🙈🙈🚧❌✅❌✅✅✅✅🙈🙈 |
| schemastore/c* | 21 | 13 | 2 | 0 | 0 | 10 | 11 | 0 | 57 | 🙈✅✅🦀✅❌✅🦀✅🙈❌🦀✅🙈🙈✅❌🦀❌❌✅🙈✅🙈❌✅🙈🦀✅🙈🦀🙈🦀❌✅❌🙈🙈✅✅🚧❌✅❌✅🦀🦀❌✅✅🙈✅🙈🚧✅✅🦀 |
| schemastore/d* | 33 | 3 | 1 | 1 | 0 | 3 | 5 | 0 | 46 | 🦀🦀🙈✅🚧✅✅🤪❌✅❌✅✅✅✅✅✅✅✅✅✅🦀✅✅✅❌✅✅✅❌✅✅🙈✅✅✅✅✅✅✅✅❌✅🙈✅✅ |
| schemastore/e* | 23 | 42 | 0 | 0 | 0 | 4 | 9 | 0 | 78 | ✅✅🦀✅✅🙈🙈🙈🙈🙈🙈✅✅✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅✅✅🙈🙈🙈🙈🙈🙈✅✅✅🙈🙈🙈✅✅✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅✅✅❌🦀✅✅✅🦀✅🦀❌❌❌❌❌❌❌❌ |
| schemastore/f* | 2 | 0 | 1 | 0 | 0 | 1 | 6 | 0 | 10 | 🦀❌❌✅❌🚧❌❌❌✅ |
| schemastore/g* | 27 | 7 | 0 | 0 | 0 | 2 | 3 | 0 | 39 | ✅✅✅✅🦀❌❌✅✅✅✅✅✅🙈✅🙈✅🙈✅🙈🦀✅✅🙈✅❌✅✅✅🙈✅✅🙈✅✅✅✅✅✅ |
| schemastore/h* | 16 | 1 | 2 | 0 | 0 | 1 | 2 | 0 | 22 | ✅✅✅✅✅✅✅✅✅❌🙈🚧🚧✅✅✅✅✅✅❌✅🦀 |
| schemastore/i* | 2 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 5 | ✅🙈✅🙈🦀 |
| schemastore/j* | 4 | 2 | 0 | 0 | 0 | 10 | 4 | 0 | 20 | 🦀🦀❌❌❌✅🦀🦀🦀🦀🦀🦀✅🦀✅✅❌🦀🙈🙈 |
| schemastore/k* | 5 | 0 | 0 | 0 | 0 | 1 | 2 | 5 | 13 | ✅✅✅🤯🤯🤯🤯🤯✅✅❌❌🦀 |
| schemastore/l* | 8 | 4 | 2 | 0 | 0 | 7 | 2 | 0 | 23 | ✅❌🦀✅✅✅🚧🚧✅🦀🦀🦀✅🙈🦀🦀✅❌✅🙈🦀🙈🙈 |
| schemastore/m* | 21 | 5 | 3 | 0 | 0 | 8 | 9 | 0 | 46 | 🙈🦀🙈✅✅🦀❌❌❌🙈🦀✅🙈✅❌🚧✅✅✅✅🚧✅✅🦀❌✅✅✅✅🦀🙈✅✅🦀🦀❌❌✅✅✅🚧🦀✅❌❌✅ |
| schemastore/n* | 10 | 0 | 2 | 1 | 0 | 1 | 1 | 0 | 15 | 🚧❌🚧✅✅✅✅🤪✅✅✅✅✅✅🦀 |
| schemastore/o* | 11 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 15 | ✅✅✅🙈✅✅✅✅🦀🙈🦀✅✅✅✅ |
| schemastore/p* | 19 | 6 | 3 | 0 | 0 | 12 | 9 | 0 | 49 | ❌✅✅✅✅🙈✅🦀🚧✅🦀🦀🦀❌🦀✅✅✅✅🦀🦀🚧❌✅🚧✅🙈❌🙈✅🦀❌✅🦀❌🦀🦀✅✅🦀✅❌🙈✅🙈🙈✅❌❌ |
| schemastore/q* | 2 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 4 | ✅🙈🦀✅ |
| schemastore/r* | 7 | 1 | 2 | 0 | 0 | 4 | 6 | 0 | 20 | ✅✅❌✅❌❌✅❌✅🙈🚧🦀🦀✅🦀❌✅🚧🦀❌ |
| schemastore/s* | 33 | 6 | 2 | 0 | 0 | 7 | 8 | 0 | 56 | 🙈✅✅🙈✅❌✅✅✅✅✅✅✅✅✅✅✅✅❌✅❌❌❌❌🦀🙈🦀✅✅✅🦀🙈✅✅✅🙈🦀✅✅✅❌🦀🚧🚧🙈✅✅✅✅🦀✅🦀❌✅✅✅ |
| schemastore/t* | 13 | 11 | 5 | 2 | 0 | 5 | 9 | 0 | 45 | ✅❌🦀🦀✅✅🙈🙈🙈🙈🚧✅❌✅❌✅❌🚧✅🦀🦀🙈🚧🦀❌❌✅✅❌✅🙈❌❌✅🚧✅🙈🤪🙈🤪🙈🙈🚧✅🙈 |
| schemastore/u* | 5 | 0 | 0 | 0 | 0 | 2 | 2 | 0 | 9 | ✅🦀❌✅✅✅❌✅🦀 |
| schemastore/v* | 7 | 0 | 0 | 0 | 0 | 4 | 4 | 0 | 15 | ✅✅🦀❌❌🦀❌❌🦀✅✅✅✅✅🦀 |
| schemastore/w* | 5 | 4 | 1 | 0 | 0 | 2 | 0 | 0 | 12 | 🙈✅🦀🚧🦀🙈✅✅✅✅🙈🙈 |
| schemastore/x* | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 🦀 |
| schemastore/y* | 0 | 0 | 1 | 0 | 0 | 3 | 0 | 0 | 4 | 🦀🦀🚧🦀 |
| schemastore/z* | 0 | 0 | 0 | 2 | 0 | 3 | 1 | 0 | 6 | 🦀🤪🦀🤪❌🦀 |
| **Total** | **348** | **149** | **33** | **7** | **0** | **117** | **111** | **6** | **771** |  |

### Failures

#### 🤯 `generation_panic` (6)

1 distinct first-line errors; most common:

- **6×** `exceeded 60 s or 8 GiB of memory; the generator process was killed`

Per group:

- `schemastore/accelerator.json::accelerator (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/kestra-0.18.0.json::kestra-0.18.0 (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/kestra-0.18.1.json::kestra-0.18.1 (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/kestra-0.18.2.json::kestra-0.18.2 (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/kestra-0.18.3.json::kestra-0.18.3 (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`
- `schemastore/kestra-0.19.0.json::kestra-0.19.0 (7)` — `exceeded 60 s or 8 GiB of memory; the generator process was killed`

#### ❌ `generation_error` (111)

69 distinct first-line errors; most common:

- **33×** `error parsing from file <schema>: cannot load schema`
- **3×** `cannot add struct field: could not generate type with scope 'RootAuth': could not follow $ref "rc3-auth-0.0.3.json" to file "rc3-auth-0.0.3.json": cannot load s…`
- **3×** `could not follow $ref "schema-org-thing.json" to file "schema-org-thing.json": cannot load schema`
- **2×** `cannot add struct field: could not generate type with scope 'ABCInventoryBuildTransactionTransactionData': cannot add struct field: could not generate type with…`
- **2×** `cannot add struct field: could not generate type with scope 'ColumnDefUnique': could not merge anyOf types: types list is empty`

Per group:

- `schemastore/abc-inventory-module-data-5.3.0.json::ABCInventoryModuleData JSON Schema (7)` — `cannot add struct field: could not generate type with scope 'ABCInventoryBuildTransactionTransactionData': cannot add struct field: could not generate type with…`
- `schemastore/abc-inventory-module-data-5.4.0.json::ABCInventoryModuleData JSON Schema (7)` — `cannot add struct field: could not generate type with scope 'ABCInventoryBuildTransactionTransactionData': cannot add struct field: could not generate type with…`
- `schemastore/app-config.json::Application Configuration Schema (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/appsettings.json::JSON schema ASP.NET Core's appsettings.json file (7)` — `cannot add struct field: could not generate type with scope 'SerilogAuditTo': could not merge allOf types: types list is empty`
- `schemastore/asconfig-schema.json::JSON schema for asconfig.json (7)` — `cannot add struct field: could not generate type with scope 'CompilerOptionsBindings': definition does not exist in schema: "compilerOptions/properties/bindings…`
- `schemastore/azure-deviceupdate-import-manifest-4.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 4.0 (7)` — `cannot add struct field: could not generate type with scope 'InlineStepFiles': could not follow $ref "azure-deviceupdate-manifest-definitions-4.0.json#/definiti…`
- `schemastore/azure-deviceupdate-import-manifest-5.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 5.0 (7)` — `cannot add struct field: could not generate type with scope 'InlineStepFiles': could not follow $ref "azure-deviceupdate-manifest-definitions-5.0.json#/definiti…`
- `schemastore/azure-deviceupdate-update-manifest-4.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `cannot add struct field: could not generate type with scope 'FullUpdateManifestCompatibility': could not follow $ref "azure-deviceupdate-manifest-definitions-4.…`
- `schemastore/azure-deviceupdate-update-manifest-5.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `cannot add struct field: could not generate type with scope 'FullUpdateManifestCompatibility': could not follow $ref "azure-deviceupdate-manifest-definitions-5.…`
- `schemastore/azure-iot-edge-deployment-template-1.0.json::JSON schema for Azure IoT Edge Deployment Template version 1.0 (7)` — `could not follow $ref "azure-iot-edge-deployment-1.0.json#/definitions/env" to file "azure-iot-edge-deployment-1.0.json": cannot load schema`
- `schemastore/azure-iot-edge-deployment-template-2.0.json::JSON schema for Azure IoT Edge Deployment Template version 2.0 (7)` — `could not follow $ref "azure-iot-edge-deployment-2.0.json#/definitions/env" to file "azure-iot-edge-deployment-2.0.json": cannot load schema`
- `schemastore/azure-iot-edge-deployment-template-3.0.json::JSON schema for Azure IoT Edge Deployment Template version 3.0 (Edge Agent schema v1.1 + Edge Hub schema v1.1 ) (7)` — `cannot add struct field: could not generate type with scope 'ModuleSettingsImage': could not follow $ref "azure-iot-edgeagent-deployment-1.1.json#/definitions/m…`
- `schemastore/azure-iot-edge-deployment-template-4.0.json::JSON schema for Azure IoT Edge Deployment Template version 4.0 (Edge Agent schema v1.1 + Edge Hub schema v1.2 ) (7)` — `cannot add struct field: could not generate type with scope 'ModuleSettingsImage': could not follow $ref "azure-iot-edgeagent-deployment-1.1.json#/definitions/m…`
- `schemastore/babelrc.json::JSON schema for Babel 6+ configuration files (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/bamboo-spec.json::Bamboo CI Specification (7)` — `cannot add struct field: could not generate type with scope 'JobArtifacts': definition does not exist in schema: "job/definitions/artifact" (from ref "#/definit…`
- `schemastore/bootstraprc.json::JSON schema for Webpack's bootstrap-loader configuration file (7)` — `cannot add struct field: could not generate type with scope 'Root_1ExtractStyles': definition does not exist in schema: "extractStyling/properties/extractStyles…`
- `schemastore/bun-lock.json::Bun.lock file (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/bunfig.json::Bun configuration (7)` — `cannot add struct field: could not generate type with scope 'RootInstall': cannot add struct field: could not generate type with scope 'RootInstallScopes': cann…`
- `schemastore/catalog-info.json::catalog-info (7)` — `cannot add struct field: could not generate type with scope 'EntityRelations': definition does not exist in schema: "common/definitions/relation" (from ref "#/d…`
- `schemastore/cheatsheets.json::A cheatsheet config schema (7)` — `cannot add struct field: could not generate type with scope 'RootCheatpaths': cannot add struct field: could not generate type with scope 'RootCheatpathsElemPat…`
- `schemastore/cibuildwheel.json::cibuildwheel (7)` — `cannot add struct field: could not generate type with scope 'RootTool': cannot add struct field: could not generate type with scope 'RootToolCibuildwheel': coul…`
- `schemastore/clang-format-18.x.json::.clang-format config (7)` — `cannot add struct field: could not generate type with scope 'RootRawStringFormats': cannot add struct field: could not generate type with scope 'RootRawStringFo…`
- `schemastore/clang-format-21.x.json::.clang-format config (7)` — `cannot add struct field: could not generate type with scope 'RootAlwaysBreakAfterReturnType': cannot generate referenced type: value must point to definition wi…`
- `schemastore/claude-code-launch.json::launch configuration (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/cloudify.json::Blueprint (7)` — `cannot add struct field: could not generate type with scope 'NodeTypeCloudifyAzureNodesNetworkLoadBalancerProbeInterfacesCloudifyInterfacesLifecycle': cannot ad…`
- `schemastore/codecov.json::JSON schema for Codecov configuration files (7)` — `cannot add struct field: could not generate type with scope 'RootCoverage': cannot add struct field: could not generate type with scope 'RootCoverageStatus': ca…`
- `schemastore/commitlintrc.json::commitlintrc (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/compilerconfig.json::compilerconfig (7)` — `cannot add struct field: could not generate type with scope 'BabelOptionsMinify': could not follow $ref "compilerdefaults.json#/definitions/javascriptMinify" to…`
- `schemastore/component.json::JSON schema for component.json files (7)` — `cannot add struct field: could not generate type with scope 'RootDevelopment': cannot generate referenced type: value must point to definition within file: '#'`
- `schemastore/dependabot-2.0.json::GitHub Dependabot v2 config (7)` — `cannot add struct field: could not generate type with scope 'MultiEcosystemGroupCommitMessage': cannot add struct field: could not generate type with scope 'Mul…`
- `schemastore/deployed.json::deployed cli (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/dofigen.json::Dofigen (7)` — `cannot add struct field: could not generate type with scope 'CopyExclude': could not merge anyOf types: types list is empty`
- `schemastore/drone.json::Drone CI configuration file (7)` — `cannot add struct field: could not generate type with scope 'PipelineKubernetesDnsConfig': could not follow $ref "kubernetes-definitions.json#/definitions/io.k8…`
- `schemastore/drupal-recipe.json::New recipe (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/eslintrc.json::JSON schema for ESLint configuration files (7)` — `cannot add struct field: could not generate type with scope 'RootOverrides': cannot add struct field: could not generate type with scope 'RootOverridesElemEcmaF…`
- `schemastore/expo-42.0.0.json::JSON schema for Expo SDK 42 app manifest (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/expo-46.0.0.json::JSON schema for Expo SDK 46 app manifest (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/expo-52.0.0.json::expo-52.0.0 (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/expo-53.0.0.json::JSON schema for Expo SDK 53 app manifest (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/expo-54.0.0.json::JSON schema for Expo SDK 54 app manifest (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/expo-55.0.0.json::JSON schema for Expo SDK 55 app manifest (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/expo-56.0.0.json::JSON schema for Expo SDK 56 app manifest (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/expo-57.0.0.json::JSON schema for Expo SDK 57 app manifest (7)` — `error parsing from file <schema>: cannot load schema`
- `schemastore/feed-1.json::JSON schema for the JSON Feed format (7)` — `cannot add struct field: could not generate type with scope 'Item_0ContentHtml': definition does not exist in schema: "item/properties/content_html" (from ref "…`
- `schemastore/feed.json::JSON schema for the JSON Feed format (7)` — `cannot add struct field: could not generate type with scope 'ItemAttachments': could not follow $ref "feed-1#/definitions/item/properties/attachments" to file "…`
- `schemastore/flatpak-manifest.json::flatpak-builder manifest (7)` — `cannot add struct field: could not generate type with scope 'SourceArchiveDest': definition does not exist in schema: "source/properties/dest" (from ref "#/defi…`
- `schemastore/foundryvtt-module-manifest.json::JSON schema for Foundry VTT module manifest files - module.json (7)` — `could not merge allOf types: types list is empty`
- `schemastore/foundryvtt-system-manifest.json::JSON schema for Foundry VTT system files - system.json. (7)` — `could not merge allOf types: types list is empty`
- `schemastore/foundryvtt-world-manifest.json::JSON schema for Foundry VTT world manifest files - world.json. (7)` — `cannot add struct field: could not generate type with scope 'RootCoreVersion': could not follow $ref "foundryvtt-base-package-manifest.json#/definitions/Version…`
- `schemastore/gematik-test-hcpis.json::HCPIsRepository (7)` — `cannot add struct field: could not generate type with scope 'HcpiCards': could not follow $ref "gematik-test-patients.json#/definitions/Card" to file "gematik-t…`
- … and 61 more

#### 🦀 `compile_fail` (117)

117 distinct first-line errors; most common:

- **1×** `g_02eb024aca600b32/g_02eb024aca600b32.go:368:29: cannot use "false" (untyped string constant) as bool value in assignment`
- **1×** `g_039f35dac13244b8/g_039f35dac13244b8.go:301:19: cannot use "8" (untyped string constant) as int value in assignment`
- **1×** `g_0425b34b85409177/g_0425b34b85409177.go:1095:8: undefined: Root`
- **1×** `g_05586951e3fd4c5e/g_05586951e3fd4c5e.go:530:8: undefined: Root`
- **1×** `g_0be171fb70a5e76e/g_0be171fb70a5e76e.go:492:19: cannot use false (untyped bool constant) as RootLatedef value in assignment`

Per group:

- `schemastore/aiconfig-1.0.json::aiconfig-1.0 (7)` — `g_30a433732a3ecd29/g_30a433732a3ecd29.go:344:37: undefined: RootPromptsElemMetadataModel_1`
- `schemastore/aih-org-policy.json::AI Harness org policy (7)` — `g_4993159d0ee9c94f/g_4993159d0ee9c94f.go:216:23: cannot use map[string]string{} (value of type map[string]string) as RootLicensesDisposition value in assignment`
- `schemastore/aiproj-1.0.json::aiproj (7)` — `g_99d6009d8e153493/g_99d6009d8e153493.go:114:49: undefined: RootBlackBoxSettingsAuthenticationCookie_0`
- `schemastore/airlock-microgateway-3.0.json::airlock-microgateway-3.0 (7)` — `g_c5bb2d05e6bd5973/g_c5bb2d05e6bd5973.go:68:22: cannot use "true" (untyped string constant) as bool value in assignment`
- `schemastore/airlock-microgateway-3.1.json::airlock-microgateway-3.1 (7)` — `g_779d4251e29e6a73/g_779d4251e29e6a73.go:68:22: cannot use "true" (untyped string constant) as bool value in assignment`
- `schemastore/airlock-microgateway-3.2.json::airlock-microgateway-3.2 (7)` — `g_2c892de269fd5601/g_2c892de269fd5601.go:68:22: cannot use "true" (untyped string constant) as bool value in assignment`
- `schemastore/any.json::any (7)` — `g_ad36a27f81cdd227/g_ad36a27f81cdd227.go:9:8: undefined: Root`
- `schemastore/appveyor.json::JSON schema for AppVeyor CI configuration files (7)` — `g_2abf79c3dd0b0f96/g_2abf79c3dd0b0f96.go:603:8: undefined: Root`
- `schemastore/ava.json::AVA Config Schema (7)` — `g_6478c564b7a8b93f/g_6478c564b7a8b93f.go:259:19: cannot use false (untyped bool constant) as RootTypescriptCompile value in assignment`
- `schemastore/avro-avsc.json::Avro Schema Definition (7)` — `g_d6f26b2fee99ad6d/g_d6f26b2fee99ad6d.go:571:8: undefined: Root`
- `schemastore/aws-cdk-appconfig-featureflags-1.0.0.json::aws-cdk-appconfig-featureflags-1.0.0 (7)` — `g_6350889e7c859101/g_6350889e7c859101.go:367:8: undefined: Root`
- `schemastore/bettercodehub.json::Better Code Hub (7)` — `g_a05eb08141921f19/g_a05eb08141921f19.go:194:40: method SupportedProgrammingLanguage.UnmarshalJSON already declared at g_a05eb08141921f19/g_a05eb08141921f19.go:…`
- `schemastore/bigconfig.json::Bigconfig (7)` — `g_b67745546554a2c5/g_b67745546554a2c5.go:162:4: unknown field Column_selectors in struct literal of type RootRowCreationTimes`
- `schemastore/bitrise-step.json::bitrise-step (7)` — `g_91c3a6d903dc58e9/g_91c3a6d903dc58e9.go:233:8: undefined: Root`
- `schemastore/bitrise.json::bitrise (7)` — `g_69973871312c30e6/g_69973871312c30e6.go:950:8: undefined: Root`
- `schemastore/bosh-bpm-config.json::bosh-bpm-config (7)` — `g_2c4e8303bdae1578/g_2c4e8303bdae1578.go:303:18: cannot use "false" (untyped string constant) as bool value in assignment`
- `schemastore/bosh-cpi-config.json::bosh-cpi-config (7)` — `g_99f91038ddfe0d7b/g_99f91038ddfe0d7b.go:71:8: undefined: Root`
- `schemastore/bosh-deploy-config.json::bosh-deploy-config (7)` — `g_e69956bddd74e413/g_e69956bddd74e413.go:109:8: undefined: Root`
- `schemastore/bosh-job-spec.json::BOSH Job Spec (7)` — `g_fc2d63514f6f029e/g_fc2d63514f6f029e.go:148:8: undefined: Root`
- `schemastore/bosh-ops-file.json::BOSH Ops File (7)` — `g_68114991638fba3d/g_68114991638fba3d.go:78:8: undefined: Root`
- `schemastore/bosh-package-spec.json::BOSH Package Spec (7)` — `g_1c9f4857aa88d843/g_1c9f4857aa88d843.go:55:8: undefined: Root`
- `schemastore/buf.plugin.json::buf.plugin.yaml (7)` — `g_039f35dac13244b8/g_039f35dac13244b8.go:301:19: cannot use "8" (untyped string constant) as int value in assignment`
- `schemastore/cargo.json::Cargo.toml (7)` — `g_b75105f9a6ec3118/g_b75105f9a6ec3118.go:8067:19: method Edition.UnmarshalJSON already declared at g_b75105f9a6ec3118/g_b75105f9a6ec3118.go:8047:19`
- `schemastore/changepacks.json::Changepacks Configuration (7)` — `g_ec419e0728e1ae36/g_ec419e0728e1ae36.go:58:20: cannot use map[string][]interface{}{} (value of type map[string][]interface{}) as RootUpdateOn value in assignme…`
- `schemastore/chezmoi.json::chezmoi configuration (7)` — `g_ea531ac06fa26531/g_ea531ac06fa26531.go:1191:19: invalid composite literal type StringList`
- `schemastore/cinnamon-spice.info.json::Cinnamon Spice info.json schema (7)` — `g_5383b00ea0548027/g_5383b00ea0548027.go:9:8: undefined: Root`
- `schemastore/claude-code-settings.json::Claude Code Settings (7)` — `g_d13e183dc2e47c43/g_d13e183dc2e47c43.go:11787:15: cannot use map[string]string{} (value of type map[string]string) as RootEnv value in assignment`
- `schemastore/cloud-sdk-pipeline-config-schema.json::SAP Cloud SDK pipeline_config JSON schema (7)` — `g_e59d0b1ab96eb823/g_e59d0b1ab96eb823.go:1123:27: cannot use "true" (untyped string constant) as bool value in assignment`
- `schemastore/cloudfoundry-application-manifest.json::cloudfoundry-application-manifest (7)` — `g_05586951e3fd4c5e/g_05586951e3fd4c5e.go:530:8: undefined: Root`
- `schemastore/complexipy.json::complexipy (7)` — `g_138327a3e084b876/g_138327a3e084b876.go:259:24: method OutputFormat.UnmarshalJSON already declared at g_138327a3e084b876/g_138327a3e084b876.go:239:24`
- `schemastore/component-detection-manifest.json::Component Detection manifest (7)` — `g_0425b34b85409177/g_0425b34b85409177.go:1095:8: undefined: Root`
- `schemastore/ctfd.json::ctfd (2020-12)` — `g_1846c8a09712e52f/g_1846c8a09712e52f.go:854:8: undefined: Root`
- `schemastore/dart-build.json::build.yaml files (7)` — `g_e15029dfe32b4a35/g_e15029dfe32b4a35.go:322:8: undefined: Root`
- `schemastore/dart-test.json::dart_test.yaml (7)` — `g_524fe9a53585067f/g_524fe9a53585067f.go:98:8: undefined: Root`
- `schemastore/docker-bake.json::Docker Bake JSON Schema (7)` — `g_398e1385d51452b2/g_398e1385d51452b2.go:205:36: undefined: RootVariableValueValidation_1`
- `schemastore/elm.json::elm (7)` — `g_27136e5839452bd8/g_27136e5839452bd8.go:270:8: undefined: Root`
- `schemastore/esmrc.json::Configuration files for the esm module/package in Node.js (7)` — `g_c6e6ead7508fb455/g_c6e6ead7508fb455.go:9:8: undefined: Root`
- `schemastore/evidence-bundle.json::EvidenceBundle (2020-12)` — `g_74253f9ed4a80f20/g_74253f9ed4a80f20.go:599:24: method EvidenceType.UnmarshalJSON already declared at g_74253f9ed4a80f20/g_74253f9ed4a80f20.go:579:24`
- `schemastore/expo-40.0.0.json::JSON schema for Expo SDK 40 app manifest (7)` — `g_50198bad11806dcc/g_50198bad11806dcc.go:545:45: undefined: RootExpoAndroidIntentFiltersElemData_1`
- `schemastore/factorial-drupal-breakpoints-css-0.2.0.json::factorial-drupal-breakpoints-css-0.2.0 (7)` — `g_46a423d9f15f391e/g_46a423d9f15f391e.go:160:8: undefined: Root`
- `schemastore/gcp-blueprint-metadata.json::gcp-blueprint-metadata (7)` — `g_e0427bc0ee6a83ad/g_e0427bc0ee6a83ad.go:1280:8: undefined: Root`
- `schemastore/github-pages-jekyll.json::GitHub Pages Jekyll config schema (7)` — `g_5f3e27f95271d167/g_5f3e27f95271d167.go:136:8: undefined: Root`
- `schemastore/hws-config.json::Hardware Sentry configuration file (7)` — `g_21ce6fd635b8539a/g_21ce6fd635b8539a.go:745:26: cannot use "30" (untyped string constant) as int value in assignment`
- `schemastore/intlayer.json::Dictionary (7)` — `g_cf1d6d5a46a42631/g_cf1d6d5a46a42631.go:431:10: undefined: raw`
- `schemastore/jasmine.json::Schema for jasmine JSON config file (7)` — `g_c2823b42b47b6426/g_c2823b42b47b6426.go:131:8: undefined: Root`
- `schemastore/jdt.json::JSON schema for JSON Document Transforms (7)` — `g_3983f7baa0d7431b/g_3983f7baa0d7431b.go:77:21: undefined: RootJdtMerge_1`
- `schemastore/jreleaser-1.10.0.json::jreleaser-1.10.0 (7)` — `g_cb588442d5f959a7/g_cb588442d5f959a7.go:6694:8: undefined: Root`
- `schemastore/jreleaser-1.11.0.json::jreleaser-1.11.0 (7)` — `g_f028f4ceda558a28/g_f028f4ceda558a28.go:6829:8: undefined: Root`
- `schemastore/jreleaser-1.6.0.json::jreleaser-1.6.0 (7)` — `g_d8434793caa60f41/g_d8434793caa60f41.go:6591:8: undefined: Root`
- `schemastore/jreleaser-1.7.0.json::jreleaser-1.7.0 (7)` — `g_48ffdb7be9ef9019/g_48ffdb7be9ef9019.go:6672:8: undefined: Root`
- … and 67 more

#### 🤪 `mixed` (7)

7 distinct first-line errors; most common:

- **1×** `test/aurora-2.0/country.aurora.yaml: json: cannot unmarshal string into Go struct field Plain.example of type float64`
- **1×** `test/dep-sync/custom-workspace.yaml: field  pattern match: must match ^(?!\s*$)(?!/)(?!.*(?:^|/)\.\.(?:/|$))(?!.*(?:^|/)\.git(?:/|$))[^\\:\u0000-\u001f]+$`
- **1×** `test/ninjs-2.0/009_rights.json: all validators failed: field name in RootAssociationsElem_0: required`
- **1×** `test/typo3-form-config/config.yaml: json: cannot unmarshal array into Go struct field Plain.sortByKeys of type g_6ae5c3f40a464ab2.RootPersistenceManagerSortByKe…`
- **1×** `test/typo3-rte-preset/MySitepackage.yaml: json: cannot unmarshal object into Root.editor.config.importModules.1 of type string`

Per group:

- `schemastore/aurora-2.0.json::Aurora Agile Meta Framework (7)` — `test/aurora-2.0/country.aurora.yaml: json: cannot unmarshal string into Go struct field Plain.example of type float64`
  - cases: test/aurora-2.0/country.aurora.yaml (rejected), negative_test/aurora-2.0/invalid-additional-api-excluded-layers-duplicate.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-additional-api-excluded-layers-empty.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-additional-property.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-excluded-operation-duplicate-layers.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-excluded-operation-empty-layers.aurora.yaml (accepted), … and 10 more
- `schemastore/dep-sync.json::dep_sync workspace manifest (7)` — `test/dep-sync/custom-workspace.yaml: field  pattern match: must match ^(?!\s*$)(?!/)(?!.*(?:^|/)\.\.(?:/|$))(?!.*(?:^|/)\.git(?:/|$))[^\\:\u0000-\u001f]+$`
  - cases: test/dep-sync/custom-workspace.yaml (rejected), negative_test/dep-sync/absolute-clone-root.yaml (accepted), negative_test/dep-sync/escaping-clone-root.yaml (accepted), negative_test/dep-sync/legacy-projects.yaml (accepted), negative_test/dep-sync/null-boolean.yaml (accepted), negative_test/dep-sync/package-glob.yaml (accepted), … and 1 more
- `schemastore/ninjs-2.0.json::IPTC ninjs - News in JSON - version 2.0 (approved at IPTC Standards Committee October 2021) (7)` — `test/ninjs-2.0/009_rights.json: all validators failed: field name in RootAssociationsElem_0: required`
  - cases: test/ninjs-2.0/009_rights.json (rejected), negative_test/ninjs-2.0/002_malformed_headline.json (accepted)
- `schemastore/typo3-form-config.json::TYPO3 form configuration (7)` — `test/typo3-form-config/config.yaml: json: cannot unmarshal array into Go struct field Plain.sortByKeys of type g_6ae5c3f40a464ab2.RootPersistenceManagerSortByKe…`
  - cases: test/typo3-form-config/config.yaml (rejected), negative_test/typo3-form-config/persistence-manager-unknown-property.yaml (accepted)
- `schemastore/typo3-rte-preset.json::TYPO3 CKEditor preset (7)` — `test/typo3-rte-preset/MySitepackage.yaml: json: cannot unmarshal object into Root.editor.config.importModules.1 of type string`
  - cases: test/typo3-rte-preset/MySitepackage.yaml (rejected), negative_test/typo3-rte-preset/toolbar-group-missing-items.yaml (accepted)
- `schemastore/zeropress-build-pages-config-1.0.json::ZeroPress Build Pages Config v1.0 (2020-12)` — `test/zeropress-build-pages-config-1.0/standalone-front-page.json: field  pattern match: must match ^(?!\s)(?!.*\s$)(?!.*\p{Cc})(?!/)(?!.*\\)(?!.*//)(?!.*(?:^|/)…`
  - cases: test/zeropress-build-pages-config-1.0/standalone-front-page.json (rejected), negative_test/zeropress-build-pages-config-1.0/html-file-outside-config-directory.json (accepted), negative_test/zeropress-build-pages-config-1.0/site-url-with-path.json (accepted), negative_test/zeropress-build-pages-config-1.0/unknown-property.json (accepted)
- `schemastore/zeropress-theme-runtime-0.7.json::ZeroPress Theme Manifest (Runtime v0.7) (2020-12)` — `test/zeropress-theme-runtime-0.7/full-manifest.json: field  pattern match: must match ^(?!.*%(?![0-9A-Fa-f]{2}))https?:\/\/(?![^\/?#]*@)[^\s\\]+$`
  - cases: test/zeropress-theme-runtime-0.7/full-manifest.json (rejected), test/zeropress-theme-runtime-0.7/menu-depth.json (rejected), negative_test/zeropress-theme-runtime-0.7/depth-in-widget-area.json (accepted)

#### 🚧 `false_reject` (33)

33 distinct first-line errors; most common:

- **1×** `test/apple-app-site-association/apple-app-site-association-new-format.json: json: cannot unmarshal string into Go struct field Plain.components.2.? of type g_cb…`
- **1×** `test/aurora-1.1/country.aurora.yaml: json: cannot unmarshal string into Go struct field Plain.example of type float64`
- **1×** `test/aurora-1.2/country.aurora.yaml: json: cannot unmarshal string into Go struct field Plain.example of type float64`
- **1×** `test/aurora-1.3/country.aurora.yaml: json: cannot unmarshal string into Go struct field Plain.example of type float64`
- **1×** `test/bower/bower-test.json: json: cannot unmarshal array into Go struct field Plain.ignore of type string`

Per group:

- `schemastore/apple-app-site-association.json::Apple Universal Links Config (7)` — `test/apple-app-site-association/apple-app-site-association-new-format.json: json: cannot unmarshal string into Go struct field Plain.components.2.? of type g_cb…`
  - cases: test/apple-app-site-association/apple-app-site-association-new-format.json (rejected)
- `schemastore/aurora-1.1.json::Aurora Agile Meta Framework (7)` — `test/aurora-1.1/country.aurora.yaml: json: cannot unmarshal string into Go struct field Plain.example of type float64`
  - cases: test/aurora-1.1/country.aurora.yaml (rejected)
- `schemastore/aurora-1.2.json::Aurora Agile Meta Framework (7)` — `test/aurora-1.2/country.aurora.yaml: json: cannot unmarshal string into Go struct field Plain.example of type float64`
  - cases: test/aurora-1.2/country.aurora.yaml (rejected)
- `schemastore/aurora-1.3.json::Aurora Agile Meta Framework (7)` — `test/aurora-1.3/country.aurora.yaml: json: cannot unmarshal string into Go struct field Plain.example of type float64`
  - cases: test/aurora-1.3/country.aurora.yaml (rejected)
- `schemastore/bower.json::JSON schema for Bower configuration files (7)` — `test/bower/bower-test.json: json: cannot unmarshal array into Go struct field Plain.ignore of type string`
  - cases: test/bower/bower-test.json (rejected), test/bower/bower-test4.json (rejected)
- `schemastore/bukkit-plugin.json::JSON schema for Bukkit Plugin YAML (7)` — `test/bukkit-plugin/bukkit-plugin-test.json: json: cannot unmarshal array into Go struct field Plain.commands.burningdeaths.aliases of type string`
  - cases: test/bukkit-plugin/bukkit-plugin-test.json (rejected), test/bukkit-plugin/provides.yml (rejected)
- `schemastore/commit-check.json::commit-check (7)` — `test/commit-check/valid-comma-separated.toml: json: cannot unmarshal string into Go struct field Plain.allow_branch_names of type []string`
  - cases: test/commit-check/valid-comma-separated.toml (rejected)
- `schemastore/cryproj.json::CryProj schema (7)` — `test/cryproj/cryproj-52-test.json: field Guid pattern match: must match [a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}`
  - cases: test/cryproj/cryproj-52-test.json (rejected), test/cryproj/cryproj-53-test.json (rejected), test/cryproj/cryproj-54-test.json (rejected), test/cryproj/cryproj-55-test.json (rejected), test/cryproj/cryproj-dev-test.json (rejected), test/cryproj/cryproj-test.json (rejected)
- `schemastore/datalogic-scan2deploy-ce.json::CE-Scan2Deploy Schema (7)` — `test/datalogic-scan2deploy-ce/sample-eapfast-and-dxu-file.json: field mode-key length: must be >= 5`
  - cases: test/datalogic-scan2deploy-ce/sample-eapfast-and-dxu-file.json (rejected)
- `schemastore/fly.json::Fly.io config schema (fly.toml) (7)` — `test/fly/fly.json: json: cannot unmarshal array into Go struct field Plain.cmd of type string`
  - cases: test/fly/fly.json (rejected)
- `schemastore/helmfile.json::Helmfile config schema (7)` — `test/helmfile/helmfile-full.json: json: cannot unmarshal array into Go struct field Root.defaultInherit of type string`
  - cases: test/helmfile/helmfile-full.json (rejected), test/helmfile/helmfile-list-of-strings.json (rejected), test/helmfile/helmfile-test.json (rejected)
- `schemastore/hemtt-0.6.2.json::The Root Schema (7)` — `test/hemtt-0.6.2/hemtt-test.json: invalid value (expected one of []interface {}{true}): false`
  - cases: test/hemtt-0.6.2/hemtt-test.json (rejected), test/hemtt-0.6.2/hemtt-test.toml (rejected)
- `schemastore/lerna.json::A JSON schema for lerna.json files (7)` — `test/lerna/lerna.json: json: cannot unmarshal array into Go struct field Plain.command.version.allowBranch of type string`
  - cases: test/lerna/lerna.json (rejected)
- `schemastore/lgtm.json::lgtm (7)` — `test/lgtm/godot.json: json: cannot unmarshal string into Go struct field Plain.build_command of type []string`
  - cases: test/lgtm/godot.json (rejected)
- `schemastore/minecraft-biome.json::Minecraft Data Pack Biome (7)` — `test/minecraft-biome/dreadlands.json: json: cannot unmarshal array into Plain.features.0 of type string`
  - cases: test/minecraft-biome/dreadlands.json (rejected)
- `schemastore/minecraft-dimension.json::Minecraft Data Pack Dimension (7)` — `test/minecraft-dimension/thedrealands.json: json: cannot unmarshal object into Go value of type string`
  - cases: test/minecraft-dimension/thedrealands.json (rejected)
- `schemastore/mongodb-atlas-search-index-definition.json::JSON schema for MongoDB Atlas Search index definition (7)` — `test/mongodb-atlas-search-index-definition/mongodb-index.json: field Name pattern match: must match ^(?!^lucene\.|builtin\.|mongodb\.).*`
  - cases: test/mongodb-atlas-search-index-definition/mongodb-index.json (rejected)
- `schemastore/nest-cli.json::Nest CLI configuration (7)` — `test/nest-cli/nest-cli-rspack.json: json: cannot unmarshal object into Go value of type string`
  - cases: test/nest-cli/nest-cli-rspack.json (rejected)
- `schemastore/nightwatch.json::nightwatch (7)` — `test/nightwatch/default.json: json: cannot unmarshal object into Go struct field Plain.cli_args of type []interface {}`
  - cases: test/nightwatch/default.json (rejected)
- `schemastore/paper-plugin.json::Paper paper-plugin.yml (7)` — `test/paper-plugin/commands.yaml: field  pattern match: must match ^(?!io\.papermc\.)([a-zA-Z_$][a-zA-Z\d_$]*\.)*[a-zA-Z_$][a-zA-Z\d_$]*$`
  - cases: test/paper-plugin/commands.yaml (rejected), test/paper-plugin/example-1.yaml (rejected), test/paper-plugin/permissions.yaml (rejected)
- `schemastore/pocketmine-plugin.json::pocketmine-plugin (7)` — `test/pocketmine-plugin/pocketmine-plugin.test.json: json: cannot unmarshal string into Go struct field Plain.depend of type []string`
  - cases: test/pocketmine-plugin/pocketmine-plugin.test.json (rejected)
- `schemastore/postcssrc.json::postcssrc (7)` — `test/postcssrc/full.json: json: cannot unmarshal string into Go value of type bool`
  - cases: test/postcssrc/full.json (rejected), test/postcssrc/map.json (rejected), test/postcssrc/sourcemap-object.json (rejected)
- `schemastore/replit.json::Repl.it config schema (.replit) (7)` — `test/replit/replit.json: json: cannot unmarshal array into Go struct field Root.run of type string`
  - cases: test/replit/replit.json (rejected)
- `schemastore/rust-toolchain.json::Schema for rust-toolchain.toml (7)` — `test/rust-toolchain/beta_prerelease_channel.toml: field Channel pattern match: must match ^(?!-)(?!\.\.?$)[^\s:']+$`
  - cases: test/rust-toolchain/beta_prerelease_channel.toml (rejected), test/rust-toolchain/channel_only01.json (rejected), test/rust-toolchain/channel_only02.json (rejected), test/rust-toolchain/custom_toolchain_channel.toml (rejected), test/rust-toolchain/rust-toolchain.json (rejected)
- `schemastore/specif-1.0.json::JSON-Schema for SpecIF v1.0 (7)` — `test/specif-1.0/09_Very-Simple-Model-FMC-with-Requirements.specif.json: json: cannot unmarshal string into Go struct field Plain.createdAt of type g_ca41f8777b7…`
  - cases: test/specif-1.0/09_Very-Simple-Model-FMC-with-Requirements.specif.json (rejected)
- `schemastore/specif-1.1.json::JSON-Schema for SpecIF v1.1 (2019-09)` — `test/specif-1.1/03_Requirement-with-Properties.specif.json: json: cannot unmarshal string into Go struct field Plain.createdAt of type g_3ed069f5bfb09133.Specif…`
  - cases: test/specif-1.1/03_Requirement-with-Properties.specif.json (rejected), test/specif-1.1/09_Very-Simple-Model-FMC-with-Requirements.specif.json (rejected)
- `schemastore/thunderbird-extension.json::Thunderbird MailExtension manifest (7)` — `test/thunderbird-extension/sample-mv2.json: json: cannot unmarshal string into Go struct field Plain.default_icon of type g_8aa196abb4da1952.Icon`
  - cases: test/thunderbird-extension/sample-mv2.json (rejected)
- `schemastore/traefik-v2.json::Traefik v2 Static Configuration (7)` — `test/traefik-v2/acme-tls-challenge-boolean.yaml: json: cannot unmarshal bool into Go struct field Root.certificatesResolvers.disabled.acme.tlsChallenge of type …`
  - cases: test/traefik-v2/acme-tls-challenge-boolean.yaml (rejected)
- `schemastore/truescript.json::TrueScript for *.tscript files (7)` — `test/truescript/truescript.json: json: cannot unmarshal array into Go struct field Plain.script of type string`
  - cases: test/truescript/truescript.json (rejected)
- `schemastore/typings.json::JSON schema for Typings TypeScript definitions manager (7)` — `test/typings/typings-test3.json: json: cannot unmarshal string into Go struct field Root.browser of type g_1cec3e76e0c20a8c.RootBrowser`
  - cases: test/typings/typings-test3.json (rejected)
- `schemastore/typo3-set-settings-definitions.json::TYPO3 site set settings definitions (7)` — `test/typo3-set-settings-definitions/settings.definitions.yaml: json: cannot unmarshal object into Go struct field Plain.enum of type []interface {}`
  - cases: test/typo3-set-settings-definitions/settings.definitions.yaml (rejected)
- `schemastore/webextension.json::JSON schema for WebExtensions manifest files (7)` — `test/webextension/mdn-example-annotate-page.json: json: cannot unmarshal string into Go struct field Plain.default_icon of type g_cdd73cdde246afce.Icon`
  - cases: test/webextension/mdn-example-annotate-page.json (rejected), test/webextension/mdn-example-apply-css.json (rejected), test/webextension/mdn-example-chill-out.json (rejected), test/webextension/mdn-exmaple-history-deleter.json (rejected), test/webextension/mdn-exmaple-menu-demo.json (rejected)
- `schemastore/yap.json::yap.json (7)` — `test/yap/full.json: field Name pattern match: must match ^(?!\.)(?!\./).+`
  - cases: test/yap/full.json (rejected), test/yap/minimal.json (rejected)

#### 🙈 `false_accept` (149)

149 distinct first-line errors; most common:

- **1×** `accepted 'negative_test/abc-clinical-demand-forecast-6.1.0/abc-clinical-demand-forecast-time-series-chart-missing-text-style.json' though valid: false`
- **1×** `accepted 'negative_test/abc-supply-plan-1.0.0/abc-suppply-plan-extraneous-key.json' though valid: false`
- **1×** `accepted 'negative_test/abc-supply-plan-10.0.0/abc-supply-plan-extraneous-property.json' though valid: false`
- **1×** `accepted 'negative_test/abc-supply-plan-10.1.0/abc-supply-plan-extraneous-property.json' though valid: false`
- **1×** `accepted 'negative_test/abc-supply-plan-11.0.0/abc-supply-plan-extraneous-property.json' though valid: false`

Per group:

- `schemastore/abc-clinical-demand-forecast-6.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `accepted 'negative_test/abc-clinical-demand-forecast-6.1.0/abc-clinical-demand-forecast-time-series-chart-missing-text-style.json' though valid: false`
  - cases: negative_test/abc-clinical-demand-forecast-6.1.0/abc-clinical-demand-forecast-time-series-chart-missing-text-style.json (accepted)
- `schemastore/abc-supply-plan-1.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-1.0.0/abc-suppply-plan-extraneous-key.json' though valid: false`
  - cases: negative_test/abc-supply-plan-1.0.0/abc-suppply-plan-extraneous-key.json (accepted), negative_test/abc-supply-plan-1.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-1.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-10.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-10.0.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-10.0.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-10.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-10.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-10.1.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-10.1.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-10.1.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted), negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-targetmfcs-empty-array.json (accepted), negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-targetmfcs-too-many-items.json (accepted)
- `schemastore/abc-supply-plan-11.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.0.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.0.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-11.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-11.1.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.1.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.1.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-11.1.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.1.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-11.2.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.2.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.2.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-11.2.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.2.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-11.3.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.3.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.3.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-11.3.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.3.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-11.4.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.4.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.4.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-11.4.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.4.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-12.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-12.0.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-12.0.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-12.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-12.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-13.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-13.0.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-13.0.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-13.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-13.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.0.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.0.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-14.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.1.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.1.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.1.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-14.1.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.1.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.2.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.2.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.2.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-14.2.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.2.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.3.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.3.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.3.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-14.3.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.3.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.4.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.4.0/abc-supply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.4.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-14.4.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.4.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted), negative_test/abc-supply-plan-14.4.0/abc-supply-plan-material-without-demand-row.json (accepted)
- `schemastore/abc-supply-plan-14.5.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.5.0/abc-supply-plan-allocation-chart-missing-text-style.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.5.0/abc-supply-plan-allocation-chart-missing-text-style.json (accepted), negative_test/abc-supply-plan-14.5.0/abc-supply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-14.5.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.5.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted), negative_test/abc-supply-plan-14.5.0/abc-supply-plan-time-series-chart-missing-text-style.json (accepted)
- `schemastore/abc-supply-plan-2.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-2.0.0/abc-suppply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-2.0.0/abc-suppply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-2.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-2.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-3.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-3.0.0/abc-suppply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-3.0.0/abc-suppply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-3.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-3.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-4.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-4.0.0/abc-suppply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-4.0.0/abc-suppply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-4.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-4.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-5.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-5.0.0/abc-suppply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-5.0.0/abc-suppply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-5.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-5.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-6.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-6.0.0/abc-suppply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-6.0.0/abc-suppply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-6.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-6.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-7.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-7.0.0/abc-suppply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-7.0.0/abc-suppply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-7.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-7.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-8.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-8.0.0/abc-suppply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-8.0.0/abc-suppply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-8.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-8.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-9.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-9.0.0/abc-suppply-plan-extraneous-property.json' though valid: false`
  - cases: negative_test/abc-supply-plan-9.0.0/abc-suppply-plan-extraneous-property.json (accepted), negative_test/abc-supply-plan-9.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-9.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/actionlint.json::actionlint configuration (7)` — `accepted 'negative_test/actionlint/invalid-ignore-shape.yaml' though valid: false`
  - cases: negative_test/actionlint/invalid-ignore-shape.yaml (accepted), negative_test/actionlint/unknown-path-key.yaml (accepted), negative_test/actionlint/unknown-root-key.yaml (accepted)
- `schemastore/aiproj-1.12.json::aiproj (7)` — `accepted 'negative_test/aiproj-1.12/javascript-dependencies-path.json' though valid: false`
  - cases: negative_test/aiproj-1.12/javascript-dependencies-path.json (accepted)
- `schemastore/algovoi-compliance-receipt-v1.json::AlgoVoi Compliance Receipt v1 (7)` — `accepted 'negative_test/algovoi-compliance-receipt-v1/extra-field-score.json' though valid: false`
  - cases: negative_test/algovoi-compliance-receipt-v1/extra-field-score.json (accepted)
- `schemastore/all-contributors.json::All Contributors configuration file (7)` — `accepted 'negative_test/all-contributors/additional-property.json' though valid: false`
  - cases: negative_test/all-contributors/additional-property.json (accepted), negative_test/all-contributors/contributor-additional-property.json (accepted), negative_test/all-contributors/non-uri-avatar.json (accepted), negative_test/all-contributors/non-uri-profile.json (accepted)
- `schemastore/allstar-config.json::allstar.yaml (7)` — `accepted 'negative_test/allstar-config/legacy-schedule-property.yaml' though valid: false`
  - cases: negative_test/allstar-config/legacy-schedule-property.yaml (accepted)
- `schemastore/attw.json::attw configuration (7)` — `accepted 'negative_test/attw/incompatible-source.json' though valid: false`
  - cases: negative_test/attw/incompatible-source.json (accepted)
- `schemastore/bigquery-table.json::bigquery-table (7)` — `accepted 'negative_test/bigquery-table/range-missing-element-type.bigquery.json' though valid: false`
  - cases: negative_test/bigquery-table/range-missing-element-type.bigquery.json (accepted)
- `schemastore/browser.i18n.json::browser.i18n messages.json translation file (7)` — `accepted 'negative_test/browser.i18n/key_cannot_start_with_two_at.json' though valid: false`
  - cases: negative_test/browser.i18n/key_cannot_start_with_two_at.json (accepted)
- `schemastore/buf.gen.json::buf.gen.yaml (7)` — `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml (accepted), negative_test/buf.gen/buf.gen.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.json::buf.yaml (7)` — `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf/buf.unknown-top-level-key.yaml (accepted), negative_test/buf/buf.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.policy.json::buf.policy.yaml (7)` — `accepted 'negative_test/buf.policy/buf.policy.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.policy/buf.policy.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.work.json::buf.work.yaml (7)` — `accepted 'negative_test/buf.work/buf.work.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.work/buf.work.unknown-top-level-key.yaml (accepted)
- `schemastore/bxci.schema-2.x.json::bxci.schema-2.x (7)` — `accepted 'negative_test/bxci.schema-2.x/bxci-output-docker-wrong-args.yml' though valid: false`
  - cases: negative_test/bxci.schema-2.x/bxci-output-docker-wrong-args.yml (accepted), negative_test/bxci.schema-2.x/bxci-output-with-additional-properties.yml (accepted), negative_test/bxci.schema-2.x/bxci-output-with-invalid-vulnerability-scan.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-parallel-stage-no-stages.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-singe-stage-no-steps.yml (accepted), negative_test/bxci.schema-2.x/bxci-stages-wrong-fail-fast.yml (accepted), … and 1 more
- `schemastore/bxci.schema-3.x.json::bxci.schema-3.x (7)` — `accepted 'negative_test/bxci.schema-3.x/bxci-helm-missing-properties.yml' though valid: false`
  - cases: negative_test/bxci.schema-3.x/bxci-helm-missing-properties.yml (accepted), negative_test/bxci.schema-3.x/bxci-output-docker-additional-properties.yml (accepted), negative_test/bxci.schema-3.x/bxci-output-with-additional-properties.yml (accepted), negative_test/bxci.schema-3.x/bxci-output-with-invalid-vulnerability-scan.yml (accepted), negative_test/bxci.schema-3.x/bxci-stages-parallel-stage-no-stages.yml (accepted), negative_test/bxci.schema-3.x/bxci-stages-singe-stage-no-steps.yml (accepted), … and 2 more
- `schemastore/cargo-config.json::cargo configuration (7)` — `accepted 'negative_test/cargo-config/conflicting-source.toml' though valid: false`
  - cases: negative_test/cargo-config/conflicting-source.toml (accepted), negative_test/cargo-config/jobs-type.toml (accepted)
- `schemastore/chart.json::Helm Chart.yaml (7)` — `accepted 'negative_test/chart/v2-with-depends-on.json' though valid: false`
  - cases: negative_test/chart/v2-with-depends-on.json (accepted), negative_test/chart/v2-with-depends-on.yaml (accepted)
- `schemastore/chrome-extension-locales-messages.json::chrome-extension-locales-messages (7)` — `accepted 'negative_test/chrome-extension-locales-messages/invalid-message-key.json' though valid: false`
  - cases: negative_test/chrome-extension-locales-messages/invalid-message-key.json (accepted)
- `schemastore/chrome-manifest.json::JSON schema for Google Chrome extension manifest files (7)` — `accepted 'negative_test/chrome-manifest/v3_browser_action_is_no_longer_in_the_root_issue_1986.json' though valid: false`
  - cases: negative_test/chrome-manifest/v3_browser_action_is_no_longer_in_the_root_issue_1986.json (accepted), negative_test/chrome-manifest/v3_global_command_key_must_end_in_number.json (accepted), negative_test/chrome-manifest/v3_global_command_key_must_include_shift.json (accepted), negative_test/chrome-manifest/v3_page_action_is_no_longer_in_the_root_issue_1986.json (accepted), negative_test/chrome-manifest/v3_unknown_media_key.json (accepted)
- `schemastore/clangd.json::clangd (7)` — `accepted 'negative_test/clangd/external-file-and-server.yml' though valid: false`
  - cases: negative_test/clangd/external-file-and-server.yml (accepted)
- `schemastore/claude-code-keybindings.json::Claude Code Keybindings (7)` — `accepted 'negative_test/claude-code-keybindings/extra-properties.json' though valid: false`
  - cases: negative_test/claude-code-keybindings/extra-properties.json (accepted), negative_test/claude-code-keybindings/invalid-action.json (accepted), negative_test/claude-code-keybindings/invalid-command-pattern.json (accepted), negative_test/claude-code-keybindings/removed-doctor-action.json (accepted)
- `schemastore/claude-code-plugin-manifest.json::Claude Code Plugin Manifest (7)` — `accepted 'negative_test/claude-code-plugin-manifest/user-config-options-empty-value.json' though valid: false`
  - cases: negative_test/claude-code-plugin-manifest/user-config-options-empty-value.json (accepted)
- `schemastore/cloud-run-v1.json::Cloud Run Admin API (7)` — `accepted 'negative_test/cloud-run-v1/incorrect-name.yaml' though valid: false`
  - cases: negative_test/cloud-run-v1/incorrect-name.yaml (accepted), negative_test/cloud-run-v1/incorrect-port.yaml (accepted)
- `schemastore/cloudbuild.json::Google Cloud Build build config file (7)` — `accepted 'negative_test/cloudbuild/go-modules-missing-project-id.yaml' though valid: false`
  - cases: negative_test/cloudbuild/go-modules-missing-project-id.yaml (accepted), negative_test/cloudbuild/oci-unknown-property.yaml (accepted)
- `schemastore/codex-hooks.json::Codex hooks configuration (7)` — `accepted 'negative_test/codex-hooks/fractional-timeout.json' though valid: false`
  - cases: negative_test/codex-hooks/fractional-timeout.json (accepted), negative_test/codex-hooks/missing-command.json (accepted), negative_test/codex-hooks/unknown-root-metadata.json (accepted)
- `schemastore/codex-plugin-manifest.json::Codex plugin manifest (7)` — `accepted 'negative_test/codex-plugin-manifest/remote-logo-url-dark.json' though valid: false`
  - cases: negative_test/codex-plugin-manifest/remote-logo-url-dark.json (accepted), negative_test/codex-plugin-manifest/unsupported-hooks-field.json (accepted)
- … and 99 more

