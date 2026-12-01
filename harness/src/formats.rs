//! Instance files in YAML and TOML, and SchemaStore's JSONC configuration,
//! as `serde_json::Value`.
//!
//! The conversions follow what SchemaStore's own test runner sees: it reads
//! YAML with the `yaml` package (YAML 1.2, core schema, no merge keys) and
//! TOML with `smol-toml`. Numbers keep their source digits wherever the
//! source is already JSON number syntax, as they do for JSON instances.

use anyhow::{Context, Result, anyhow, bail};
use saphyr_parser::{Event, Parser, ScalarStyle, Tag};
use serde_json::{Map, Number, Value};
use std::collections::{BTreeMap, BTreeSet};

/// A JSON number from text that is already JSON number syntax. With
/// `arbitrary_precision`, the digits are kept as written.
fn number(text: &str) -> Result<Number> {
    serde_json::from_str::<Number>(text).with_context(|| format!("not a JSON number: {text:?}"))
}

/// A finite float as a JSON number, or an error for NaN and the infinities,
/// which JSON cannot represent.
fn float(f: f64) -> Result<Number> {
    Number::from_f64(f).ok_or_else(|| anyhow!("non-finite number {f}"))
}

/// JSONC (comments and trailing commas) to JSON.
pub fn jsonc(text: &str) -> Result<Value> {
    Ok(serde_json::from_str(&strip_jsonc(text))?)
}

/// `text` with `//` and `/* */` comments removed and each comma that
/// precedes a closing bracket dropped, leaving string literals intact.
fn strip_jsonc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                out.push(c);
                while let Some(c) = chars.next() {
                    out.push(c);
                    match c {
                        '\\' => out.extend(chars.next()),
                        '"' => break,
                        _ => {}
                    }
                }
            }
            '/' if chars.peek() == Some(&'/') => {
                while chars.next_if(|c| *c != '\n').is_some() {}
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut prev = ' ';
                for c in chars.by_ref() {
                    if prev == '*' && c == '/' {
                        break;
                    }
                    prev = c;
                }
            }
            ']' | '}' => {
                // Drop a trailing comma, along with nothing but whitespace
                // after it.
                let trimmed = out.trim_end().len();
                if out[..trimmed].ends_with(',') {
                    out.replace_range(trimmed - 1..trimmed, "");
                }
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

/// A TOML document as JSON. Datetimes become strings in TOML's own format
/// (RFC 3339 where the value has an offset), which is what `smol-toml`'s
/// `TomlDate` renders as text; SchemaStore hands ajv the `TomlDate` object
/// itself, so here the two differ. The count of datetimes converted is
/// returned too.
pub fn toml(text: &str) -> Result<(Value, usize)> {
    let table: toml::Table = text.parse()?;
    let mut datetimes = 0;
    let value = toml_value(toml::Value::Table(table), &mut datetimes)?;
    Ok((value, datetimes))
}

fn toml_value(v: toml::Value, datetimes: &mut usize) -> Result<Value> {
    Ok(match v {
        toml::Value::String(s) => Value::String(s),
        toml::Value::Integer(i) => Value::Number(i.into()),
        toml::Value::Float(f) => Value::Number(float(f)?),
        toml::Value::Boolean(b) => Value::Bool(b),
        toml::Value::Datetime(d) => {
            *datetimes += 1;
            Value::String(d.to_string())
        }
        toml::Value::Array(a) => Value::Array(a.into_iter().map(|v| toml_value(v, datetimes)).collect::<Result<_>>()?),
        toml::Value::Table(t) => Value::Object(
            t.into_iter().map(|(k, v)| Ok((k, toml_value(v, datetimes)?))).collect::<Result<Map<_, _>>>()?,
        ),
    })
}

/// Why a YAML file has no single JSON value.
#[derive(Debug)]
pub enum YamlError {
    /// The stream holds more than one document.
    MultiDocument,
    /// Anything else: a syntax error, a duplicate or non-scalar key, a
    /// number JSON cannot represent.
    Invalid,
}

impl From<anyhow::Error> for YamlError {
    fn from(_: anyhow::Error) -> Self {
        YamlError::Invalid
    }
}

/// A YAML stream holding at most one document, as JSON, resolved with the
/// YAML 1.2 core schema. An empty stream is `null`.
///
/// This mirrors the `yaml` package's `parse` at its defaults: `<<` is an
/// ordinary key, a duplicate key is an error, a scalar key becomes the
/// string form of its resolved value (`null` becomes the empty string), and
/// a scalar with an unknown tag (`!Ref x`) is a string.
pub fn yaml(text: &str) -> std::result::Result<Value, YamlError> {
    let mut builder = YamlBuilder::default();
    let mut documents = 0;
    for event in Parser::new_from_str(text) {
        let (event, _) = event.map_err(|e| anyhow!("{e}"))?;
        if let Event::DocumentStart(_) = event {
            documents += 1;
            if documents > 1 {
                return Err(YamlError::MultiDocument);
            }
        }
        builder.event(event)?;
    }
    Ok(builder.root.unwrap_or(Value::Null))
}

/// A collection under construction, with the anchor it is saved under.
enum Open {
    Seq(Vec<Value>, usize),
    /// Entries so far, the key waiting for its value, and the keys seen.
    /// `yaml` compares keys by type and value, so `1` and `"1"` are distinct
    /// keys (the later entry replaces the earlier one in the result) while
    /// `1` and `1.0` are duplicates.
    Map(Map<String, Value>, Option<String>, usize, BTreeSet<(KeyKind, String)>),
}

/// The type of a scalar mapping key, for duplicate detection.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum KeyKind {
    Null,
    Bool,
    Number,
    String,
}

#[derive(Default)]
struct YamlBuilder {
    stack: Vec<Open>,
    anchors: BTreeMap<usize, Value>,
    root: Option<Value>,
}

impl YamlBuilder {
    fn event(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Scalar(text, style, anchor, tag) => {
                let value = resolve_scalar(&text, style, tag.as_deref())?;
                self.complete(value, anchor)?;
            }
            Event::Alias(id) => {
                let value = self.anchors.get(&id).cloned().ok_or_else(|| anyhow!("unknown alias"))?;
                self.complete(value, 0)?;
            }
            Event::SequenceStart(anchor, _) => self.stack.push(Open::Seq(Vec::new(), anchor)),
            Event::MappingStart(anchor, _) => self.stack.push(Open::Map(Map::new(), None, anchor, BTreeSet::new())),
            Event::SequenceEnd | Event::MappingEnd => {
                let (value, anchor) = match self.stack.pop() {
                    Some(Open::Seq(items, anchor)) => (Value::Array(items), anchor),
                    Some(Open::Map(map, None, anchor, _)) => (Value::Object(map), anchor),
                    Some(Open::Map(_, Some(key), _, _)) => bail!("key {key:?} has no value"),
                    None => bail!("unbalanced collection end"),
                };
                self.complete(value, anchor)?;
            }
            Event::StreamStart | Event::StreamEnd | Event::DocumentStart(_) | Event::DocumentEnd | Event::Nothing => {}
        }
        Ok(())
    }

    /// Place a finished node in its parent (or as the root), saving it
    /// under its anchor first.
    fn complete(&mut self, value: Value, anchor: usize) -> Result<()> {
        if anchor != 0 {
            self.anchors.insert(anchor, value.clone());
        }
        match self.stack.last_mut() {
            None => self.root = Some(value),
            Some(Open::Seq(items, _)) => items.push(value),
            Some(Open::Map(_, key @ None, _, seen)) => {
                let (kind, k) = match value {
                    Value::String(s) => (KeyKind::String, s),
                    Value::Null => (KeyKind::Null, String::new()),
                    Value::Bool(b) => (KeyKind::Bool, b.to_string()),
                    Value::Number(n) => (KeyKind::Number, js_number_string(&n)),
                    Value::Array(_) | Value::Object(_) => bail!("non-scalar mapping key"),
                };
                if !seen.insert((kind, k.clone())) {
                    bail!("duplicate key {k:?}");
                }
                *key = Some(k);
            }
            Some(Open::Map(map, key @ Some(_), _, _)) => {
                map.insert(key.take().expect("pending key"), value);
            }
        }
        Ok(())
    }
}

/// JavaScript's `String(n)` for a number used as a mapping key: the shortest
/// digits that round-trip the double, laid out as ECMAScript's
/// `Number::toString` lays them out.
fn js_number_string(n: &Number) -> String {
    if let Some(i) = n.as_i64().filter(|i| i.unsigned_abs() <= 1 << 53) {
        return i.to_string();
    }
    let Some(f) = n.as_f64() else { return n.to_string() };
    if f == 0.0 {
        return "0".to_string();
    }
    // `{:e}` writes the shortest round-trip digits as `d.ddde<exp>`.
    let sci = format!("{:e}", f.abs());
    let (mantissa, exp) = sci.split_once('e').expect("exponent");
    let digits = mantissa.replace('.', "");
    let k = digits.len() as i32;
    let n = exp.parse::<i32>().expect("exponent") + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat(-n as usize))
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        match digits.split_at(1) {
            (d, "") => format!("{d}e{sign}{}", e.abs()),
            (d, rest) => format!("{d}.{rest}e{sign}{}", e.abs()),
        }
    };
    if f < 0.0 { format!("-{body}") } else { body }
}

/// The core schema's resolution of one scalar. A quoted or block scalar is
/// a string unless a tag says otherwise; a plain one is matched against the
/// null, bool, int and float forms in that order. A scalar whose text does
/// not match the form its core tag names is a string, as `yaml` leaves it
/// (`!!int 1.5` is `"1.5"`).
fn resolve_scalar(text: &str, style: ScalarStyle, tag: Option<&Tag>) -> Result<Value> {
    let core = tag.filter(|t| t.is_yaml_core_schema()).map(|t| t.suffix.as_str());
    match (core, tag) {
        (Some("str"), _) => return Ok(Value::String(text.to_string())),
        (Some(suffix @ ("null" | "bool" | "int" | "float")), _) => {
            // Hex and octal ints are the only int forms with a letter.
            let int_form = text.starts_with("0x") || text.starts_with("0o") || !text.contains(['.', 'e', 'E']);
            let value = plain_scalar(text);
            let matches = match (&value, suffix) {
                (Some(Ok(Value::Null)), "null") | (Some(Ok(Value::Bool(_))), "bool") => true,
                (Some(Ok(Value::Number(_))), "int") => int_form,
                (Some(Ok(Value::Number(_)) | Err(_)), "float") => !int_form,
                _ => false,
            };
            return match value {
                Some(value) if matches => value,
                _ => Ok(Value::String(text.to_string())),
            };
        }
        // `!!map` and `!!seq` on a scalar, or a tag outside the core
        // schema.
        (_, Some(_)) => return Ok(Value::String(text.to_string())),
        (_, None) => {}
    }
    if style != ScalarStyle::Plain {
        return Ok(Value::String(text.to_string()));
    }
    plain_scalar(text).unwrap_or_else(|| Ok(Value::String(text.to_string())))
}

/// A plain scalar's value, or `None` when it is a string. Errors are for
/// numbers JSON cannot represent (`.inf`, `.nan`).
fn plain_scalar(text: &str) -> Option<Result<Value>> {
    match text {
        "" | "~" | "null" | "Null" | "NULL" => return Some(Ok(Value::Null)),
        "true" | "True" | "TRUE" => return Some(Ok(Value::Bool(true))),
        "false" | "False" | "FALSE" => return Some(Ok(Value::Bool(false))),
        ".nan" | ".NaN" | ".NAN" => return Some(Err(anyhow!("non-finite number {text}"))),
        _ => {}
    }
    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    if matches!(unsigned, ".inf" | ".Inf" | ".INF") {
        return Some(Err(anyhow!("non-finite number {text}")));
    }
    if let Some(digits) = text.strip_prefix("0o").filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit() && b < b'8')) {
        return Some(radix(digits, 8));
    }
    if let Some(digits) = text.strip_prefix("0x").filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Some(radix(digits, 16));
    }
    decimal(text).map(|n| n.map(Value::Number))
}

/// An octal or hexadecimal integer, as a decimal JSON number.
fn radix(digits: &str, radix: u32) -> Result<Value> {
    Ok(Value::Number(match u128::from_str_radix(digits, radix) {
        Ok(n) => number(&n.to_string())?,
        // Past u128, a JavaScript number is a double anyway.
        Err(_) => float(digits.chars().fold(0.0, |acc, c| acc * radix as f64 + c.to_digit(radix).unwrap() as f64))?,
    }))
}

/// A core-schema decimal int or float (`[-+]?[0-9]+`, `[-+]? ( \. [0-9]+ |
/// [0-9]+ ( \. [0-9]* )? ) ( [eE] [-+]? [0-9]+ )?`) as a JSON number with
/// the same digits: a `+` sign and leading zeros are dropped, and a bare
/// `.` gets a zero on whichever side lacks digits.
fn decimal(text: &str) -> Option<Result<Number>> {
    let (sign, rest) = match text.as_bytes().first()? {
        b'-' => ("-", &text[1..]),
        b'+' => ("", &text[1..]),
        _ => ("", text),
    };
    let (mantissa, exponent) = match rest.find(['e', 'E']) {
        Some(i) => (&rest[..i], Some(&rest[i + 1..])),
        None => (rest, None),
    };
    let (int, frac) = match mantissa.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (mantissa, None),
    };
    let all_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(int) || !frac.is_none_or(all_digits) {
        return None;
    }
    match (int.is_empty(), frac) {
        // `.`, `+`, `-` alone are strings.
        (true, None) | (true, Some("")) => return None,
        _ => {}
    }
    if let Some(e) = exponent {
        let digits = e.strip_prefix(['-', '+']).unwrap_or(e);
        if digits.is_empty() || !all_digits(digits) {
            return None;
        }
    }
    let int = int.trim_start_matches('0');
    let mut out = String::from(sign);
    out.push_str(if int.is_empty() { "0" } else { int });
    if let Some(f) = frac {
        out.push('.');
        out.push_str(if f.is_empty() { "0" } else { f });
    }
    if let Some(e) = exponent {
        out.push('e');
        out.push_str(e);
    }
    Some(number(&out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn jsonc_drops_comments_and_trailing_commas() {
        let text = r#"{
            // a comment
            "a": ["x", "y", ], /* block, ] */
            "b": "// not a comment, ]",
            "c": "quote \" then ,}",
        }"#;
        assert_eq!(jsonc(text).unwrap(), json!({"a": ["x", "y"], "b": "// not a comment, ]", "c": "quote \" then ,}"}));
    }

    #[test]
    fn yaml_core_schema() {
        let text = "
a: yes
b: no
c: on
d: true
e: TRUE
f: ~
g:
h: 012
i: 0o17
j: 0x1F
l: .5
m: 1.
n: '123'
o: !!str 123
q: -0.0
r: +7
s: 1_000
t: !Ref x
u: 2001-12-14
v: 12:30
";
        assert_eq!(
            yaml(text).unwrap(),
            json!({
                "a": "yes", "b": "no", "c": "on", "d": true, "e": true, "f": null, "g": null,
                "h": 12, "i": 15, "j": 31, "l": 0.5, "m": 1.0, "n": "123", "o": "123",
                "q": -0.0, "r": 7, "s": "1_000",
                "t": "x", "u": "2001-12-14", "v": "12:30"
            })
        );
        // A core tag applies only to text in its own form; otherwise the
        // scalar is a string. The expected values are what `yaml` 2.8.3
        // produces.
        let text = "a: !!int 1.5\nb: !!bool yes\nc: !!float 1\nd: !!int 0o17\ne: !!float 1.5\nf: !!null x\n\
                    g: !!bool 1\nh: !!int true\ni: !!float 1e3\nj: !!int \"0x1F\"\nk: !!float .5\nl: !!null null\n\
                    m: !!str 1\nn: !!bool TRUE\no: !!float -1.\np: !!null ''\n";
        assert_eq!(
            yaml(text).unwrap(),
            json!({
                "a": "1.5", "b": "yes", "c": "1", "d": 15, "e": 1.5, "f": "x", "g": "1", "h": "true",
                "i": serde_json::from_str::<Value>("1e3").unwrap(), "j": 31, "k": 0.5, "l": null, "m": "1",
                "n": true, "o": -1.0, "p": null
            })
        );
        assert!(matches!(yaml("a: !!float .inf\n"), Err(YamlError::Invalid)));
        // Digits are kept exactly, past what a double holds.
        let v = yaml("p: 123456789012345678901234567890\nk: 1.5e3\nm: 1.").unwrap();
        assert_eq!(v["p"].to_string(), "123456789012345678901234567890");
        // serde_json writes the exponent sign, for JSON instances too.
        assert_eq!(v["k"].to_string(), "1.5e+3");
        assert_eq!(v["m"].to_string(), "1.0");
    }

    #[test]
    fn yaml_keys_aliases_and_merge() {
        let text = "
base: &b {x: 1}
1: one
null: nothing
true: yes
use:
  <<: *b
  y: 2
";
        assert_eq!(
            yaml(text).unwrap(),
            json!({"base": {"x": 1}, "1": "one", "": "nothing", "true": "yes", "use": {"<<": {"x": 1}, "y": 2}})
        );
        // Number keys render as JavaScript's `String` renders them. The
        // expected keys are what `yaml` 2.8.3 produces.
        let text = "{111222333444555666777: a, 4e5: b, 1.0: c, 1e21: d, 1.5e-7: e, 0.000001: f, -2.50: g, \
                    9007199254740993: h, 0x10: i}";
        let v = yaml(text).unwrap();
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(
            keys,
            ["-2.5", "0.000001", "1", "1.5e-7", "111222333444555670000", "16", "1e+21", "400000", "9007199254740992"]
        );
    }

    #[test]
    fn yaml_documents_and_errors() {
        assert_eq!(yaml("").unwrap(), Value::Null);
        assert_eq!(yaml("---\na: 1\n").unwrap(), json!({"a": 1}));
        assert!(matches!(yaml("a: 1\n---\nb: 2\n"), Err(YamlError::MultiDocument)));
        assert!(matches!(yaml("a: 1\na: 2\n"), Err(YamlError::Invalid)));
        // Keys are duplicates when type and value agree, as `yaml` 2.8.3
        // compares them; otherwise the later entry wins.
        assert!(matches!(yaml("{1: a, 1.0: b}"), Err(YamlError::Invalid)));
        assert!(matches!(yaml("{0x1: a, 1: b}"), Err(YamlError::Invalid)));
        assert!(matches!(yaml("{~: a, null: b}"), Err(YamlError::Invalid)));
        assert_eq!(yaml("{1: a, \"1\": b}").unwrap(), json!({"1": "b"}));
        assert_eq!(yaml("{null: a, \"\": b}").unwrap(), json!({"": "b"}));
        assert_eq!(yaml("{true: a, \"true\": b}").unwrap(), json!({"true": "b"}));
        assert!(matches!(yaml("a: .inf\n"), Err(YamlError::Invalid)));
        assert!(matches!(yaml("? [a]\n: 1\n"), Err(YamlError::Invalid)));
        assert!(matches!(yaml("a: [1\n"), Err(YamlError::Invalid)));
    }

    #[test]
    fn toml_datetimes_become_strings() {
        let text = "a = 1\nb = 1.5\nc = 1979-05-27T07:32:00-08:00\nd = 1979-05-27\n[t]\ne = [true]\n";
        let (v, n) = toml(text).unwrap();
        assert_eq!(
            v,
            json!({"a": 1, "b": 1.5, "c": "1979-05-27T07:32:00-08:00", "d": "1979-05-27", "t": {"e": [true]}})
        );
        assert_eq!(n, 2);
        assert!(toml("a = nan\n").is_err());
    }
}
