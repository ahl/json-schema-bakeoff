# json-schema-to-zod 2.8.1 + zod 4.6.7

Turns a JSON Schema into a zod schema expression, so you get a static
TypeScript type and a runtime parser from one artifact. Its dispatcher keys
on `type`: a typed schema picks up bounds, lengths, patterns, enums and
`const`, while a schema without `type` becomes `z.any()` whatever else it
says. It has no `$ref` resolver. Unmaintained since March 2026; 2.8.1 is the
last release, and it runs on zod 4 here.

_generated 2026-12-09T07:12:36Z_

**173 of 540 standard groups pass (32.0%)**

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
| 173 | 339 | 25 | 3 | 0 | 0 | 0 | 0 | 540 | 32.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 1137 | 1664 | 68.3% | 1664 | 68.3% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| additionalProperties.json | 2 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 🙈🙈🙈🙈✅🙈✅🙈🙈 |
| allOf.json | 8 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 🙈🙈🙈✅✅✅✅✅✅✅✅🙈 |
| anchor-legacy.json | 0 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| anchor.json | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| anyOf.json | 5 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈✅✅✅🙈✅✅ |
| boolean_schema.json | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | ✅✅ |
| const.json | 11 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 17 | ✅🚧🚧✅✅✅🚧🚧🚧🚧✅✅✅✅✅✅✅ |
| contains.json | 5 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 🙈🙈🙈🙈🙈🙈✅✅🙈🙈🙈🙈🙈✅✅🙈✅🙈🙈🙈🙈 |
| content.json | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | ✅✅✅✅ |
| default.json | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅✅ |
| dependentRequired.json | 2 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈✅✅🙈🙈🙈🙈 |
| dependentSchemas.json | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 🙈🙈🙈🙈🙈🙈🙈🙈 |
| dynamicRef.json | 4 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 🙈🙈🙈✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅✅🙈✅🙈🙈 |
| enum.json | 12 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 17 | ✅🚧✅✅✅✅🚧✅🚧✅🚧✅🚧✅✅✅✅ |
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
| id-legacy.json | 0 | 40 | 0 | 0 | 0 | 0 | 0 | 0 | 40 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| id.json | 0 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | 25 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| if-then-else.json | 5 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 12 | ✅✅✅🙈🙈🙈✅✅🙈🚧🙈🙈 |
| infinite-loop-detection-legacy.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| infinite-loop-detection.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| items.json | 10 | 16 | 0 | 2 | 0 | 0 | 0 | 0 | 28 | 🙈🙈🙈✅🙈🙈🙈🙈🤪🤪✅✅✅✅🙈✅🙈🙈✅✅✅🙈🙈🙈🙈🙈🙈✅ |
| maxItems.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| maxLength.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| maxProperties.json | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 🙈🙈🙈 |
| maximum.json | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈🙈🙈🙈🙈 |
| minItems.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minLength.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| minimum.json | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈🙈🙈🙈🙈 |
| multipleOf.json | 2 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈🙈✅✅ |
| not.json | 7 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 9 | ✅✅✅🙈✅✅✅✅🚧 |
| oneOf.json | 6 | 0 | 4 | 1 | 0 | 0 | 0 | 0 | 11 | 🤪🚧✅✅✅✅🚧✅🚧🚧✅ |
| pattern.json | 1 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈✅🚧🚧 |
| patternProperties.json | 2 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈🙈✅✅ |
| properties.json | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈🙈✅🙈 |
| propertyNames.json | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈✅🙈🙈🙈 |
| recursiveRef.json | 1 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 🙈🙈✅🙈🙈🙈🙈🙈🙈🙈 |
| ref-legacy.json | 1 | 12 | 1 | 0 | 0 | 0 | 0 | 0 | 14 | 🙈🙈🙈🙈🙈🚧✅🙈🙈🙈🙈🙈🙈🙈 |
| ref.json | 1 | 21 | 1 | 0 | 0 | 0 | 0 | 0 | 23 | 🙈🙈🙈🙈🙈🙈🙈🙈🚧✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| required.json | 2 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 🙈✅✅🙈🙈 |
| type.json | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | ✅✅✅✅✅✅✅✅✅✅✅✅ |
| unevaluatedItems.json | 10 | 35 | 2 | 0 | 0 | 0 | 0 | 0 | 47 | ✅🙈🙈✅🙈🙈✅✅🙈🙈🙈🙈🙈🙈✅✅✅✅🙈🙈🚧🚧🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅✅🙈🙈🙈🙈 |
| unevaluatedProperties.json | 9 | 34 | 2 | 0 | 0 | 0 | 0 | 0 | 45 | ✅🙈🙈🙈🙈✅✅🙈🙈✅✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅✅🙈🙈🙈🙈🙈🙈🙈🙈🚧🚧✅✅🙈🙈🙈🙈🙈🙈 |
| uniqueItems.json | 3 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 🙈✅🙈🙈🙈🙈✅✅🙈🙈 |
| vocabulary.json | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈✅🙈✅ |
| **Total** | **173** | **339** | **25** | **3** | **0** | **0** | **0** | **0** | **540** |  |

### Failures

#### 🤪 `mixed` (3)

- `items.json::items and subitems (2019) (2019-09)` — `accepted 'too many sub-items' though valid: false`
  - cases: too many sub-items (accepted), wrong item (accepted), wrong sub-item (accepted), fewer items is valid (rejected)
- `items.json::items and subitems (7) (7)` — `accepted 'too many sub-items' though valid: false`
  - cases: too many sub-items (accepted), wrong item (accepted), wrong sub-item (accepted), fewer items is valid (rejected)
- `oneOf.json::oneOf (2020-12)` — `first oneOf valid: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: first oneOf valid (rejected), neither oneOf valid (accepted)

#### 🚧 `false_reject` (25)

21 distinct first-line errors; most common:

- **2×** `[false] is valid: ZodError: <root>: Invalid input: expected false`
- **2×** `[true] is valid: ZodError: <root>: Invalid input: expected true`
- **2×** `match the enum exactly: ZodError: <root>: Invalid input: expected [object Object]`
- **2×** `with no unevaluated items: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
- **1×** `ASCII letters match: ZodError: <root>: Invalid string: must match pattern /^\p{Letter}+$/`

Per group:

- `const.json::const with object (2020-12)` — `same object is valid: ZodError: <root>: Invalid input: expected [object Object]`
  - cases: same object is valid (rejected), same object with different property order is valid (rejected)
- `const.json::const with array (2020-12)` — `same array is valid: ZodError: <root>: Invalid input: expected [object Object]`
  - cases: same array is valid (rejected)
- `const.json::const with [false] does not match [0] (2020-12)` — `[false] is valid: ZodError: <root>: Invalid input: expected false`
  - cases: [false] is valid (rejected)
- `const.json::const with [true] does not match [1] (2020-12)` — `[true] is valid: ZodError: <root>: Invalid input: expected true`
  - cases: [true] is valid (rejected)
- `const.json::const with {"a": false} does not match {"a": 0} (2020-12)` — `{"a": false} is valid: ZodError: <root>: Invalid input: expected [object Object]`
  - cases: {"a": false} is valid (rejected)
- `const.json::const with {"a": true} does not match {"a": 1} (2020-12)` — `{"a": true} is valid: ZodError: <root>: Invalid input: expected [object Object]`
  - cases: {"a": true} is valid (rejected)
- `enum.json::heterogeneous enum validation (2020-12)` — `one of the enum is valid: ZodError: <root>: Invalid input`
  - cases: one of the enum is valid (rejected), valid object matches (rejected)
- `enum.json::enum with [false] does not match [0] (2020-12)` — `[false] is valid: ZodError: <root>: Invalid input: expected false`
  - cases: [false] is valid (rejected)
- `enum.json::enum with [true] does not match [1] (2020-12)` — `[true] is valid: ZodError: <root>: Invalid input: expected true`
  - cases: [true] is valid (rejected)
- `enum.json::enum with [0] does not match [false] (2020-12)` — `[0] is valid: ZodError: <root>: Invalid input: expected 0`
  - cases: [0] is valid (rejected), [0.0] is valid (rejected)
- `enum.json::enum with [1] does not match [true] (2020-12)` — `[1] is valid: ZodError: <root>: Invalid input: expected 1`
  - cases: [1] is valid (rejected), [1.0] is valid (rejected)
- `if-then-else.json::if appears at the end when serialized (keyword processing sequence) (2020-12)` — `other redirects to else and passes: Cannot read properties of undefined (reading 'forEach')`
  - cases: other redirects to else and passes (rejected)
- `not.json::collect annotations inside a 'not', even if collection is disabled (2020-12)` — `unevaluated property: ZodError: <root>: Invalid input: Should NOT be valid against schema`
  - cases: unevaluated property (rejected)
- `oneOf.json::oneOf with base schema (2020-12)` — `one oneOf valid: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: one oneOf valid (rejected)
- `oneOf.json::oneOf complex types (2020-12)` — `first oneOf valid (complex): ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: first oneOf valid (complex) (rejected), second oneOf valid (complex) (rejected)
- `oneOf.json::oneOf with required (2020-12)` — `first valid - valid: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: first valid - valid (rejected), second valid - valid (rejected)
- `oneOf.json::oneOf with missing optional property (2020-12)` — `first oneOf valid: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: first oneOf valid (rejected), second oneOf valid (rejected)
- `pattern.json::pattern with Unicode property escape requires unicode mode (2020-12)` — `ASCII letters match: ZodError: <root>: Invalid string: must match pattern /^\p{Letter}+$/`
  - cases: ASCII letters match (rejected), Non-ASCII letters match (rejected)
- `pattern.json::pattern with Unicode property escape (2020-12)` — `a valid case with a Unicode letter: ZodError: <root>: Invalid string: must match pattern /^\p{Letter}+$/`
  - cases: a valid case with a Unicode letter (rejected), another valid case with multiple Unicode letters (rejected)
- `ref-legacy.json::naive replacement of $ref with its destination is not correct (7)` — `match the enum exactly: ZodError: <root>: Invalid input: expected [object Object]`
  - cases: match the enum exactly (rejected)
- `ref.json::naive replacement of $ref with its destination is not correct (2020-12)` — `match the enum exactly: ZodError: <root>: Invalid input: expected [object Object]`
  - cases: match the enum exactly (rejected)
- `unevaluatedItems.json::unevaluatedItems with oneOf (prefixItems) (2020-12)` — `with no unevaluated items: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: with no unevaluated items (rejected)
- `unevaluatedItems.json::unevaluatedItems with oneOf (2019-09)` — `with no unevaluated items: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: with no unevaluated items (rejected)
- `unevaluatedProperties.json::unevaluatedProperties + ref inside allOf / oneOf (2020-12)` — `a and x are valid: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: a and x are valid (rejected), a and y are valid (rejected), a and b and x are valid (rejected), a and b and y are valid (rejected)
- `unevaluatedProperties.json::dynamic evaluation inside nested refs (2020-12)` — `a is valid: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: a is valid (rejected), b is valid (rejected), c is valid (rejected), d is valid (rejected), xx is valid (rejected), xx + foox is valid (rejected), … and 2 more

#### 🙈 `false_accept` (339)

153 distinct first-line errors; most common:

- **21×** `accepted 'a non-string is invalid' though valid: false`
- **15×** `accepted 'non-number is invalid' though valid: false`
- **14×** `accepted 'with unevaluated items' though valid: false`
- **13×** `accepted 'mismatch' though valid: false`
- **11×** `accepted 'with unevaluated properties' though valid: false`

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
- `allOf.json::allOf combined with anyOf, oneOf (2020-12)` — `accepted 'allOf: false, anyOf: false, oneOf: false' though valid: false`
  - cases: allOf: false, anyOf: false, oneOf: false (accepted), allOf: false, anyOf: false, oneOf: true (accepted), allOf: false, anyOf: true, oneOf: false (accepted), allOf: false, anyOf: true, oneOf: true (accepted), allOf: true, anyOf: false, oneOf: false (accepted), allOf: true, anyOf: false, oneOf: true (accepted), … and 1 more
- `anchor-legacy.json::Location-independent identifier (7)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor-legacy.json::Location-independent identifier (id) (4)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (7)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor-legacy.json::Location-independent identifier with base URI change in subschema (id) (4)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor-legacy.json::Reference an anchor with a non-relative URI (7)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor-legacy.json::Reference an anchor with a non-relative URI (id) (4)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor-legacy.json::URN base URI with URN and anchor ref (7)` — `accepted 'a non-string is invalid' though valid: false`
  - cases: a non-string is invalid (accepted)
- `anchor-legacy.json::URN base URI with URN and anchor ref (id) (4)` — `accepted 'a non-string is invalid' though valid: false`
  - cases: a non-string is invalid (accepted)
- `anchor-legacy.json::anchor within remote ref (7)` — `accepted 'remote anchor invalid' though valid: false`
  - cases: remote anchor invalid (accepted)
- `anchor-legacy.json::anchor within remote ref (id) (4)` — `accepted 'remote anchor invalid' though valid: false`
  - cases: remote anchor invalid (accepted)
- `anchor-legacy.json::Location-independent identifier in remote ref (7)` — `accepted 'string is invalid' though valid: false`
  - cases: string is invalid (accepted)
- `anchor-legacy.json::Location-independent identifier in remote ref (id) (4)` — `accepted 'string is invalid' though valid: false`
  - cases: string is invalid (accepted)
- `anchor-legacy.json::$ref to $ref finds detached $anchor (7)` — `accepted 'non-number is invalid' though valid: false`
  - cases: non-number is invalid (accepted)
- `anchor-legacy.json::$ref to $ref finds detached $anchor (id) (4)` — `accepted 'non-number is invalid' though valid: false`
  - cases: non-number is invalid (accepted)
- `anchor.json::Location-independent identifier (2020-12)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor.json::Location-independent identifier with absolute URI (2020-12)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor.json::Location-independent identifier with base URI change in subschema (2020-12)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor.json::same $anchor with different base uri (2020-12)` — `accepted '$ref does not resolve to /$defs/A/allOf/0' though valid: false`
  - cases: $ref does not resolve to /$defs/A/allOf/0 (accepted)
- `anchor.json::Reference an anchor with a non-relative URI (2020-12)` — `accepted 'mismatch' though valid: false`
  - cases: mismatch (accepted)
- `anchor.json::URN base URI with URN and anchor ref (2020-12)` — `accepted 'a non-string is invalid' though valid: false`
  - cases: a non-string is invalid (accepted)
- `anchor.json::anchor within remote ref (2020-12)` — `accepted 'remote anchor invalid' though valid: false`
  - cases: remote anchor invalid (accepted)
- `anchor.json::Location-independent identifier in remote ref (2020-12)` — `accepted 'string is invalid' though valid: false`
  - cases: string is invalid (accepted)
- `anchor.json::$ref to $ref finds detached $anchor (2020-12)` — `accepted 'non-number is invalid' though valid: false`
  - cases: non-number is invalid (accepted)
- `anyOf.json::anyOf (2020-12)` — `accepted 'neither anyOf valid' though valid: false`
  - cases: neither anyOf valid (accepted)
- `anyOf.json::anyOf with base schema (2020-12)` — `accepted 'mismatch base schema' though valid: false`
  - cases: mismatch base schema (accepted), both anyOf invalid (accepted)
- `anyOf.json::anyOf complex types (2020-12)` — `accepted 'neither anyOf valid (complex)' though valid: false`
  - cases: neither anyOf valid (complex) (accepted)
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
- … and 289 more

## Optional

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 22 | 71 | 5 | 0 | 0 | 0 | 0 | 0 | 98 | 22.4% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 432 | 1006 | 42.9% | 1006 | 42.9% |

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
| optional/bignum.json | 2 | 10 | 2 | 0 | 0 | 0 | 0 | 0 | 14 | 🚧✅✅🙈🙈🙈🙈🙈🙈🙈🙈🚧🙈🙈 |
| optional/content.json | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 🙈🙈🙈 |
| optional/cross-draft.json | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈🙈✅✅ |
| optional/dependencies-compatibility.json | 1 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 🙈✅🙈🙈🙈🙈🙈 |
| optional/dynamicRef.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/ecmascript-regex.json | 13 | 5 | 2 | 0 | 0 | 0 | 0 | 0 | 20 | ✅✅✅✅✅✅✅✅✅✅🙈🙈🙈🙈🙈🚧✅✅✅🚧 |
| optional/float-overflow.json | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 🚧 |
| optional/format-assertion.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| optional/format-regex.json | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 🙈🙈🙈✅✅✅ |
| optional/format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/non-bmp-regex.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| optional/non-schemas.json | 0 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈 |
| optional/zero-terminated-floats.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| **Total** | **22** | **71** | **5** | **0** | **0** | **0** | **0** | **0** | **98** |  |

### Failures

#### 🚧 `false_reject` (5)

- `optional/bignum.json::integer (2020-12)` — `a bignum is an integer: ZodError: <root>: Too big: expected int to be <=9007199254740991`
  - cases: a bignum is an integer (rejected), a negative bignum is an integer (rejected)
- `optional/bignum.json::all integers are multiples of 0.5, if overflow is handled (2020-12)` — `valid if optional overflow handling is implemented: ZodError: <root>: Invalid number: must be a multiple of 0.5`
  - cases: valid if optional overflow handling is implemented (rejected)
- `optional/ecmascript-regex.json::patterns always use unicode semantics with patternProperties (2020-12)` — `ascii character in json string: ZodError: l'ecole: Invalid input: must match catchall schema`
  - cases: ascii character in json string (rejected), literal unicode character in json string (rejected), unicode character in hex format in string (rejected)
- `optional/ecmascript-regex.json::patternProperties with non-ASCII digits (2020-12)` — `ascii digits: ZodError: 42: Invalid input: must match catchall schema`
  - cases: ascii digits (rejected), non-ascii digits (BENGALI DIGIT FOUR, BENGALI DIGIT TWO) (rejected)
- `optional/float-overflow.json::all integers are multiples of 0.5, if overflow is handled (2020-12)` — `valid if optional overflow handling is implemented: ZodError: <root>: Invalid number: must be a multiple of 0.5`
  - cases: valid if optional overflow handling is implemented (rejected)

#### 🙈 `false_accept` (71)

58 distinct first-line errors; most common:

- **5×** `accepted 'mismatch' though valid: false`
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
- `optional/cross-draft.json::refs to future drafts are processed as future drafts (2020) (2019-09)` — `accepted 'first item not a string is invalid' though valid: false`
  - cases: first item not a string is invalid (accepted)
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
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (2020) (2020-12)` — `accepted 'string property fails' though valid: false`
  - cases: string property fails (accepted)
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
- … and 21 more

## Compound

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 80.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 33 | 34 | 97.1% | 34 | 97.1% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| compound/externally-tagged-union.json | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | ✅🙈✅✅✅ |
| **Total** | **4** | **1** | **0** | **0** | **0** | **0** | **0** | **0** | **5** |  |

### Failures

#### 🙈 `false_accept` (1)

- `compound/externally-tagged-union.json::oneOf of objects with one required key each, payloads by $ref (2020-12)` — `accepted 'a non-number radius is invalid' though valid: false`
  - cases: a non-number radius is invalid (accepted)

## Upcoming

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3 | 22 | 0 | 0 | 0 | 0 | 0 | 0 | 25 | 12.0% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 46 | 90 | 51.1% | 90 | 51.1% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| dynamicRef.json | 1 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 🙈🙈🙈✅🙈🙈🙈🙈🙈🙈🙈🙈 |
| format-date-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| format-time.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| optional/dynamicRef.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| proposals/propertyDependencies/additionalProperties.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| proposals/propertyDependencies/dynamicRef.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| proposals/propertyDependencies/propertyDependencies.json | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | ✅✅🙈 |
| proposals/propertyDependencies/unevaluatedProperties.json | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 🙈🙈 |
| unevaluatedItems.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| unevaluatedProperties.json | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 🙈 |
| **Total** | **3** | **22** | **0** | **0** | **0** | **0** | **0** | **0** | **25** |  |

### Failures

#### 🙈 `false_accept` (22)

17 distinct first-line errors; most common:

- **3×** `accepted 'An array containing non-strings is invalid' though valid: false`
- **3×** `accepted 'incorrect parent schema' though valid: false`
- **2×** `accepted 'string property fails' though valid: false`
- **1×** `accepted 'a leap second is not a valid time' though valid: false`
- **1×** `accepted 'additionalProperties doesn't consider propertyDependencies properties' though valid: false`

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
- `dynamicRef.json::tests for implementation dynamic anchor and reference link (v1)` — `accepted 'incorrect parent schema' though valid: false`
  - cases: incorrect parent schema (accepted), incorrect extended schema (accepted)
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $defs first (v1)` — `accepted 'incorrect parent schema' though valid: false`
  - cases: incorrect parent schema (accepted), incorrect extended schema (accepted)
- `dynamicRef.json::$ref and $dynamicAnchor are independent of order - $ref first (v1)` — `accepted 'incorrect parent schema' though valid: false`
  - cases: incorrect parent schema (accepted), incorrect extended schema (accepted)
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
- `optional/dynamicRef.json::$dynamicRef skips over intermediate resources - pointer reference across resource boundary (v1)` — `accepted 'string property fails' though valid: false`
  - cases: string property fails (accepted)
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
- `unevaluatedItems.json::unevaluatedItems with $dynamicRef (v1)` — `accepted 'with unevaluated items' though valid: false`
  - cases: with unevaluated items (accepted)
- `unevaluatedProperties.json::unevaluatedProperties with $dynamicRef (v1)` — `accepted 'with unevaluated properties' though valid: false`
  - cases: with unevaluated properties (accepted)

## SchemaStore

| ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Pass rate |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 545 | 172 | 41 | 13 | 0 | 0 | 0 | 0 | 771 | 70.7% |

### Per-case match rate

| Matched | Reached run | Rate (reached) | Total cases | Rate (all) |
|---:|---:|---:|---:|---:|
| 2788 | 3970 | 70.2% | 3970 | 70.2% |

### Chart

| File | ✅ | 🙈 | 🚧 | 🤪 | 💀 | 🦀 | ❌ | 🤯 | Total | Per group |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| schemastore/a* | 74 | 41 | 8 | 1 | 0 | 0 | 0 | 0 | 124 | 🙈🙈🙈🙈✅✅✅✅✅🙈✅✅✅✅✅✅✅✅✅🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈🙈✅🙈🙈🤪✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅🚧🚧🚧✅✅✅✅✅✅✅🙈✅🙈✅✅✅✅✅✅✅✅✅✅🙈✅✅✅🚧🙈✅🚧🚧🙈🙈✅✅✅🙈🙈✅🙈✅🙈✅🚧🚧✅✅✅✅✅✅✅✅✅✅✅✅ |
| schemastore/b* | 23 | 12 | 2 | 0 | 0 | 0 | 0 | 0 | 37 | 🙈✅✅✅🙈🙈✅✅🙈🚧✅✅🙈✅🙈✅✅✅✅✅✅🙈🙈✅✅✅✅🙈✅✅🚧✅✅✅🙈🙈🙈 |
| schemastore/c* | 40 | 16 | 0 | 1 | 0 | 0 | 0 | 0 | 57 | 🙈✅✅🙈✅✅✅✅✅🙈🙈🙈✅✅🙈✅🙈✅✅✅✅✅✅🙈✅✅✅🙈✅🙈✅🙈✅✅✅🙈🙈🤪🙈✅✅✅✅✅✅🙈✅✅✅✅✅✅🙈✅✅✅✅ |
| schemastore/d* | 39 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 46 | ✅✅🙈✅✅✅✅🙈🙈✅✅✅✅✅✅✅✅✅✅✅✅🙈✅✅✅✅🙈✅✅🚧✅✅🙈✅✅✅✅✅✅✅✅✅✅✅✅✅ |
| schemastore/e* | 52 | 26 | 0 | 0 | 0 | 0 | 0 | 0 | 78 | ✅✅✅✅🙈✅✅✅✅✅✅✅✅✅🙈🙈🙈🙈🙈🙈🙈🙈🙈✅✅✅🙈🙈🙈✅✅✅🙈🙈🙈🙈🙈🙈✅✅✅✅✅✅✅✅✅🙈🙈🙈✅✅✅🙈🙈🙈✅✅✅✅✅🙈✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅ |
| schemastore/f* | 5 | 3 | 2 | 0 | 0 | 0 | 0 | 0 | 10 | ✅✅✅✅🚧🚧🙈🙈🙈✅ |
| schemastore/g* | 29 | 6 | 2 | 2 | 0 | 0 | 0 | 0 | 39 | ✅✅✅✅✅✅✅✅✅✅🙈✅✅🚧✅🙈✅🙈✅🤪🤪✅✅✅✅🚧🙈✅✅🙈✅✅🙈✅✅✅✅✅✅ |
| schemastore/h* | 19 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 22 | ✅✅✅✅✅✅✅✅✅🙈🙈✅✅✅✅🚧✅✅✅✅✅✅ |
| schemastore/i* | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | ✅✅✅✅🙈 |
| schemastore/j* | 14 | 4 | 2 | 0 | 0 | 0 | 0 | 0 | 20 | 🙈✅✅✅🙈✅✅✅✅✅✅🚧🚧✅✅✅🙈✅✅🙈 |
| schemastore/k* | 11 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | ✅✅✅✅✅✅✅✅🙈✅✅✅🙈 |
| schemastore/l* | 20 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 23 | ✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅🙈🙈✅✅🙈✅✅✅ |
| schemastore/m* | 35 | 7 | 3 | 1 | 0 | 0 | 0 | 0 | 46 | 🤪🚧🙈✅✅🙈✅✅✅✅✅✅🙈✅✅✅✅🚧✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅🙈🙈✅✅✅🙈🙈🚧✅✅✅ |
| schemastore/n* | 12 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 15 | ✅🙈✅✅✅✅✅✅🚧🚧✅✅✅✅✅ |
| schemastore/o* | 13 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 15 | ✅✅✅✅✅✅✅✅✅🤪🚧✅✅✅✅ |
| schemastore/p* | 32 | 10 | 3 | 4 | 0 | 0 | 0 | 0 | 49 | 🤪✅✅🙈🙈🙈✅✅✅✅✅✅🙈✅✅✅✅🚧✅✅🤪✅🙈✅✅✅🙈🙈✅✅✅✅✅✅🙈🚧🚧✅✅✅✅🤪✅✅🙈🙈✅✅🤪 |
| schemastore/q* | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | ✅🙈✅✅ |
| schemastore/r* | 16 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 20 | ✅✅✅✅✅✅✅✅🚧🚧✅✅✅✅🙈✅✅✅✅🙈 |
| schemastore/s* | 47 | 6 | 3 | 0 | 0 | 0 | 0 | 0 | 56 | ✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅✅🚧🙈🚧✅✅✅✅🙈✅✅✅🙈✅🚧✅✅✅✅✅✅🙈✅✅✅✅✅✅🙈🙈✅✅✅ |
| schemastore/t* | 31 | 8 | 3 | 3 | 0 | 0 | 0 | 0 | 45 | ✅✅✅🚧✅✅🙈🙈🙈✅✅✅✅✅🚧✅✅✅✅✅🚧✅✅✅✅🙈✅✅✅✅🙈🤪🤪✅✅✅🙈✅✅🤪✅✅🙈✅🙈 |
| schemastore/u* | 5 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 9 | ✅🙈🙈✅✅✅🙈✅🚧 |
| schemastore/v* | 12 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 15 | 🙈✅✅✅✅✅🙈✅✅🚧✅✅✅✅✅ |
| schemastore/w* | 8 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 12 | 🙈✅🙈✅🙈🚧✅✅✅✅✅✅ |
| schemastore/x* | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 🚧 |
| schemastore/y* | 1 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 4 | 🙈🚧✅🙈 |
| schemastore/z* | 0 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 6 | 🚧🙈🙈🙈🙈🙈 |
| **Total** | **545** | **172** | **41** | **13** | **0** | **0** | **0** | **0** | **771** |  |

### Failures

#### 🤪 `mixed` (13)

13 distinct first-line errors; most common:

- **1×** `test/actionlint/null-values.yaml: ZodError: config-variables: Invalid input: Should pass single schema. Passed 2; self-hosted-runner: Invalid input: Should pass…`
- **1×** `test/codex-plugin-manifest/inline-mcp.json: ZodError: mcpServers: Invalid input: Should pass single schema. Passed 2`
- **1×** `test/github-issue-forms/official-example.json: ZodError: assignees: Invalid input: Should pass single schema. Passed 2`
- **1×** `test/github-pages-jekyll/remote-theme.yml: ZodError: theme: Invalid input: Should pass single schema. Passed 2`
- **1×** `test/madge/permissive.json: ZodError: detectiveOptions: Invalid input: Should pass single schema. Passed 2; graphVizOptions: Invalid input: Should pass single s…`

Per group:

- `schemastore/actionlint.json::actionlint configuration (7)` — `test/actionlint/null-values.yaml: ZodError: config-variables: Invalid input: Should pass single schema. Passed 2; self-hosted-runner: Invalid input: Should pass…`
  - cases: test/actionlint/null-values.yaml (rejected), negative_test/actionlint/invalid-ignore-shape.yaml (accepted), negative_test/actionlint/unknown-path-key.yaml (accepted)
- `schemastore/codex-plugin-manifest.json::Codex plugin manifest (7)` — `test/codex-plugin-manifest/inline-mcp.json: ZodError: mcpServers: Invalid input: Should pass single schema. Passed 2`
  - cases: test/codex-plugin-manifest/inline-mcp.json (rejected), negative_test/codex-plugin-manifest/invalid-logo-dark-type.json (accepted), negative_test/codex-plugin-manifest/remote-logo-url-dark.json (accepted)
- `schemastore/github-issue-forms.json::GitHub issue forms config file schema (7)` — `test/github-issue-forms/official-example.json: ZodError: assignees: Invalid input: Should pass single schema. Passed 2`
  - cases: test/github-issue-forms/official-example.json (rejected), test/github-issue-forms/official-example_3.yml (rejected), negative_test/github-issue-forms/check_additionalProperties_at_attribute.json (accepted), negative_test/github-issue-forms/check_additionalProperties_at_body.json (accepted), negative_test/github-issue-forms/check_unknown_type.json (accepted), negative_test/github-issue-forms/wrong_render_name.yml (accepted)
- `schemastore/github-pages-jekyll.json::GitHub Pages Jekyll config schema (7)` — `test/github-pages-jekyll/remote-theme.yml: ZodError: theme: Invalid input: Should pass single schema. Passed 2`
  - cases: test/github-pages-jekyll/remote-theme.yml (rejected), negative_test/github-pages-jekyll/unsupported-plugin.yml (accepted), negative_test/github-pages-jekyll/unsupported-theme.yml (accepted)
- `schemastore/madge.json::Madge configuration (7)` — `test/madge/permissive.json: ZodError: detectiveOptions: Invalid input: Should pass single schema. Passed 2; graphVizOptions: Invalid input: Should pass single s…`
  - cases: test/madge/permissive.json (rejected), negative_test/madge/detective-options-wrong-type.json (accepted), negative_test/madge/exclude-regexp-invalid.json (accepted), negative_test/madge/graphviz-options-wrong-type.json (accepted)
- `schemastore/openhab-5.1.json::openHAB 5.1 (2020-12)` — `test/openhab-5.1/documentation_tests.yml: ZodError: items.FullItem: Invalid input: Should NOT be valid against schema; items.GroupFuncWithParameters: Invalid in…`
  - cases: test/openhab-5.1/documentation_tests.yml (rejected), negative_test/openhab-5.1/004_thing_channel_dimension.yml (accepted), negative_test/openhab-5.1/005_thing_channel_type_invalid1.yml (accepted), negative_test/openhab-5.1/006_thing_channel_type_invalid2.yml (accepted), negative_test/openhab-5.1/007_thing_channel_type_invalid3.yml (accepted)
- `schemastore/package.json::JSON schema for NPM package.json files (7)` — `test/package/custom-condition-names.json: ZodError: exports: Invalid input: Should pass single schema. Passed 3`
  - cases: test/package/custom-condition-names.json (rejected), test/package/devEngines.json (rejected), test/package/empty-exports.json (rejected), test/package/exports-test.json (rejected), test/package/exports-test2.json (rejected), test/package/exports-test3.json (rejected), … and 20 more
- `schemastore/pnpm-workspace.json::pnpm Workspace Specification (7)` — `test/pnpm-workspace/pnpm-workspace.yaml: ZodError: include.../pnpm-settings.yml: Invalid input: Key matching regex /../pnpm-settings.yml/ must match schema; inc…`
  - cases: test/pnpm-workspace/pnpm-workspace.yaml (rejected), negative_test/pnpm-workspace/include-config-dependency-wildcard.yaml (accepted), negative_test/pnpm-workspace/include-delegation-type.yaml (accepted), negative_test/pnpm-workspace/virtual-store-type-env-empty.yaml (accepted), negative_test/pnpm-workspace/virtual-store-type-env-unbraced.yaml (accepted), negative_test/pnpm-workspace/virtual-store-type-unknown.yaml (accepted)
- `schemastore/publiccode.json::JSON schema for publiccode.yml (7)` — `test/publiccode/deprecated-keys.json: ZodError: intendedAudience.countries.0: Invalid input: Should pass single schema. Passed 2; intendedAudience.countries.1: …`
  - cases: test/publiccode/deprecated-keys.json (rejected), test/publiccode/extended.json (rejected), negative_test/publiccode/contract-without-contractors.json (accepted), negative_test/publiccode/contractors-with-community-maintenance.json (accepted), negative_test/publiccode/funding-organisation-without-name.json (accepted)
- `schemastore/pyproject.json::JSON schema for Python project metadata and configuration (7)` — `test/pyproject/01-setuptools.toml: ZodError: project.name: Invalid input: Should NOT be valid against schema; project.readme: Invalid input: Should pass single …`
  - cases: test/pyproject/01-setuptools.toml (rejected), test/pyproject/02-setuptools.toml (rejected), test/pyproject/03-setuptools.toml (rejected), test/pyproject/04-setuptools.toml (rejected), test/pyproject/05-setuptools.toml (rejected), test/pyproject/06-setuptools.toml (rejected), … and 64 more
- `schemastore/ttheme-palette.json::ttheme palette (7)` — `test/ttheme-palette/gojo.toml: ZodError: subject: Invalid input: Should NOT be valid against schema`
  - cases: test/ttheme-palette/gojo.toml (rejected), test/ttheme-palette/rasis.toml (rejected), test/ttheme-palette/rei-copy.toml (rejected), test/ttheme-palette/with-extras.toml (rejected), negative_test/ttheme-palette/uppercase-color.toml (accepted)
- `schemastore/ttheme-work.json::ttheme work (7)` — `test/ttheme-work/evangelion.toml: ZodError: lead: Invalid input: Should NOT be valid against schema`
  - cases: test/ttheme-work/evangelion.toml (rejected), negative_test/ttheme-work/danbooru-with-a-space.toml (accepted), negative_test/ttheme-work/sites-without-danbooru.toml (accepted)
- `schemastore/typo3-rte-preset.json::TYPO3 CKEditor preset (7)` — `test/typo3-rte-preset/MySitepackage.yaml: ZodError: <root>: Invalid input`
  - cases: test/typo3-rte-preset/MySitepackage.yaml (rejected), negative_test/typo3-rte-preset/toolbar-group-missing-items.yaml (accepted)

#### 🚧 `false_reject` (41)

41 distinct first-line errors; most common:

- **1×** `test/airlock-microgateway-3.0/config.json: ZodError: apps.0.mappings.0.entry_path: Invalid input; apps.0.virtual_host: Invalid input; session: Invalid input`
- **1×** `test/airlock-microgateway-3.1/config.json: ZodError: apps.0.mappings.0.entry_path: Invalid input; apps.0.virtual_host: Invalid input; session: Invalid input`
- **1×** `test/airlock-microgateway-3.2/config.json: ZodError: apps.0.mappings.0.entry_path: Invalid input; apps.0.virtual_host: Invalid input; session: Invalid input`
- **1×** `test/artifacthub-repo/full.json: ZodError: repositoryID: Invalid UUID`
- **1×** `test/aspire-8.0/AWS.json: ZodError: resources.AspireSampleDevResources: Invalid input: Should pass single schema. Passed 4; resources.Frontend: Invalid input: S…`

Per group:

- `schemastore/airlock-microgateway-3.0.json::airlock-microgateway-3.0 (7)` — `test/airlock-microgateway-3.0/config.json: ZodError: apps.0.mappings.0.entry_path: Invalid input; apps.0.virtual_host: Invalid input; session: Invalid input`
  - cases: test/airlock-microgateway-3.0/config.json (rejected)
- `schemastore/airlock-microgateway-3.1.json::airlock-microgateway-3.1 (7)` — `test/airlock-microgateway-3.1/config.json: ZodError: apps.0.mappings.0.entry_path: Invalid input; apps.0.virtual_host: Invalid input; session: Invalid input`
  - cases: test/airlock-microgateway-3.1/config.json (rejected)
- `schemastore/airlock-microgateway-3.2.json::airlock-microgateway-3.2 (7)` — `test/airlock-microgateway-3.2/config.json: ZodError: apps.0.mappings.0.entry_path: Invalid input; apps.0.virtual_host: Invalid input; session: Invalid input`
  - cases: test/airlock-microgateway-3.2/config.json (rejected)
- `schemastore/artifacthub-repo.json::An Artifact Hub config file (7)` — `test/artifacthub-repo/full.json: ZodError: repositoryID: Invalid UUID`
  - cases: test/artifacthub-repo/full.json (rejected), test/artifacthub-repo/repositoryID.json (rejected)
- `schemastore/aspire-8.0.json::aspire-8.0 (7)` — `test/aspire-8.0/AWS.json: ZodError: resources.AspireSampleDevResources: Invalid input: Should pass single schema. Passed 4; resources.Frontend: Invalid input: S…`
  - cases: test/aspire-8.0/AWS.json (rejected), test/aspire-8.0/AspireEventHub.json (rejected), test/aspire-8.0/AspireTestProject.json (rejected), test/aspire-8.0/AzureContainerApps.json (rejected), test/aspire-8.0/AzureFunctionsEndToEnd.json (rejected), test/aspire-8.0/AzureSearch.json (rejected), … and 61 more
- `schemastore/assetlinks.json::Google Digital Assetlinks (7)` — `test/assetlinks/assetlinks.json: ZodError: 0.target: Invalid input: Should pass single schema. Passed 2; 1.target: Invalid input: Should pass single schema. Pas…`
  - cases: test/assetlinks/assetlinks.json (rejected)
- `schemastore/azure-deviceupdate-update-manifest-4.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `test/azure-deviceupdate-update-manifest-4/full-updatemanifest.json: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: test/azure-deviceupdate-update-manifest-4/full-updatemanifest.json (rejected), test/azure-deviceupdate-update-manifest-4/mini-updatemanifest.json (rejected)
- `schemastore/azure-deviceupdate-update-manifest-5.json::JSON Schema for Azure Device Update for IoT Hub 'Update Manifest' version 4.0 (7)` — `test/azure-deviceupdate-update-manifest-5/full-updatemanifest.json: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: test/azure-deviceupdate-update-manifest-5/full-updatemanifest.json (rejected), test/azure-deviceupdate-update-manifest-5/mini-updatemanifest.json (rejected)
- `schemastore/bootstraprc.json::JSON schema for Webpack's bootstrap-loader configuration file (7)` — `test/bootstraprc/bootstraprc-test.json: ZodError: <root>: Invalid input`
  - cases: test/bootstraprc/bootstraprc-test.json (rejected), test/bootstraprc/bootstraprc-test2.json (rejected), test/bootstraprc/bootstraprc-test3.json (rejected)
- `schemastore/bunfig.json::Bun configuration (7)` — `test/bunfig/bunfig-variants.toml: ZodError: serve.static.env: Invalid input: Should pass single schema. Passed 2`
  - cases: test/bunfig/bunfig-variants.toml (rejected)
- `schemastore/drone.json::Drone CI configuration file (7)` — `test/drone/environment_boolean_value.yml: ZodError: <root>: Invalid input: Should pass single schema. Passed 3`
  - cases: test/drone/environment_boolean_value.yml (rejected), test/drone/kubernetes.json (rejected), test/drone/kubernetes_volumes.yaml (rejected), test/drone/secret.json (rejected), test/drone/secret_vault.json (rejected), test/drone/template.json (rejected), … and 2 more
- `schemastore/flatpak-manifest.json::flatpak-builder manifest (7)` — `test/flatpak-manifest/com.example.MyApp.json: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: test/flatpak-manifest/com.example.MyApp.json (rejected), test/flatpak-manifest/com.example.ProprietaryApp.json (rejected), test/flatpak-manifest/org.example.LegacyApp.json (rejected), test/flatpak-manifest/org.example.Sdk.json (rejected)
- `schemastore/fly.json::Fly.io config schema (fly.toml) (7)` — `test/fly/fly.json: ZodError: metrics: Invalid input: Should pass single schema. Passed 2; mounts: Invalid input: Should pass single schema. Passed 2; services: …`
  - cases: test/fly/fly.json (rejected)
- `schemastore/github-action.json::github-action (7)` — `test/github-action/composite-run-steps.json: ZodError: runs: Invalid input: Should pass single schema. Passed 3`
  - cases: test/github-action/composite-run-steps.json (rejected), test/github-action/docker.json (rejected), test/github-action/javascript.json (rejected), test/github-action/output-id-runs.json (rejected), test/github-action/outputs-empty.json (rejected)
- `schemastore/github-workflow.json::github-workflow (7)` — `test/github-workflow/1162.yaml: ZodError: jobs.check_run: Invalid input: Should pass single schema. Passed 2; jobs.check_run: Invalid input: Key matching regex …`
  - cases: test/github-workflow/1162.yaml (rejected), test/github-workflow/1567.yaml (rejected), test/github-workflow/2579-1.yaml (rejected), test/github-workflow/2579-2.yaml (rejected), test/github-workflow/918.yaml (rejected), test/github-workflow/919.yaml (rejected), … and 38 more
- `schemastore/host.json::JSON schema for Azure Functions host.json files (7)` — `test/host/host.v1.json: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: test/host/host.v1.json (rejected), test/host/host.v2.json (rejected), test/host/host.v2.servicebus-v5.json (rejected)
- `schemastore/jscpd.json::jscpd (7)` — `test/jscpd/jscpd-current.json: ZodError: format: Invalid input: Should pass single schema. Passed 2`
  - cases: test/jscpd/jscpd-current.json (rejected), test/jscpd/jscpd.json (rejected)
- `schemastore/jscsrc.json::JSON schema for JSCS configuration files (7)` — `test/jscsrc/jscsrc-test.json: ZodError: disallowDanglingUnderscores: Invalid input: Should pass single schema. Passed 2; disallowEmptyBlocks: Invalid input: Sho…`
  - cases: test/jscsrc/jscsrc-test.json (rejected)
- `schemastore/maestro-flow.json::Maestro Flow (7)` — `test/maestro-flow/flow-commands.yaml: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: test/maestro-flow/flow-commands.yaml (rejected), test/maestro-flow/flow-control.yaml (rejected), test/maestro-flow/flow-device-and-media.yaml (rejected), test/maestro-flow/flow-header.yaml (rejected), test/maestro-flow/flow-hooks.yaml (rejected), test/maestro-flow/flow-login-helper.yaml (rejected), … and 2 more
- `schemastore/minecraft-custom-main-menu-mod.json::Minecraft Custom Main Menu Mod Schema (7)` — `test/minecraft-custom-main-menu-mod/default.json: ZodError: other: Invalid input: Should NOT be valid against schema`
  - cases: test/minecraft-custom-main-menu-mod/default.json (rejected), test/minecraft-custom-main-menu-mod/enigmatica2expert.json (rejected)
- `schemastore/mprocs-0.6.4.json::mprocs Configuration Schema (7)` — `test/mprocs-0.6.4/0001.json: ZodError: procs.next.shell: Invalid input: Should pass single schema. Passed 2; procs.proxy.shell: Invalid input: Should pass singl…`
  - cases: test/mprocs-0.6.4/0001.json (rejected), test/mprocs-0.6.4/0002.yml (rejected), test/mprocs-0.6.4/0003.yml (rejected), test/mprocs-0.6.4/0006.yml (rejected)
- `schemastore/nodemon.json::JSON Schema for Nodemon Config (7)` — `test/nodemon/nodemon-env-events.json: ZodError: watch: Invalid input: Should pass single schema. Passed 2`
  - cases: test/nodemon/nodemon-env-events.json (rejected), test/nodemon/nodemon.json (rejected)
- `schemastore/now.json::now (7)` — `test/now/example.json: ZodError: alias: Invalid input: Should pass single schema. Passed 2`
  - cases: test/now/example.json (rejected)
- `schemastore/opensrm.json::OpenSRM (7)` — `test/opensrm/ai-gate-full.yaml: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: test/opensrm/ai-gate-full.yaml (rejected), test/opensrm/ai-gate-minimal.yaml (rejected), test/opensrm/api-full.yaml (rejected), test/opensrm/api-minimal.yaml (rejected), test/opensrm/stream.yaml (rejected), test/opensrm/template.yaml (rejected), … and 2 more
- `schemastore/plagiarize-me.json::Plagiarize Me Configuration (7)` — `test/plagiarize-me/plagiarize-me.json: ZodError: merge.0: Invalid input: Should pass single schema. Passed 4; merge.1: Invalid input: Should pass single schema.…`
  - cases: test/plagiarize-me/plagiarize-me.json (rejected)
- `schemastore/prometheus.json::Prometheus (7)` — `test/prometheus/prometheus.json: ZodError: <root>: Invalid input`
  - cases: test/prometheus/prometheus.json (rejected), test/prometheus/retention-compound-duration.yaml (rejected), test/prometheus/retention-disabled.yaml (rejected), test/prometheus/retention-percentage-disabled.yaml (rejected), test/prometheus/retention-percentage-max.yaml (rejected), test/prometheus/retention-percentage.yaml (rejected), … and 3 more
- `schemastore/prometheus.rules.json::Prometheus Rules (7)` — `test/prometheus.rules/rules.json: ZodError: groups.0.rules.0: Invalid input: Should pass single schema. Passed 2; groups.0.rules.1: Invalid input: Should pass s…`
  - cases: test/prometheus.rules/rules.json (rejected)
- `schemastore/remarkrc.json::JSON schema for .remarkrc (7)` — `test/remarkrc/plugin-list.json: ZodError: plugins: Invalid input: Should pass single schema. Passed 2`
  - cases: test/remarkrc/plugin-list.json (rejected), test/remarkrc/plugin-object.json (rejected)
- `schemastore/replacement-transformer.json::Kustomize ReplacementTransformer (7)` — `test/replacement-transformer/replacement-path.yaml: ZodError: replacements.0: Invalid input: Should pass single schema. Passed 2`
  - cases: test/replacement-transformer/replacement-path.yaml (rejected), test/replacement-transformer/replacement-sourceValue.yaml (rejected), test/replacement-transformer/replacement-transformer.yaml (rejected)
- `schemastore/semantic-release.json::semantic-release Schema (7)` — `test/semantic-release/channel-false-and-preset.json: ZodError: branches: Invalid input: Should pass single schema. Passed 2`
  - cases: test/semantic-release/channel-false-and-preset.json (rejected), test/semantic-release/example1.json (rejected)
- `schemastore/serve.json::serve.json (7)` — `test/serve/serve.json: ZodError: directoryListing: Invalid input: Should pass single schema. Passed 2`
  - cases: test/serve/serve.json (rejected)
- `schemastore/solidaritySchema.json::Solidarity (7)` — `test/solidaritySchema/solidarity.example.json: ZodError: requirements.Android.0: Invalid input: Should pass single schema. Passed 6; requirements.Android.1: Inv…`
  - cases: test/solidaritySchema/solidarity.example.json (rejected)
- `schemastore/template.json::JSON schema .NET template configuration (template.json). (7)` — `test/template/generatorstest.json: ZodError: symbols.KestrelPortGenerated: Invalid input: Should pass single schema. Passed 0; symbols.ThisYear: Invalid input: …`
  - cases: test/template/generatorstest.json (rejected), test/template/starterweb.json (rejected)
- `schemastore/tox.json::tox configuration (7)` — `test/tox/tox-deps.toml: ZodError: env_run_base.commands.0: Invalid input: Should pass single schema. Passed 2`
  - cases: test/tox/tox-deps.toml (rejected), test/tox/tox-full.toml (rejected), test/tox/tox-product.toml (rejected)
- `schemastore/travis.json::JSON schema for Travis CI configuration files (7)` — `test/travis/miscellaneous.json: ZodError: import: Invalid input: Should pass single schema. Passed 2`
  - cases: test/travis/miscellaneous.json (rejected), test/travis/notification-array-object.json (rejected), test/travis/notification-object.json (rejected), test/travis/notification-secure-list.json (rejected), test/travis/notification-secure.json (rejected), test/travis/notification-single-line.json (rejected)
- `schemastore/uxp-manifest-5.json::Adobe UXP plug-in manifest (7)` — `test/uxp-manifest-5/maximal.json: ZodError: entrypoints.0.label: Invalid input: Should pass single schema. Passed 2; entrypoints.0: Invalid input: Should pass s…`
  - cases: test/uxp-manifest-5/maximal.json (rejected)
- `schemastore/vs-nesting.json::JSON schema for Visual Studio's file nesting feature (7)` — `test/vs-nesting/default.json: ZodError: dependentFileProviders.remove: Invalid input: Should pass single schema. Passed 2`
  - cases: test/vs-nesting/default.json (rejected)
- `schemastore/webjob-publish-settings.json::JSON schema for Azure Webjobs configuration files (7)` — `test/webjob-publish-settings/continuous.json: ZodError: <root>: Invalid input: Should pass single schema. Passed 2`
  - cases: test/webjob-publish-settings/continuous.json (rejected), test/webjob-publish-settings/on-demand.json (rejected), test/webjob-publish-settings/scheduled.json (rejected)
- `schemastore/xs-app.json::SAP Application Router Configuration (7)` — `test/xs-app/xs-app.json: ZodError: errorPage.0: Invalid input: Should pass single schema. Passed 2; errorPage.1: Invalid input: Should pass single schema. Passe…`
  - cases: test/xs-app/xs-app.json (rejected)
- `schemastore/yamllint.json::yamllint (2020-12)` — `test/yamllint/apisix-dashboard.json: ZodError: rules.document-start: Invalid input: Should pass single schema. Passed 2; rules.line-length: Invalid input: Shoul…`
  - cases: test/yamllint/apisix-dashboard.json (rejected), test/yamllint/buildx.json (rejected), test/yamllint/coreruleset.json (rejected), test/yamllint/jacket.json (rejected), test/yamllint/quoted-strings-consistent.yaml (rejected), test/yamllint/tektoncd-catalog.json (rejected), … and 1 more
- `schemastore/zarf.json::zarf (2020-12)` — `test/zarf/zarf-config-file-example.yaml: Cannot read properties of undefined (reading 'forEach')`
  - cases: test/zarf/zarf-config-file-example.yaml (rejected)

#### 🙈 `false_accept` (172)

172 distinct first-line errors; most common:

- **1×** `accepted 'negative_test/abc-clinical-demand-forecast-1.0.0/abc-clinical-demand-forecast-missing-schema-property.json' though valid: false`
- **1×** `accepted 'negative_test/abc-clinical-demand-forecast-2.0.0/abc-clinical-demand-forecast-missing-schema-property.json' though valid: false`
- **1×** `accepted 'negative_test/abc-clinical-demand-forecast-3.0.0/abc-clinical-demand-forecast-missing-schema-property.json' though valid: false`
- **1×** `accepted 'negative_test/abc-clinical-demand-forecast-4.0.0/abc-clinical-demand-forecast-missing-schema-property.json' though valid: false`
- **1×** `accepted 'negative_test/abc-clinical-demand-forecast-6.1.0/abc-clinical-demand-forecast-time-series-chart-missing-text-style.json' though valid: false`

Per group:

- `schemastore/abc-clinical-demand-forecast-1.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `accepted 'negative_test/abc-clinical-demand-forecast-1.0.0/abc-clinical-demand-forecast-missing-schema-property.json' though valid: false`
  - cases: negative_test/abc-clinical-demand-forecast-1.0.0/abc-clinical-demand-forecast-missing-schema-property.json (accepted)
- `schemastore/abc-clinical-demand-forecast-2.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `accepted 'negative_test/abc-clinical-demand-forecast-2.0.0/abc-clinical-demand-forecast-missing-schema-property.json' though valid: false`
  - cases: negative_test/abc-clinical-demand-forecast-2.0.0/abc-clinical-demand-forecast-missing-schema-property.json (accepted)
- `schemastore/abc-clinical-demand-forecast-3.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `accepted 'negative_test/abc-clinical-demand-forecast-3.0.0/abc-clinical-demand-forecast-missing-schema-property.json' though valid: false`
  - cases: negative_test/abc-clinical-demand-forecast-3.0.0/abc-clinical-demand-forecast-missing-schema-property.json (accepted)
- `schemastore/abc-clinical-demand-forecast-4.0.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `accepted 'negative_test/abc-clinical-demand-forecast-4.0.0/abc-clinical-demand-forecast-missing-schema-property.json' though valid: false`
  - cases: negative_test/abc-clinical-demand-forecast-4.0.0/abc-clinical-demand-forecast-missing-schema-property.json (accepted)
- `schemastore/abc-clinical-demand-forecast-6.1.0.json::ABCClinicalDemandForecast JSON Schema (7)` — `accepted 'negative_test/abc-clinical-demand-forecast-6.1.0/abc-clinical-demand-forecast-time-series-chart-missing-text-style.json' though valid: false`
  - cases: negative_test/abc-clinical-demand-forecast-6.1.0/abc-clinical-demand-forecast-time-series-chart-missing-text-style.json (accepted)
- `schemastore/abc-supply-plan-1.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-1.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-1.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-1.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-10.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-10.0.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-10.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-10.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-10.1.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted), negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-targetmfcs-empty-array.json (accepted), negative_test/abc-supply-plan-10.1.0/abc-supply-plan-invalid-targetmfcs-too-many-items.json (accepted)
- `schemastore/abc-supply-plan-11.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.0.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-11.1.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.1.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.1.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.1.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-11.2.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.2.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.2.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.2.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-11.3.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.3.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.3.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.3.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-11.4.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-11.4.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-11.4.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-11.4.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-12.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-12.0.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-12.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-12.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-13.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-13.0.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-13.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-13.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.0.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.0.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.0.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.1.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.1.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.1.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.1.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.2.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.2.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.2.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.2.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.3.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.3.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.3.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.3.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-14.4.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.4.0/abc-supply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.4.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.4.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted), negative_test/abc-supply-plan-14.4.0/abc-supply-plan-material-without-demand-row.json (accepted)
- `schemastore/abc-supply-plan-14.5.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-14.5.0/abc-supply-plan-allocation-chart-missing-text-style.json' though valid: false`
  - cases: negative_test/abc-supply-plan-14.5.0/abc-supply-plan-allocation-chart-missing-text-style.json (accepted), negative_test/abc-supply-plan-14.5.0/abc-supply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-14.5.0/abc-supply-plan-invalid-strings-as-numbers.json (accepted), negative_test/abc-supply-plan-14.5.0/abc-supply-plan-time-series-chart-missing-text-style.json (accepted)
- `schemastore/abc-supply-plan-2.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-2.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-2.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-2.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-3.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-3.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-3.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-3.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-4.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-4.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-4.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-4.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-5.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-5.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-5.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-5.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-6.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-6.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-6.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-6.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-7.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-7.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-7.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-7.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-8.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-8.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-8.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-8.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/abc-supply-plan-9.0.0.json::ABCSupplyPlan JSON Schema (7)` — `accepted 'negative_test/abc-supply-plan-9.0.0/abc-suppply-plan-invalid-fractional-lot-size.json' though valid: false`
  - cases: negative_test/abc-supply-plan-9.0.0/abc-suppply-plan-invalid-fractional-lot-size.json (accepted), negative_test/abc-supply-plan-9.0.0/abc-suppply-plan-invalid-strings-as-numbers.json (accepted)
- `schemastore/accelerator.json::accelerator (7)` — `accepted 'negative_test/accelerator/accelerator-invalid-engine-strategy.yaml' though valid: false`
  - cases: negative_test/accelerator/accelerator-invalid-engine-strategy.yaml (accepted), negative_test/accelerator/accelerator-invalid-engine-transform-type.yaml (accepted), negative_test/accelerator/accelerator-invalid-include-ant-pattern.yaml (accepted), negative_test/accelerator/accelerator-invalid-options-datatype.yaml (accepted), negative_test/accelerator/accelerator-invalid-options-name.yaml (accepted)
- `schemastore/act3.json::act3 configuration (7)` — `accepted 'negative_test/act3/invalid-workflow.yml' though valid: false`
  - cases: negative_test/act3/invalid-workflow.yml (accepted)
- `schemastore/allstar-config.json::allstar.yaml (7)` — `accepted 'negative_test/allstar-config/invalid-base-config.yaml' though valid: false`
  - cases: negative_test/allstar-config/invalid-base-config.yaml (accepted), negative_test/allstar-config/legacy-schedule-property.yaml (accepted)
- `schemastore/allstar-scorecard.json::Allstar Scorecard policy configuration (7)` — `accepted 'negative_test/allstar-scorecard/invalid-sarif-type.yaml' though valid: false`
  - cases: negative_test/allstar-scorecard/invalid-sarif-type.yaml (accepted)
- `schemastore/appsettings.json::JSON schema ASP.NET Core's appsettings.json file (7)` — `accepted 'negative_test/appsettings/serilog-1.json' though valid: false`
  - cases: negative_test/appsettings/serilog-1.json (accepted), negative_test/appsettings/serilog-2.json (accepted)
- `schemastore/asconfig-schema.json::JSON schema for asconfig.json (7)` — `accepted 'negative_test/asconfig-schema/unknown_property.json' though valid: false`
  - cases: negative_test/asconfig-schema/unknown_property.json (accepted)
- `schemastore/attw.json::attw configuration (7)` — `accepted 'negative_test/attw/incompatible-source.json' though valid: false`
  - cases: negative_test/attw/incompatible-source.json (accepted)
- `schemastore/aurora-1.0.json::Aurora Agile Meta Framework (7)` — `accepted 'negative_test/aurora-1.0/invalid-http-method.aurora.yaml' though valid: false`
  - cases: negative_test/aurora-1.0/invalid-http-method.aurora.yaml (accepted), negative_test/aurora-1.0/invalid-index-type.aurora.yaml (accepted), negative_test/aurora-1.0/invalid-property-type.aurora.yaml (accepted), negative_test/aurora-1.0/invalid-relationship-type.aurora.yaml (accepted), negative_test/aurora-1.0/invalid-resolve-type.aurora.yaml (accepted)
- `schemastore/aurora-2.0.json::Aurora Agile Meta Framework (7)` — `accepted 'negative_test/aurora-2.0/invalid-additional-api-excluded-layers-duplicate.aurora.yaml' though valid: false`
  - cases: negative_test/aurora-2.0/invalid-additional-api-excluded-layers-duplicate.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-additional-api-excluded-layers-empty.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-additional-api-excluded-layers-unknown-layer.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-array-element-type.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-encrypted-type.aurora.yaml (accepted), negative_test/aurora-2.0/invalid-excluded-operation-duplicate-layers.aurora.yaml (accepted), … and 22 more
- `schemastore/ava.json::AVA Config Schema (7)` — `accepted 'negative_test/ava/require-empty-argument-array.json' though valid: false`
  - cases: negative_test/ava/require-empty-argument-array.json (accepted), negative_test/ava/watch-mode-ignore-changes-not-array.json (accepted)
- `schemastore/aws-cdk-appconfig-featureflags-1.0.0.json::aws-cdk-appconfig-featureflags-1.0.0 (7)` — `accepted 'negative_test/aws-cdk-appconfig-featureflags-1.0.0/featureflags.appConfig.json' though valid: false`
  - cases: negative_test/aws-cdk-appconfig-featureflags-1.0.0/featureflags.appConfig.json (accepted)
- `schemastore/azure-deviceupdate-import-manifest-4.0.json::JSON Schema for Azure Device Update for IoT Hub 'Import Manifest' version 4.0 (7)` — `accepted 'negative_test/azure-deviceupdate-import-manifest-4.0/invalidstep-importmanifest.json' though valid: false`
  - cases: negative_test/azure-deviceupdate-import-manifest-4.0/invalidstep-importmanifest.json (accepted), negative_test/azure-deviceupdate-import-manifest-4.0/nosteps-importmanifest.json (accepted), negative_test/azure-deviceupdate-import-manifest-4.0/toomanycompatinfo-importmanifest.json (accepted)
- `schemastore/babelrc.json::JSON schema for Babel 6+ configuration files (7)` — `accepted 'negative_test/babelrc/babel-7-13-options.json' though valid: false`
  - cases: negative_test/babelrc/babel-7-13-options.json (accepted)
- `schemastore/bigconfig.json::Bigconfig (7)` — `accepted 'negative_test/bigconfig/invalid-row-creation-time.yaml' though valid: false`
  - cases: negative_test/bigconfig/invalid-row-creation-time.yaml (accepted), negative_test/bigconfig/invalid-saved-metric-def.yaml (accepted), negative_test/bigconfig/invalid-tag-definitions.yaml (accepted), negative_test/bigconfig/invalid-tag-deployments.yaml (accepted)
- `schemastore/bigquery-table.json::bigquery-table (7)` — `accepted 'negative_test/bigquery-table/range-element-type-wrong-value.bigquery.json' though valid: false`
  - cases: negative_test/bigquery-table/range-element-type-wrong-value.bigquery.json (accepted), negative_test/bigquery-table/range-missing-element-type.bigquery.json (accepted)
- `schemastore/bmml.json::BMML Business Model v2 (7)` — `accepted 'negative_test/bmml/bmml.yaml' though valid: false`
  - cases: negative_test/bmml/bmml.yaml (accepted)
- `schemastore/bosh-deploy-config.json::bosh-deploy-config (7)` — `accepted 'negative_test/bosh-deploy-config/exclude-only.yaml' though valid: false`
  - cases: negative_test/bosh-deploy-config/exclude-only.yaml (accepted), negative_test/bosh-deploy-config/include-and-exclude.yaml (accepted), negative_test/bosh-deploy-config/include-only.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-and-exclude.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-and-include.yaml (accepted), negative_test/bosh-deploy-config/invalid-flag-only.yaml (accepted), … and 1 more
- `schemastore/bosh-ops-file.json::BOSH Ops File (7)` — `accepted 'negative_test/bosh-ops-file/missing-type.yaml' though valid: false`
  - cases: negative_test/bosh-ops-file/missing-type.yaml (accepted), negative_test/bosh-ops-file/remove-missing-path.yaml (accepted), negative_test/bosh-ops-file/replace-missing-path.yaml (accepted), negative_test/bosh-ops-file/replace-missing-value.yaml (accepted)
- `schemastore/buf.gen.json::buf.gen.yaml (7)` — `accepted 'negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf.gen/buf.gen.v1.unknown-top-level-key.yaml (accepted), negative_test/buf.gen/buf.gen.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/buf.json::buf.yaml (7)` — `accepted 'negative_test/buf/buf.unknown-top-level-key.yaml' though valid: false`
  - cases: negative_test/buf/buf.unknown-top-level-key.yaml (accepted), negative_test/buf/buf.v2.unknown-top-level-key.yaml (accepted)
- `schemastore/bukkit-plugin.json::JSON schema for Bukkit Plugin YAML (7)` — `accepted 'negative_test/bukkit-plugin/provides-invalid-name.yml' though valid: false`
  - cases: negative_test/bukkit-plugin/provides-invalid-name.yml (accepted)
- … and 122 more

