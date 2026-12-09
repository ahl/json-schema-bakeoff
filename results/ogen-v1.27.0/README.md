# ogen v1.27.0

An OpenAPI v3 generator for Go: its design center is an API document, and
it emits a type per schema with a code-generated JSON codec and validator on
top of `go-faster/jx`. Each group here is wrapped as an OpenAPI 3.1 document
with the schema as a component (3.1 schema objects are JSON Schema 2020-12,
so nothing is translated), and the check calls both `Decode` and
`Validate`.

_generated 2026-12-09T07:12:42Z_

**119 of 540 standard groups pass (22.0%)**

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
| 119 | 226 | 2 | 0 | 0 | 30 | 163 | 0 | 540 | 22.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 809 | 1183 | 68.4% | 1664 | 48.6% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| additionalProperties.json | 2 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 🙈🙈🙈🙈✅🙈✅🙈🙈 |
| allOf.json | 5 | 3 | 0 | 0 | 0 | 1 | 3 | 0 | 12 | 🙈🙈🙈❌❌❌✅✅✅✅✅🦀 |
| anchor-legacy.json | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 0 | 14 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌ |
| anchor.json | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 9 | ❌❌❌❌❌❌❌❌❌ |
| anyOf.json | 1 | 0 | 0 | 0 | 0 | 0 | 7 | 0 | 8 | ❌❌❌❌❌❌❌✅ |
| boolean_schema.json | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | ❌❌ |
| const.json | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 17 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| contains.json | 5 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 🙈🙈🙈🙈🙈🙈✅✅🙈🙈🙈🙈🙈✅✅🙈✅🙈🙈🙈🙈 |
| content.json | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | ✅✅✅✅ |
| default.json | 2 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅🚧 |
| dependentRequired.json | 2 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈✅✅🙈🙈🙈🙈 |
| dependentSchemas.json | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈🙈🙈🙈🙈🙈🙈 |
| dynamicRef.json | 0 | 5 | 0 | 0 | 0 | 1 | 15 | 0 | 21 | 🙈❌❌❌🙈❌❌❌❌🦀❌❌🙈❌❌❌❌❌❌🙈🙈 |
| enum.json | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 17 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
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
| id-legacy.json | 0 | 10 | 0 | 0 | 0 | 6 | 24 | 0 | 40 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌🙈🙈🙈🙈🙈🙈🙈🙈❌❌❌❌🦀🙈🦀🙈❌❌🦀🦀🦀🦀❌❌ |
| id.json | 0 | 4 | 0 | 0 | 0 | 4 | 17 | 0 | 25 | ❌❌❌❌❌❌❌❌❌❌❌❌🙈🙈🙈🙈❌❌🦀🦀❌❌🦀🦀❌ |
| if-then-else.json | 4 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | ✅✅✅🙈🙈🙈✅🙈🙈🙈🙈🙈 |
| infinite-loop-detection-legacy.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| infinite-loop-detection.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| items.json | 10 | 11 | 0 | 0 | 0 | 0 | 7 | 0 | 28 | 🙈🙈🙈❌❌🙈❌❌🙈✅✅✅✅✅🙈✅❌🙈✅✅✅🙈❌🙈🙈❌🙈✅ |
| maxItems.json | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 🙈❌ |
| maxLength.json | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 🙈❌ |
| maxProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 3 | 🙈❌🙈 |
| maximum.json | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈🙈🙈🙈🙈 |
| minItems.json | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 🙈❌ |
| minLength.json | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 🙈❌ |
| minProperties.json | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 🙈❌ |
| minimum.json | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈🙈🙈🙈🙈 |
| multipleOf.json | 0 | 4 | 0 | 0 | 0 | 0 | 2 | 0 | 6 | 🙈🙈🙈🙈❌❌ |
| not.json | 2 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 🙈🙈🙈🙈🙈🙈✅✅🙈 |
| oneOf.json | 1 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 11 | ❌❌❌❌❌❌❌❌❌❌✅ |
| pattern.json | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈✅✅✅ |
| patternProperties.json | 2 | 3 | 0 | 0 | 0 | 0 | 1 | 0 | 6 | 🙈🙈🙈❌✅✅ |
| properties.json | 1 | 4 | 0 | 0 | 0 | 0 | 1 | 0 | 6 | 🙈🙈❌🙈✅🙈 |
| propertyNames.json | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈✅🙈🙈🙈 |
| recursiveRef.json | 1 | 8 | 0 | 0 | 0 | 0 | 1 | 0 | 10 | 🙈🙈✅🙈🙈🙈🙈🙈🙈❌ |
| ref-legacy.json | 1 | 7 | 0 | 0 | 0 | 3 | 3 | 0 | 14 | 🙈❌🙈🙈🙈🙈❌❌🙈🙈🦀🦀✅🦀 |
| ref.json | 1 | 8 | 0 | 0 | 0 | 11 | 3 | 0 | 23 | 🙈🙈🙈❌🦀🙈🙈🙈🙈❌❌🦀🙈🦀🦀🦀🦀🦀🦀🦀🦀✅🦀 |
| required.json | 2 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈✅✅🙈🙈 |
| type.json | 8 | 0 | 1 | 0 | 0 | 0 | 3 | 0 | 12 | ✅🚧✅✅✅✅✅✅✅❌❌❌ |
| unevaluatedItems.json | 8 | 20 | 0 | 0 | 0 | 2 | 17 | 0 | 47 | ✅🙈🙈✅🙈🙈❌✅🙈🙈🙈❌🙈❌❌✅✅✅❌❌❌❌🙈🙈🙈🙈❌🦀❌🦀❌❌❌🙈❌❌❌🙈🙈🙈🙈✅✅🙈🙈🙈❌ |
| unevaluatedProperties.json | 9 | 20 | 0 | 0 | 0 | 2 | 14 | 0 | 45 | ✅🙈🙈🙈🙈✅✅🙈❌✅✅❌❌🙈🙈🙈🙈🙈❌🦀🦀❌❌❌❌✅✅🙈🙈🙈🙈❌❌❌❌❌❌✅✅🙈🙈🙈🙈🙈🙈 |
| uniqueItems.json | 3 | 5 | 0 | 0 | 0 | 0 | 2 | 0 | 10 | 🙈✅🙈🙈❌🙈✅✅❌🙈 |
| vocabulary.json | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 4 | ❌✅❌✅ |
| **Total** | **119** | **226** | **2** | **0** | **0** | **30** | **163** | **0** | **540** |  |

### Failures

#### ❌ `generation_error` (163)

89 distinct first-line errors; most common:

- **22×** `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- **11×** `callback: json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "…`
- **9×** `unexpected type bool`
- **5×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- **4×** `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: Root: oneOf: collect variants: Root: sum types with same…`

Per group:

- `allOf.json::allOf with boolean schemas, all true (2020-12)` — `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- `allOf.json::allOf with boolean schemas, some false (2020-12)` — `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- `allOf.json::allOf with boolean schemas, all false (2020-12)` — `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- `anchor-legacy.json::Location-independent identifier (7)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "#foo": resolve: invalid pointer "foo": pointer…`
- `anchor-legacy.json::Location-independent identifier (id) (4)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "foo": $ref: resolve "#foo": resolve: invalid pointer "foo"…`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (7)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "http://localhost:1234/nested.json#foo": get "h…`
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (id) (4)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "foo": $ref: resolve "http://localhost:1234/nested.json#foo…`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (7)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "https://example.com/schema-with-anchor#foo": g…`
- `anchor-legacy.json::Reference an anchor with a non-relative URI (id) (4)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "foo": $ref: resolve "https://example.com/schema-with-ancho…`
- `anchor-legacy.json::URN base URI with URN and anchor ref (7)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "foo": $ref: resolve "urn:uuid:deadbeef-1234-ff00-00ff-4321…`
- `anchor-legacy.json::URN base URI with URN and anchor ref (id) (4)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "foo": $ref: resolve "urn:uuid:deadbeef-1234-ff00-00ff-4321…`
- `anchor-legacy.json::anchor within remote ref (7)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/locationIndependentIdentifier.j…`
- `anchor-legacy.json::anchor within remote ref (id) (4)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/locationIndependentIdentifier.j…`
- `anchor-legacy.json::Location-independent identifier in remote ref (7)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/locationIndependentIdentifier.json#/def…`
- `anchor-legacy.json::Location-independent identifier in remote ref (id) (4)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/locationIndependentIdentifier.json#/def…`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (7)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/detached-ref.json#/definitions/foo": at…`
- `anchor-legacy.json::$ref to $ref finds detached $anchor (id) (4)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/detached-ref.json#/definitions/foo": at…`
- `anchor.json::Location-independent identifier (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "#foo": resolve: invalid pointer "foo": pointer must s…`
- `anchor.json::Location-independent identifier with absolute URI (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/bar#foo": get "http://localhost…`
- `anchor.json::Location-independent identifier with base URI change in subschema (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/nested.json#foo": get "http://l…`
- `anchor.json::same $anchor with different base uri (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "child1#my_anchor": get "jsonschema://dummy/child1": e…`
- `anchor.json::Reference an anchor with a non-relative URI (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "https://example.com/schema-with-anchor#foo": g…`
- `anchor.json::URN base URI with URN and anchor ref (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "foo": $ref: resolve "urn:uuid:deadbeef-1234-ff00-00ff-4321…`
- `anchor.json::anchor within remote ref (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/locationIndependentIdentifier.j…`
- `anchor.json::Location-independent identifier in remote ref (2020-12)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/locationIndependentIdentifier.json#/$de…`
- `anchor.json::$ref to $ref finds detached $anchor (2020-12)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "http://localhost:1234/detached-ref.json#/$defs/foo": at http:…`
- `anyOf.json::anyOf (2020-12)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: Root: anyOf: complex anyOf not implemented`
- `anyOf.json::anyOf with base schema (2020-12)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: Root: anyOf: collect variants: Root: sum types with same…`
- `anyOf.json::anyOf with boolean schemas, all true (2020-12)` — `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- `anyOf.json::anyOf with boolean schemas, some true (2020-12)` — `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- `anyOf.json::anyOf with boolean schemas, all false (2020-12)` — `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- `anyOf.json::anyOf complex types (2020-12)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: Root: anyOf: collect variants: Root: sum types with same…`
- `anyOf.json::anyOf with one empty schema (2020-12)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: Root: anyOf: complex anyOf not implemented`
- `boolean_schema.json::boolean schema 'true' (2020-12)` — `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- `boolean_schema.json::boolean schema 'false' (2020-12)` — `json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "json:\"exc…`
- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "intermediate-scope": get "jsonschema://dummy/intermed…`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "tree.json": get "jsonschema://dummy/tree.json": unsup…`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "extendible-dynamic-ref.json": get "jsonschema://dummy…`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "extendible-dynamic-ref.json": get "jsonschema:…`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "extendible-dynamic-ref.json": get "jsonschema:…`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "bar-item": $ref: resolve "item": get "jsonschema://dummy/i…`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "first#/$defs/stuff": get "jsonschema://dummy/first": …`
- `dynamicRef.json::A $ref to a $dynamicAnchor in the same schema resource behaves like a normal $ref to an $anchor (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": items: $ref: resolve "#items": resolve: invalid pointer "items": poi…`
- `dynamicRef.json::A $dynamicRef without anchor in fragment behaves identical to $ref (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- `dynamicRef.json::A $dynamicRef without a matching $dynamicAnchor in the same schema resource behaves like a normal $ref to $anchor (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- `dynamicRef.json::A $dynamicRef with a non-matching $dynamicAnchor in the same schema resource behaves like a normal $ref to $anchor (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- `dynamicRef.json::A $dynamicRef that initially resolves to a schema with a matching $dynamicAnchor resolves to the first $dynamicAnchor in the dynamic scope (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "extended": get "jsonschema://dummy/extended": externa…`
- `dynamicRef.json::A $dynamicRef that initially resolves to a schema without a matching $dynamicAnchor behaves like a normal $ref to $anchor (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "extended": get "jsonschema://dummy/extended": externa…`
- … and 113 more

#### 🦀 `compile_fail` (30)

28 distinct first-line errors; most common:

- **2×** `g_37576d90b784ee4a/g_37576d90b784ee4a.go:62:8: undefined: Root`
- **2×** `g_5493ec673e3f127e/g_5493ec673e3f127e.go:62:8: undefined: Root`
- **1×** `g_0b0b0d3d8f2b135b/g_0b0b0d3d8f2b135b.go:60:8: undefined: Root`
- **1×** `g_13234f9b35dd1117/g_13234f9b35dd1117.go:62:8: undefined: Root`
- **1×** `g_16b0ede168edfa66/g_16b0ede168edfa66.go:62:8: undefined: Root`

Per group:

- `allOf.json::allOf combined with anyOf, oneOf (2020-12)` — `g_aecb337f253ff33a/g_aecb337f253ff33a.go:16:8: undefined: Root`
- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (2020) (2020-12)` — `g_731ca590db431893/g_731ca590db431893.go:62:8: undefined: Root`
- `id-legacy.json::$id with file URI still resolves pointers - *nix (7)` — `g_ba7b48b75ec4eb16/g_ba7b48b75ec4eb16.go:69:8: undefined: Root`
- `id-legacy.json::$id with file URI still resolves pointers - windows (7)` — `g_bc13a5f95db3fe23/g_bc13a5f95db3fe23.go:69:8: undefined: Root`
- `id-legacy.json::remote HTTP ref with different $id (7)` — `g_4cbce3cc80d06270/g_4cbce3cc80d06270.go:60:8: undefined: Root`
- `id-legacy.json::remote HTTP ref with different id (4)` — `g_13234f9b35dd1117/g_13234f9b35dd1117.go:62:8: undefined: Root`
- `id-legacy.json::remote HTTP ref with different URN $id (7)` — `g_0b0b0d3d8f2b135b/g_0b0b0d3d8f2b135b.go:60:8: undefined: Root`
- `id-legacy.json::remote HTTP ref with different URN id (4)` — `g_cfedd47416242fc6/g_cfedd47416242fc6.go:62:8: undefined: Root`
- `id.json::$id with file URI still resolves pointers - *nix (2020-12)` — `g_3b423a528e13bac0/g_3b423a528e13bac0.go:69:8: undefined: Root`
- `id.json::$id with file URI still resolves pointers - windows (2020-12)` — `g_fc34375bc8ec0d95/g_fc34375bc8ec0d95.go:69:8: undefined: Root`
- `id.json::remote HTTP ref with different $id (2020-12)` — `g_dc14e300925033cd/g_dc14e300925033cd.go:60:8: undefined: Root`
- `id.json::remote HTTP ref with different URN $id (2020-12)` — `g_1b3c12b79d537333/g_1b3c12b79d537333.go:60:8: undefined: Root`
- `ref-legacy.json::fragment within remote ref (7)` — `g_ba479d6909b32caf/g_ba479d6909b32caf.go:60:8: undefined: Root`
- `ref-legacy.json::ref within remote ref (7)` — `g_faca4ff98dad1978/g_faca4ff98dad1978.go:60:8: undefined: Root`
- `ref-legacy.json::remote ref with ref to definitions (7)` — `g_16b0ede168edfa66/g_16b0ede168edfa66.go:62:8: undefined: Root`
- `ref.json::nested refs (2020-12)` — `g_e72c96e4f36b7247/g_e72c96e4f36b7247.go:60:8: undefined: Root`
- `ref.json::Recursive references between schemas (2020-12)` — `g_4079a51cc015af66/g_4079a51cc015af66.go:592:8: undefined: Root`
- `ref.json::ref creates new scope when adjacent to keywords (2020-12)` — `g_60c29ef0e758db6a/g_60c29ef0e758db6a.go:62:8: undefined: Root`
- `ref.json::ref to if (2020-12)` — `g_d0474f1fa3c9a928/g_d0474f1fa3c9a928.go:60:8: undefined: Root`
- `ref.json::ref to then (2020-12)` — `g_d6451a94e7c1d9b9/g_d6451a94e7c1d9b9.go:60:8: undefined: Root`
- `ref.json::ref to else (2020-12)` — `g_47f502630d003ac2/g_47f502630d003ac2.go:60:8: undefined: Root`
- `ref.json::empty tokens in $ref json-pointer (2020-12)` — `g_e78a746e9a1be018/g_e78a746e9a1be018.go:69:8: undefined: Root`
- `ref.json::remote ref (2020-12)` — `g_cd0a7756e77a9724/g_cd0a7756e77a9724.go:60:8: undefined: Root`
- `ref.json::fragment within remote ref (2020-12)` — `g_957a1cedb8e5b0bb/g_957a1cedb8e5b0bb.go:60:8: undefined: Root`
- `ref.json::ref within remote ref (2020-12)` — `g_4ce7dd4bd9d3114b/g_4ce7dd4bd9d3114b.go:60:8: undefined: Root`
- `ref.json::remote ref with ref to defs (2020-12)` — `g_60caac3ea3976a80/g_60caac3ea3976a80.go:62:8: undefined: Root`
- `unevaluatedItems.json::unevaluatedItems with $ref (prefixItems) (2020-12)` — `g_37576d90b784ee4a/g_37576d90b784ee4a.go:62:8: undefined: Root`
- `unevaluatedItems.json::unevaluatedItems before $ref (prefixItems) (2020-12)` — `g_37576d90b784ee4a/g_37576d90b784ee4a.go:62:8: undefined: Root`
- `unevaluatedProperties.json::unevaluatedProperties with $ref (2020-12)` — `g_5493ec673e3f127e/g_5493ec673e3f127e.go:62:8: undefined: Root`
- `unevaluatedProperties.json::unevaluatedProperties before $ref (2020-12)` — `g_5493ec673e3f127e/g_5493ec673e3f127e.go:62:8: undefined: Root`

#### 🚧 `false_reject` (2)

- `default.json::the default keyword does not do anything if the property is missing (2020-12)` — `missing properties are not filled in with the default: invalid: alpha (float: value 5.000000 greater than 3.000000)`
  - cases: missing properties are not filled in with the default (rejected)
- `type.json::integer type matches integers (6) (2020-12)` — `a float with zero fractional part is an integer: alias: unexpected floating point character: unexpected byte 46 '.' at 1`
  - cases: a float with zero fractional part is an integer (rejected)

#### 🙈 `false_accept` (226)

139 distinct first-line errors; most common:

- **12×** `accepted 'a non-string is invalid' though valid: false`
- **6×** `accepted 'with unevaluated items' though valid: false`
- **5×** `accepted 'empty data' though valid: false`
- **5×** `accepted 'mismatch' though valid: false`
- **5×** `accepted 'with unevaluated properties' though valid: false`

Per group:

- `additionalProperties.json::additionalProperties being false does not allow other properties (2020-12)` — `accepted 'an additional property is invalid' though valid: false`
  - cases: an additional property is invalid (accepted)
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
- `allOf.json::allOf (2020-12)` — `accepted 'mismatch second' though valid: false`
  - cases: mismatch second (accepted), mismatch first (accepted), wrong type (accepted)
- `allOf.json::allOf with base schema (2020-12)` — `accepted 'mismatch base schema' though valid: false`
  - cases: mismatch base schema (accepted), mismatch first allOf (accepted), mismatch second allOf (accepted), mismatch both (accepted)
- `allOf.json::allOf simple types (2020-12)` — `accepted 'mismatch one' though valid: false`
  - cases: mismatch one (accepted)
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
- … and 176 more

## Optional

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 25 | 58 | 1 | 0 | 0 | 3 | 11 | 0 | 98 | 25.5% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 420 | 969 | 43.3% | 1006 | 41.7% |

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
| optional/bignum.json | 3 | 10 | 1 | 0 | 0 | 0 | 0 | 0 | 14 | 🚧✅✅🙈🙈🙈🙈🙈🙈🙈🙈✅🙈🙈 |
| optional/content.json | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 🙈🙈🙈 |
| optional/cross-draft.json | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 0 | 4 | ❌🦀❌🦀 |
| optional/dependencies-compatibility.json | 1 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 🙈✅🙈🙈🙈🙈🙈 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| optional/ecmascript-regex.json | 15 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 20 | ✅✅✅✅✅✅✅✅✅✅🙈🙈🙈🙈🙈✅✅✅✅✅ |
| optional/float-overflow.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| optional/format-assertion.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| optional/format-regex.json | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈✅✅✅ |
| optional/format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/non-bmp-regex.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| optional/non-schemas.json | 0 | 4 | 0 | 0 | 0 | 1 | 8 | 0 | 13 | ❌❌❌❌❌❌❌❌🙈🙈🙈🦀🙈 |
| optional/zero-terminated-floats.json | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ✅ |
| **Total** | **25** | **58** | **1** | **0** | **0** | **3** | **11** | **0** | **98** |  |

### Failures

#### ❌ `generation_error` (11)

6 distinct first-line errors; most common:

- **3×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "#my_anchor": resolve: invalid pointer "my_anch…`
- **2×** `callback: json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "…`
- **2×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "https://localhost:1234/id/my_identifier.json":…`
- **2×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "https://localhost:1234/unknownKeyword/my_ident…`
- **1×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "https://localhost:1234/my_identifier.json": ge…`

Per group:

- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2019) (7)` — `callback: json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "…`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (7) (2020-12)` — `callback: json: cannot unmarshal bool into Go value of type struct { ogen.plain; Type jsonschema.RawType "json:\"type\""; ExclusiveMinimum jsonschema.RawBound "…`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (2020) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "bar-item": $ref: resolve "bar#/$defs/item": get "jsonschem…`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/$defs) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "https://localhost:1234/id/my_identifier.json":…`
- `optional/non-schemas.json::$id inside an enum is not a real identifier ($id/definitions) (7)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "https://localhost:1234/id/my_identifier.json":…`
- `optional/non-schemas.json::$id inside an enum is not a real identifier (id/definitions) (4)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "https://localhost:1234/my_identifier.json": ge…`
- `optional/non-schemas.json::$id inside an unknown keyword is not a real identifier ($defs) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "https://localhost:1234/unknownKeyword/my_ident…`
- `optional/non-schemas.json::$id inside an unknown keyword is not a real identifier (7)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "https://localhost:1234/unknownKeyword/my_ident…`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($anchor) (2020-12)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "#my_anchor": resolve: invalid pointer "my_anch…`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier ($id) (7)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "#my_anchor": resolve: invalid pointer "my_anch…`
- `optional/non-schemas.json::anchor inside an enum is not a real identifier (id) (4)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": anyOf: $ref: resolve "#my_anchor": resolve: invalid pointer "my_anch…`

#### 🦀 `compile_fail` (3)

- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2020) (2019-09)` — `g_8a5fc65816075cab/g_8a5fc65816075cab.go:62:8: undefined: Root`
- `optional/cross-draft.json::refs to historic drafts are processed as historic drafts (2019) (2020-12)` — `g_4774740c8efe7780/g_4774740c8efe7780.go:62:8: undefined: Root`
- `optional/non-schemas.json::reference internals of known non-applicator (2020-12)` — `g_143fe0a6237ecb99/g_143fe0a6237ecb99.go:60:8: undefined: Root`

#### 🚧 `false_reject` (1)

- `optional/bignum.json::integer (2020-12)` — `a bignum is an integer: alias: value out of range`
  - cases: a bignum is an integer (rejected), a negative bignum is an integer (rejected)

#### 🙈 `false_accept` (58)

48 distinct first-line errors; most common:

- **4×** `accepted 'mismatch' though valid: false`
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
- `optional/ecmascript-regex.json::patterns always use unicode semantics with pattern (2020-12)` — `accepted 'unicode matching is case-sensitive' though valid: false`
  - cases: unicode matching is case-sensitive (accepted)
- `optional/ecmascript-regex.json::\w in patterns matches [A-Za-z0-9_], not unicode letters (2020-12)` — `accepted 'literal unicode character in json string' though valid: false`
  - cases: literal unicode character in json string (accepted), unicode character in hex format in string (accepted), unicode matching is case-sensitive (accepted)
- `optional/ecmascript-regex.json::pattern with ASCII ranges (2020-12)` — `accepted 'literal unicode character in json string' though valid: false`
  - cases: literal unicode character in json string (accepted), unicode character in hex format in string (accepted)
- `optional/ecmascript-regex.json::\d in pattern matches [0-9], not unicode digits (2020-12)` — `accepted 'ascii non-digits' though valid: false`
  - cases: ascii non-digits (accepted), non-ascii digits (BENGALI DIGIT FOUR, BENGALI DIGIT TWO) (accepted)
- `optional/ecmascript-regex.json::pattern with non-ASCII digits (2020-12)` — `accepted 'ascii non-digits' though valid: false`
  - cases: ascii non-digits (accepted)
- `optional/format-assertion.json::schema that uses custom metaschema with format-assertion: false (2020-12)` — `accepted 'format-assertion: false: invalid string' though valid: false`
  - cases: format-assertion: false: invalid string (accepted)
- `optional/format-assertion.json::schema that uses custom metaschema with format-assertion: true (2020-12)` — `accepted 'format-assertion: true: invalid string' though valid: false`
  - cases: format-assertion: true: invalid string (accepted)
- `optional/format-regex.json::\a is not an ECMA 262 control escape (2020-12)` — `accepted 'when used as a pattern' though valid: false`
  - cases: when used as a pattern (accepted)
- `optional/format-regex.json::Python-specific regular expression syntax is not valid ECMA 262 (2020-12)` — `accepted 'Python named group (?P<name>...) is not ECMA 262' though valid: false`
  - cases: Python named group (?P<name>...) is not ECMA 262 (accepted), Python named backreference (?P=name) is not ECMA 262 (accepted), inline comment group (?#...) is not ECMA 262 (accepted)
- … and 8 more

## Compound

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 80.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 29 | 34 | 85.3% | 34 | 85.3% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| compound/externally-tagged-union.json | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | ✅✅✅✅🙈 |
| **Total** | **4** | **1** | **0** | **0** | **0** | **0** | **0** | **0** | **5** |  |

### Failures

#### 🙈 `false_accept` (1)

- `compound/externally-tagged-union.json::a string enum sent the map form of a unit variant (2020-12)` — `accepted 'a non-member string is invalid' though valid: false`
  - cases: a non-member string is invalid (accepted), a member in map form with null is invalid (accepted), a member in map form with an empty object is invalid (accepted), a non-member in map form with null is invalid (accepted), a member wrapped in an array is invalid (accepted)

## Upcoming

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2 | 10 | 0 | 0 | 0 | 1 | 12 | 0 | 25 | 8.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 33 | 62 | 53.2% | 90 | 36.7% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| dynamicRef.json | 0 | 2 | 0 | 0 | 0 | 1 | 9 | 0 | 12 | 🙈❌❌❌🙈❌❌❌❌🦀❌❌ |
| format-date-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/dynamicRef.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| proposals/propertyDependencies/additionalProperties.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| proposals/propertyDependencies/dynamicRef.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| proposals/propertyDependencies/propertyDependencies.json | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅🙈 |
| proposals/propertyDependencies/unevaluatedProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| unevaluatedItems.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| unevaluatedProperties.json | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| **Total** | **2** | **10** | **0** | **0** | **0** | **1** | **12** | **0** | **25** |  |

### Failures

#### ❌ `generation_error` (12)

9 distinct first-line errors; most common:

- **2×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "./baseSchema": get "jsonschema://dummy/baseSchema": e…`
- **2×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- **2×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "extendible-dynamic-ref.json": get "jsonschema:…`
- **1×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "extendible-dynamic-ref.json": get "jsonschema://dummy…`
- **1×** `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "first#/$defs/stuff": get "jsonschema://dummy/first": …`

Per group:

- `dynamicRef.json::A $dynamicRef resolves to the first $dynamicAnchor still in scope that is encountered when the schema is evaluated (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- `dynamicRef.json::A $dynamicRef with intermediate scopes that don't include a matching $dynamicAnchor does not affect dynamic scope resolution (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "intermediate-scope": get "jsonschema://dummy/intermed…`
- `dynamicRef.json::An $anchor with the same name as a $dynamicAnchor is not used for dynamic scope resolution (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "list": get "jsonschema://dummy/list": external refere…`
- `dynamicRef.json::strict-tree schema, guards against misspelled properties (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "tree.json": get "jsonschema://dummy/tree.json": unsup…`
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "extendible-dynamic-ref.json": get "jsonschema://dummy…`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "extendible-dynamic-ref.json": get "jsonschema:…`
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": allOf: $ref: resolve "extendible-dynamic-ref.json": get "jsonschema:…`
- `dynamicRef.json::$dynamicRef skips over intermediate resources - direct reference (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "bar-item": $ref: resolve "item": get "jsonschema://dummy/i…`
- `dynamicRef.json::$dynamicRef avoids the root of each schema, but scopes are still registered (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "first#/$defs/stuff": get "jsonschema://dummy/first": …`
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "bar-item": $ref: resolve "bar#/$defs/item": get "jsonschem…`
- `unevaluatedItems.json::unevaluatedItems with $dynamicRef (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "./baseSchema": get "jsonschema://dummy/baseSchema": e…`
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (v1)` — `parse spec: at 1:1: parse components: schemas: "Root": resolve "#/components/schemas/Root": $ref: resolve "./baseSchema": get "jsonschema://dummy/baseSchema": e…`

#### 🦀 `compile_fail` (1)

- `dynamicRef.json::$ref to $dynamicRef finds detached $dynamicAnchor (v1)` — `g_91c5242c8f600e95/g_91c5242c8f600e95.go:62:8: undefined: Root`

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
| 278 | 18 | 2 | 0 | 0 | 26 | 447 | 0 | 771 | 36.1% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 839 | 932 | 90.0% | 3970 | 21.1% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| schemastore/a* | 36 | 0 | 0 | 0 | 0 | 1 | 87 | 0 | 124 | ❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌✅✅❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌✅✅✅✅✅❌❌❌✅❌✅✅✅✅✅❌✅❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌✅❌🦀❌❌❌❌✅❌❌❌❌✅✅✅✅✅✅❌❌❌❌❌✅✅❌❌❌❌❌✅✅✅✅❌❌❌❌❌❌❌❌❌✅✅✅❌❌❌❌✅✅✅✅✅ |
| schemastore/b* | 10 | 4 | 0 | 0 | 0 | 4 | 19 | 0 | 37 | ❌❌❌✅❌🙈🦀❌✅❌❌🦀❌🦀❌🦀✅✅✅✅✅🙈🙈✅❌🙈✅❌❌❌❌✅❌❌❌❌❌ |
| schemastore/c* | 18 | 1 | 1 | 0 | 0 | 4 | 33 | 0 | 57 | ❌❌❌❌✅❌✅❌✅❌❌❌🦀✅❌❌❌❌✅✅❌❌✅❌❌❌❌❌✅🙈✅❌🦀❌✅❌❌❌✅✅❌✅❌❌❌❌🦀❌✅✅❌✅❌🚧✅✅🦀 |
| schemastore/d* | 32 | 1 | 1 | 0 | 0 | 1 | 11 | 0 | 46 | 🦀❌❌❌🚧✅❌❌❌✅✅✅✅✅✅✅✅✅✅❌❌✅✅✅✅❌✅✅✅❌✅✅🙈✅✅✅✅✅✅✅✅❌✅✅✅✅ |
| schemastore/e* | 33 | 0 | 0 | 0 | 0 | 0 | 45 | 0 | 78 | ✅❌❌✅✅✅✅✅✅✅✅✅✅✅✅✅✅❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌✅✅✅❌❌❌✅✅✅❌❌❌✅✅✅✅❌✅❌✅✅✅✅✅✅✅❌❌❌❌❌❌❌❌ |
| schemastore/f* | 2 | 0 | 0 | 0 | 0 | 1 | 7 | 0 | 10 | 🦀❌❌✅❌✅❌❌❌❌ |
| schemastore/g* | 19 | 4 | 0 | 0 | 0 | 0 | 16 | 0 | 39 | ✅✅❌❌❌❌❌✅✅✅✅✅✅❌🙈✅✅🙈✅🙈❌✅✅✅✅❌❌✅✅🙈✅✅❌❌❌❌❌❌❌ |
| schemastore/h* | 9 | 0 | 0 | 0 | 0 | 1 | 12 | 0 | 22 | ✅✅❌❌❌✅✅✅✅❌❌✅❌❌✅❌❌🦀❌❌✅❌ |
| schemastore/i* | 3 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 5 | ✅✅❌✅❌ |
| schemastore/j* | 3 | 0 | 0 | 0 | 0 | 0 | 17 | 0 | 20 | ❌❌❌❌❌✅❌❌❌❌❌❌❌❌✅❌❌❌✅❌ |
| schemastore/k* | 1 | 1 | 0 | 0 | 0 | 0 | 11 | 0 | 13 | ❌❌❌❌❌❌❌❌🙈✅❌❌❌ |
| schemastore/l* | 9 | 0 | 0 | 0 | 0 | 0 | 14 | 0 | 23 | ✅❌❌❌❌✅❌❌❌❌❌❌✅✅❌❌✅✅✅✅❌✅❌ |
| schemastore/m* | 22 | 0 | 0 | 0 | 0 | 3 | 21 | 0 | 46 | ❌✅✅❌✅🦀🦀🦀❌❌❌✅❌✅❌✅✅❌✅✅✅✅✅✅❌✅✅✅❌✅❌✅✅❌❌✅❌✅✅❌❌❌❌❌❌❌ |
| schemastore/n* | 4 | 0 | 0 | 0 | 0 | 0 | 11 | 0 | 15 | ❌❌❌❌❌❌❌❌❌❌✅✅✅✅❌ |
| schemastore/o* | 9 | 2 | 0 | 0 | 0 | 1 | 3 | 0 | 15 | ✅✅❌✅🙈🙈✅✅🦀❌❌✅✅✅✅ |
| schemastore/p* | 17 | 1 | 0 | 0 | 0 | 2 | 29 | 0 | 49 | ❌❌❌✅✅✅✅❌✅🦀❌✅❌❌🦀✅❌❌✅❌❌✅❌❌✅✅🙈❌❌❌❌❌✅❌❌❌✅✅✅❌✅❌❌✅❌❌❌❌❌ |
| schemastore/q* | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 4 | ✅❌❌✅ |
| schemastore/r* | 6 | 0 | 0 | 0 | 0 | 2 | 12 | 0 | 20 | ✅✅❌✅❌❌✅❌❌❌✅🦀❌🦀❌❌✅❌❌❌ |
| schemastore/s* | 11 | 1 | 0 | 0 | 0 | 2 | 42 | 0 | 56 | ✅❌✅🦀❌❌❌❌❌❌❌❌❌❌❌❌❌❌❌✅❌❌❌❌❌❌❌✅❌❌❌❌❌✅❌❌❌❌✅✅❌❌✅❌🙈✅❌🦀❌❌❌❌❌✅❌✅ |
| schemastore/t* | 15 | 1 | 0 | 0 | 0 | 0 | 29 | 0 | 45 | ❌✅❌❌✅❌❌❌❌✅❌❌❌✅❌✅❌✅❌✅❌✅❌✅❌❌✅✅❌❌❌❌🙈❌✅✅❌✅❌❌✅❌❌❌❌ |
| schemastore/u* | 5 | 1 | 0 | 0 | 0 | 1 | 2 | 0 | 9 | ✅🦀❌✅✅✅🙈✅❌ |
| schemastore/v* | 3 | 0 | 0 | 0 | 0 | 2 | 10 | 0 | 15 | 🦀❌❌❌❌❌❌❌❌❌✅✅✅❌🦀 |
| schemastore/w* | 7 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 12 | ✅❌❌❌❌❌✅✅✅✅✅✅ |
| schemastore/x* | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | ❌ |
| schemastore/y* | 1 | 1 | 0 | 0 | 0 | 1 | 1 | 0 | 4 | ❌🦀✅🙈 |
| schemastore/z* | 1 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 6 | ✅❌❌❌❌❌ |
| **Total** | **278** | **18** | **2** | **0** | **0** | **26** | **447** | **0** | **771** |  |

### Failures

#### ❌ `generation_error` (447)

297 distinct first-line errors; most common:

- **30×** `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field form: item: FormItemsDef: oneOf: collect variants:…`
- **15×** `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- **13×** `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- **12×** `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: RootSum: anyOf: complex anyOf not implemented`
- **9×** `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "inlineExternalProperties": items: $ref: resolve "#/definitions/ext…`

Per group:

- `schemastore/abc-clinical-demand-forecast-1.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-clinical-demand-forecast-2.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-clinical-demand-forecast-3.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-clinical-demand-forecast-4.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-clinical-demand-forecast-5.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: ABCAnalyticsItem: on…`
- `schemastore/abc-clinical-demand-forecast-5.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: ABCAnalyticsItem: on…`
- `schemastore/abc-clinical-demand-forecast-5.2.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "clinicalDemandCalculatedForecast": $ref: resolve "#/definitions/Cl…`
- `schemastore/abc-clinical-demand-forecast-5.3.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "clinicalDemandCalculatedForecast": $ref: resolve "#/definitions/Cl…`
- `schemastore/abc-clinical-demand-forecast-6.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "clinicalDemandCalculatedForecast": $ref: resolve "#/definitions/Cl…`
- `schemastore/abc-clinical-demand-forecast-6.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `parse spec: parse components: schemas: "Root": resolve "#/components/schemas/Root": property "clinicalDemandCalculatedForecast": $ref: resolve "#/definitions/Cl…`
- `schemastore/abc-inventory-module-data-1.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field ABCTransactions: item: ABCInventoryTransaction: on…`
- `schemastore/abc-inventory-module-data-2.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field ABCTransactions: item: ABCInventoryTransaction: on…`
- `schemastore/abc-inventory-module-data-3.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field ABCInventoryEntries: pattern schema "^[a-zA-Z0-9_-…`
- `schemastore/abc-inventory-module-data-4.0.0.json::ABCInventoryModuleData JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field ABCInventoryEntries: pattern schema "^[a-zA-Z0-9_-…`
- `schemastore/abc-inventory-module-data-5.1.0.json::ABCInventoryModuleData JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field ABCInventoryEntries: pattern schema "^[a-zA-Z0-9_-…`
- `schemastore/abc-inventory-module-data-5.2.0.json::ABCInventoryModuleData JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field ABCInventoryEntries: pattern schema "^[a-zA-Z0-9_-…`
- `schemastore/abc-inventory-module-data-5.3.0.json::ABCInventoryModuleData JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field ABCInventoryEntries: pattern schema "^[a-zA-Z0-9_-…`
- `schemastore/abc-inventory-module-data-5.4.0.json::ABCInventoryModuleData JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field ABCInventoryEntries: pattern schema "^[a-zA-Z0-9_-…`
- `schemastore/abc-supply-plan-10.0.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-10.1.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-11.0.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-11.1.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-11.2.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-11.3.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-11.4.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-12.0.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-13.0.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field abcMaterialsMap: pattern schema "^\\d+$": field de…`
- `schemastore/abc-supply-plan-14.0.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field abcMaterialsMap: pattern schema "^\\d+$": field de…`
- `schemastore/abc-supply-plan-14.1.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field abcMaterialsMap: pattern schema "^\\d+$": field de…`
- `schemastore/abc-supply-plan-14.2.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field abcMaterialsMap: pattern schema "^\\d+$": field de…`
- `schemastore/abc-supply-plan-14.3.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field abcMaterialsMap: pattern schema "^\\d+$": field de…`
- `schemastore/abc-supply-plan-14.4.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field abcMaterialsMap: pattern schema "^\\d+$": field de…`
- `schemastore/abc-supply-plan-14.5.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field abcMaterialsMap: pattern schema "^\\d+$": field de…`
- `schemastore/abc-supply-plan-7.0.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-8.0.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/abc-supply-plan-9.0.0.json::ABCSupplyPlan JSON Schema (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field analytics: field items: item: RootAnalyticsItemsIt…`
- `schemastore/accelerator.json::accelerator (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field accelerator: field options: item: AcceleratorOptio…`
- `schemastore/aiconfig-1.0.json::aiconfig-1.0 (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field prompts: item: field outputs: item: Output: anyOf:…`
- `schemastore/aih-org-policy.json::AI Harness org policy (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field licenses: field disposition: object defaults not i…`
- `schemastore/aiproj-1.0.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.1.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.10.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.11.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.12.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.2.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.3.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.4.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.5.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.6.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- `schemastore/aiproj-1.7.json::aiproj (7)` — `make ir: operations: path "/": post: requestBody: contents: media: "application/json": generate schema: field BlackBoxSettings: field Authentication: RootBlackB…`
- … and 397 more

#### 🦀 `compile_fail` (26)

26 distinct first-line errors; most common:

- **1×** `g_078ef6b1b3ae3a70/g_078ef6b1b3ae3a70.go:5773:8: undefined: Root`
- **1×** `g_0b664a59b8ee77e4/g_0b664a59b8ee77e4.go:1398:8: undefined: Root`
- **1×** `g_2674212b6cace1c3/g_2674212b6cace1c3.go:1122:8: undefined: Root`
- **1×** `g_2dbe97f910b918a2/g_2dbe97f910b918a2.go:5941:8: undefined: Root`
- **1×** `g_39c96ea89e8bec36/g_39c96ea89e8bec36.go:518:9: cannot use "builtin" (untyped string constant) as []byte value in argument to e.Raw`

Per group:

- `schemastore/allstar-action.json::Allstar Action policy configuration (7)` — `g_f397ba75d54fd590/g_f397ba75d54fd590.go:553:10: s.AnyOf.encodeFields undefined (type RootSum has no field or method encodeFields)`
- `schemastore/bitrise-step.json::bitrise-step (7)` — `g_f1b8462001dad995/g_f1b8462001dad995.go:3868:8: undefined: Root`
- `schemastore/bosh-cpi-config.json::bosh-cpi-config (7)` — `g_e73130167d9e8a8f/g_e73130167d9e8a8f.go:638:8: undefined: Root`
- `schemastore/bosh-job-spec.json::BOSH Job Spec (7)` — `g_0b664a59b8ee77e4/g_0b664a59b8ee77e4.go:1398:8: undefined: Root`
- `schemastore/bosh-package-spec.json::BOSH Package Spec (7)` — `g_cd1a3523ed002254/g_cd1a3523ed002254.go:408:8: undefined: Root`
- `schemastore/chisel-slices.json::Canonical Chisel Slice Definition (7)` — `g_8a8cbb058c02d076/g_8a8cbb058c02d076.go:1443:13: undefined: validateUniqueAny`
- `schemastore/cloudfoundry-application-manifest.json::cloudfoundry-application-manifest (7)` — `g_8a52bbdb359f0811/g_8a52bbdb359f0811.go:4376:8: undefined: Root`
- `schemastore/component-detection-manifest.json::Component Detection manifest (7)` — `g_e29bfc688530d7ec/g_e29bfc688530d7ec.go:8523:8: undefined: Root`
- `schemastore/ctfd.json::ctfd (2020-12)` — `g_6d5a065deec30ff6/g_6d5a065deec30ff6.go:7079:8: undefined: Root`
- `schemastore/dart-build.json::build.yaml files (7)` — `g_6a4e33130f1cccdb/g_6a4e33130f1cccdb.go:4116:8: undefined: Root`
- `schemastore/factorial-drupal-breakpoints-css-0.2.0.json::factorial-drupal-breakpoints-css-0.2.0 (7)` — `g_5ad9f8f64ad52d96/g_5ad9f8f64ad52d96.go:1472:8: undefined: Root`
- `schemastore/httpmockrc.json::Http-mocker configuration. (7)` — `g_fb60de75406dae43/g_fb60de75406dae43.go:457:15: s.Validate.Encode undefined (type func() error has no field or method Encode)`
- `schemastore/maru-tasks.json::maru-tasks (2020-12)` — `g_5ce86c525ee8888d/g_5ce86c525ee8888d.go:4690:8: undefined: Root`
- `schemastore/mboats-config-0.1.json::mboats-config-0.1 (7)` — `g_d8ad76ba716831e5/g_d8ad76ba716831e5.go:4544:8: undefined: Root`
- `schemastore/mboats-config-0.2.json::mboats-config-0.2 (7)` — `g_fa40c0694ae109f7/g_fa40c0694ae109f7.go:4167:8: undefined: Root`
- `schemastore/one-service-descriptor-schema-0.1.json::one-service-descriptor-schema-0.1 (7)` — `g_2674212b6cace1c3/g_2674212b6cace1c3.go:1122:8: undefined: Root`
- `schemastore/partial-k2f-signatures.json::K2F Signatures v1 (2020-12)` — `g_a900c52fccb15eb4/g_a900c52fccb15eb4.go:84:9: cannot use 1 (untyped int constant) as []byte value in argument to e.Raw`
- `schemastore/petstore-v1.0.json::petstore-v1.0 (7)` — `g_078ef6b1b3ae3a70/g_078ef6b1b3ae3a70.go:5773:8: undefined: Root`
- `schemastore/resjson.json::JSON schema for Windows resource files (.resjson) (7)` — `g_9bc9ecd129a1fb26/g_9bc9ecd129a1fb26.go:245:8: undefined: Root`
- `schemastore/roomodes.json::Roo Coder Custom Modes (7)` — `g_58966febbf7eaace/g_58966febbf7eaace.go:379:9: cannot use "edit" (untyped string constant) as []byte value in argument to e.Raw`
- `schemastore/samt.json::samt (7)` — `g_d57889646b3edf79/g_d57889646b3edf79.go:663:9: cannot use "local" (untyped string constant) as []byte value in argument to e.Raw`
- `schemastore/sqlc-2.0.json::sqlc-2.0 (7)` — `g_a659867e064463f0/g_a659867e064463f0.go:949:9: cannot use "2" (untyped string constant) as []byte value in argument to e.Raw`
- `schemastore/uds-bundle.json::uds-bundle (4)` — `g_c579a97e27d97a4f/g_c579a97e27d97a4f.go:5055:8: undefined: Root`
- `schemastore/value-add-transformer.json::Kustomize ValueAddTransformer (7)` — `g_39c96ea89e8bec36/g_39c96ea89e8bec36.go:518:9: cannot use "builtin" (untyped string constant) as []byte value in argument to e.Raw`
- `schemastore/vtcfg-v19.0.0.json::VT System Configuration (7)` — `g_2dbe97f910b918a2/g_2dbe97f910b918a2.go:5941:8: undefined: Root`
- `schemastore/yamllint.json::yamllint (2020-12)` — `g_9cd3f4caad3bcb48/g_9cd3f4caad3bcb48.go:635:8: undefined: Root`

#### 🚧 `false_reject` (2)

- `schemastore/cryproj.json::CryProj schema (7)` — `test/cryproj/cryproj-52-test.json: invalid: info (invalid: guid (string: no regex match: [a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}))`
  - cases: test/cryproj/cryproj-52-test.json (rejected), test/cryproj/cryproj-53-test.json (rejected), test/cryproj/cryproj-54-test.json (rejected), test/cryproj/cryproj-55-test.json (rejected), test/cryproj/cryproj-dev-test.json (rejected), test/cryproj/cryproj-test.json (rejected)
- `schemastore/datalogic-scan2deploy-ce.json::CE-Scan2Deploy Schema (7)` — `test/datalogic-scan2deploy-ce/sample-eapfast-and-dxu-file.json: invalid: network (invalid: mode-key (string: len 0 less than minimum 5))`
  - cases: test/datalogic-scan2deploy-ce/sample-eapfast-and-dxu-file.json (rejected)

#### 🙈 `false_accept` (18)

18 distinct first-line errors; most common:

- **1×** `accepted 'negative_test/bigquery-table/range-missing-element-type.bigquery.json' though valid: false`
- **1×** `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
- **1×** `accepted 'negative_test/buf.policy/buf.policy.wrong-version.yaml' though valid: false`
- **1×** `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
- **1×** `accepted 'negative_test/cloud-run-v1/incorrect-name.yaml' though valid: false`

Per group:

- `schemastore/bigquery-table.json::bigquery-table (7)` — `accepted 'negative_test/bigquery-table/range-missing-element-type.bigquery.json' though valid: false`
  - cases: negative_test/bigquery-table/range-missing-element-type.bigquery.json (accepted)
- `schemastore/buf.gen.json::buf.gen.yaml (7)` — `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml (accepted), negative_test/buf.gen/buf.gen.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.json::buf.yaml (7)` — `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf/buf.unknown-top-level-key.yaml (accepted), negative_test/buf/buf.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.policy.json::buf.policy.yaml (7)` — `accepted 'negative_test/buf.policy/buf.policy.wrong-version.yaml' though valid: false`
  - cases: negative_test/buf.policy/buf.policy.wrong-version.yaml (accepted)
- `schemastore/cloud-run-v1.json::Cloud Run Admin API (7)` — `accepted 'negative_test/cloud-run-v1/incorrect-name.yaml' though valid: false`
  - cases: negative_test/cloud-run-v1/incorrect-name.yaml (accepted), negative_test/cloud-run-v1/incorrect-port.yaml (accepted)
- `schemastore/drupal-info.json::JSON schema for Drupal extension info file (7)` — `accepted 'negative_test/drupal-info/theme-info-wrong-library-name.yml' though valid: false`
  - cases: negative_test/drupal-info/theme-info-wrong-library-name.yml (accepted)
- `schemastore/github-cli-config.json::GitHub CLI configuration (7)` — `accepted 'negative_test/github-cli-config/unsupported-version.yml' though valid: false`
  - cases: negative_test/github-cli-config/unsupported-version.yml (accepted)
- `schemastore/github-funding.json::GitHub Funding (7)` — `accepted 'negative_test/github-funding/custom-array-bad-format.json' though valid: false`
  - cases: negative_test/github-funding/custom-array-bad-format.json (accepted), negative_test/github-funding/custom-string-bad-format.json (accepted)
- `schemastore/github-issue-forms.json::GitHub issue forms config file schema (7)` — `accepted 'negative_test/github-issue-forms/check_additionalProperties_at_attribute.json' though valid: false`
  - cases: negative_test/github-issue-forms/check_additionalProperties_at_attribute.json (accepted), negative_test/github-issue-forms/check_additionalProperties_at_body.json (accepted), negative_test/github-issue-forms/wrong_render_name.yml (accepted)
- `schemastore/global.json::JSON schema for the .NET global configuration file (7)` — `accepted 'negative_test/global/rollforward-requires-version.json' though valid: false`
  - cases: negative_test/global/rollforward-requires-version.json (accepted)
- `schemastore/kind-cluster.json::kind cluster configuration (7)` — `accepted 'negative_test/kind-cluster/invalid-kind.yaml' though valid: false`
  - cases: negative_test/kind-cluster/invalid-kind.yaml (accepted)
- `schemastore/okf-0.1.json::OKF Knowledge Graph (7)` — `accepted 'negative_test/okf-0.1/wrong-version.json' though valid: false`
  - cases: negative_test/okf-0.1/wrong-version.json (accepted)
- `schemastore/okf-0.2.json::OKF Knowledge Graph (7)` — `accepted 'negative_test/okf-0.2/wrong-version.json' though valid: false`
  - cases: negative_test/okf-0.2/wrong-version.json (accepted)
- `schemastore/powerpages.config.json::JSON schema for the Power Pages configuration file (7)` — `accepted 'negative_test/powerpages.config/angular-with-build-format.json' though valid: false`
  - cases: negative_test/powerpages.config/angular-with-build-format.json (accepted), negative_test/powerpages.config/astro-missing-build-format.json (accepted), negative_test/powerpages.config/invalid-build-format.json (accepted), negative_test/powerpages.config/missing-framework-options.json (accepted), negative_test/powerpages.config/react-with-build-format.json (accepted), negative_test/powerpages.config/unknown-astro-option.json (accepted), … and 1 more
- `schemastore/specmatic.json::Specmatic Configuration (7)` — `accepted 'negative_test/specmatic/auth-bearer-env-wrong-type.json' though valid: false`
  - cases: negative_test/specmatic/auth-bearer-env-wrong-type.json (accepted), negative_test/specmatic/auth-bearer-file-wrong-type.json (accepted), negative_test/specmatic/consumes-basepath-wrong-type.json (accepted), negative_test/specmatic/consumes-baseurl-wrong-type.json (accepted), negative_test/specmatic/consumes-host-wrong-type.json (accepted), negative_test/specmatic/consumes-object-additional-properties.json (accepted), … and 49 more
- `schemastore/ttheme-work.json::ttheme work (7)` — `accepted 'negative_test/ttheme-work/sites-without-danbooru.toml' though valid: false`
  - cases: negative_test/ttheme-work/sites-without-danbooru.toml (accepted)
- `schemastore/utam-page-object.json::UI Test Automation Model Page Object (7)` — `accepted 'negative_test/utam-page-object/invalid-element-type.utam.json' though valid: false`
  - cases: negative_test/utam-page-object/invalid-element-type.utam.json (accepted), negative_test/utam-page-object/invalid-interface-with-elements.utam.json (accepted), negative_test/utam-page-object/missing-root-selector.utam.json (accepted)
- `schemastore/youtrack-app.json::JetBrains YouTrack App Manifest Schema (7)` — `accepted 'negative_test/youtrack-app/showHeader-not-allowed-extension-point.json' though valid: false`
  - cases: negative_test/youtrack-app/showHeader-not-allowed-extension-point.json (accepted)

