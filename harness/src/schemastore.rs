//! Loading SchemaStore's schemas and their instance files as groups in the
//! SchemaStore tier.
//!
//! Each schema in `src/schemas/json/` with at least one instance file is one
//! group. Files under `src/test/<name>/` are valid cases and those under
//! `src/negative_test/<name>/` invalid ones. The rules are in DESIGN.md
//! ("SchemaStore tier"); this file applies them.

use crate::formats::{self, YamlError};
use crate::results::Tier;
use crate::suite::{Case, Group};
use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use url::Url;

/// The hosts SchemaStore serves its schemas from, each at `/<file name>`.
const HOSTS: [&str; 2] = ["json.schemastore.org", "www.schemastore.org"];

/// Keywords whose values are instance data, not subschemas, so a `$ref` or
/// `$id` inside one means nothing.
const DATA_KEYWORDS: [&str; 4] = ["enum", "const", "default", "examples"];

/// What a load produced: the groups, and one line saying what was skipped.
pub struct Loaded {
    pub groups: Vec<Group>,
    pub summary: String,
}

/// The dialect a schema's `$schema` names, or why the schema is skipped.
/// Either scheme and an optional empty fragment are accepted.
fn dialect(schema: &Value) -> std::result::Result<&'static str, &'static str> {
    let Some(uri) = schema.get("$schema") else {
        return Err("no $schema");
    };
    let uri = uri.as_str().unwrap_or_default();
    let uri = uri.strip_suffix('#').unwrap_or(uri);
    let uri = uri.strip_prefix("https://").or_else(|| uri.strip_prefix("http://")).unwrap_or_default();
    match uri {
        "json-schema.org/draft-04/schema" => Ok("draft4"),
        "json-schema.org/draft-06/schema" => Ok("draft6"),
        "json-schema.org/draft-07/schema" => Ok("draft7"),
        "json-schema.org/draft/2019-09/schema" => Ok("draft2019-09"),
        "json-schema.org/draft/2020-12/schema" => Ok("draft2020-12"),
        "json-schema.org/draft-03/schema" => Err("draft 3"),
        _ => Err("unrecognized $schema"),
    }
}

/// The keyword a document declares its identifier with: `id` through draft
/// 4, `$id` after.
fn id_keyword(doc: &Value) -> &'static str {
    match dialect(doc) {
        Ok("draft4") | Err("draft 3") => "id",
        _ => "$id",
    }
}

/// `uri` without its fragment.
fn defragment(mut uri: Url) -> Url {
    uri.set_fragment(None);
    uri
}

/// The parts of `src/schema-validation.jsonc` the loader uses.
#[derive(Default)]
struct Validation {
    /// Schemas whose validation SchemaStore skips entirely.
    skiptest: BTreeSet<String>,
    /// Per schema, the other schemas SchemaStore's test runner registers
    /// for its references.
    external: BTreeMap<String, Vec<String>>,
}

impl Validation {
    fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let v = formats::jsonc(&text).with_context(|| format!("parsing {}", path.display()))?;
        let strings = |v: &Value| -> Vec<String> {
            v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect()
        };
        let skiptest = strings(&v["skiptest"]).into_iter().collect();
        let external = v["options"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, o)| (name.clone(), strings(&o["externalSchema"])))
            .filter(|(_, e)| !e.is_empty())
            .collect();
        Ok(Validation { skiptest, external })
    }
}

/// Every schema in `src/schemas/json/`, and the URIs each can be retrieved
/// by.
struct Store {
    /// File name -> schema.
    docs: BTreeMap<String, Value>,
    /// Retrieval URI -> the files it may name. The URIs under `HOSTS` name
    /// exactly one file. A document's own `$id` (or `id`) names it too,
    /// unless that URI is already one of the `HOSTS` URIs; several documents
    /// can declare the same `$id`, so that entry can list more than one.
    by_uri: BTreeMap<String, Vec<String>>,
}

impl Store {
    fn load(dir: &Path) -> Result<Self> {
        let mut docs = BTreeMap::new();
        for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
            let path = entry?.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()).filter(|n| n.ends_with(".json")) else {
                continue;
            };
            let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            let doc: Value = serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
            docs.insert(name.to_string(), doc);
        }
        let mut by_uri: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for name in docs.keys() {
            for host in HOSTS {
                for scheme in ["https", "http"] {
                    if let Ok(uri) = Url::parse(&format!("{scheme}://{host}/{name}")) {
                        by_uri.insert(uri.into(), vec![name.clone()]);
                    }
                }
            }
        }
        let hosted: BTreeSet<String> = by_uri.keys().cloned().collect();
        for (name, doc) in &docs {
            let Some(id) = doc.get(id_keyword(doc)).and_then(Value::as_str) else { continue };
            let Ok(uri) = Url::parse(id).map(defragment) else { continue };
            let uri = String::from(uri);
            if !hosted.contains(&uri) {
                by_uri.entry(uri).or_default().push(name.clone());
            }
        }
        Ok(Store { docs, by_uri })
    }

    /// The file `uri` names, if exactly one does. Where a shared `$id` makes
    /// several candidates, the one in `registered` (the group schema's
    /// `externalSchema` option) decides.
    fn lookup(&self, uri: &str, registered: &[String]) -> Option<&str> {
        match self.by_uri.get(uri)?.as_slice() {
            [one] => Some(one),
            many => {
                let mut picked = many.iter().filter(|n| registered.contains(n));
                match (picked.next(), picked.next()) {
                    (Some(one), None) => Some(one),
                    _ => None,
                }
            }
        }
    }

    /// The base URI of the document `name` when retrieved by `retrieval`:
    /// its own identifier, resolved against `retrieval`, or `retrieval`.
    fn base(&self, name: &str, retrieval: &Url) -> Url {
        let doc = &self.docs[name];
        doc.get(id_keyword(doc))
            .and_then(Value::as_str)
            .and_then(|id| retrieval.join(id).ok())
            .map(defragment)
            .unwrap_or_else(|| retrieval.clone())
    }

    /// The external schemas for the root schema `root`: every SchemaStore
    /// document its references reach, transitively, keyed by the URI the
    /// reference resolves to. A reference that resolves within its own
    /// document (to its base or an embedded identifier) is not external,
    /// and one that names no SchemaStore file is left out.
    fn externals(&self, root: &str, registered: &[String]) -> BTreeMap<String, Value> {
        let retrieval = Url::parse(&format!("https://{}/{root}", HOSTS[0])).expect("valid URL");
        let mut out = BTreeMap::new();
        let mut walked = BTreeSet::from([root.to_string()]);
        let mut queue = vec![(root.to_string(), self.base(root, &retrieval))];
        while let Some((name, base)) = queue.pop() {
            let doc = &self.docs[&name];
            let mut ids = BTreeSet::from([base.to_string()]);
            let mut refs = Vec::new();
            references(doc, &base, id_keyword(doc), &mut ids, &mut refs);
            for uri in refs {
                let key = uri.to_string();
                if ids.contains(&key) || out.contains_key(&key) {
                    continue;
                }
                let Some(target) = self.lookup(&key, registered) else { continue };
                out.insert(key, self.docs[target].clone());
                if walked.insert(target.to_string()) {
                    queue.push((target.to_string(), self.base(target, &uri)));
                }
            }
        }
        out
    }
}

/// Collect, from `value` under base URI `base`, the identifiers it embeds
/// (resolved, into `ids`) and the documents its `$ref`s name (resolved and
/// without fragments, into `refs`).
fn references(value: &Value, base: &Url, id_keyword: &str, ids: &mut BTreeSet<String>, refs: &mut Vec<Url>) {
    match value {
        Value::Object(map) => {
            let mut base = base.clone();
            if let Some(id) = map.get(id_keyword).and_then(Value::as_str).filter(|id| !id.starts_with('#'))
                && let Ok(uri) = base.join(id)
            {
                base = defragment(uri);
                ids.insert(base.to_string());
            }
            if let Some(r) = map.get("$ref").and_then(Value::as_str)
                && let Ok(uri) = base.join(r)
            {
                refs.push(defragment(uri));
            }
            for (k, v) in map {
                if !DATA_KEYWORDS.contains(&k.as_str()) {
                    references(v, &base, id_keyword, ids, refs);
                }
            }
        }
        Value::Array(items) => {
            for v in items {
                references(v, base, id_keyword, ids, refs);
            }
        }
        _ => {}
    }
}

/// Files SchemaStore's runner ignores in a test directory: editor backups
/// and lock files.
fn ignored(name: &str) -> bool {
    name == ".DS_Store" || name.starts_with('#') || name.starts_with(".#") || name.ends_with('~')
}

/// The instance files in `dir`, sorted by name; none if it doesn't exist.
fn instance_files(dir: &Path) -> Result<Vec<String>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_file() && !ignored(&name) {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// One instance file as JSON, or why it is skipped.
fn instance(path: &Path, datetimes: &mut usize) -> std::result::Result<Value, &'static str> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default();
    let text = std::fs::read_to_string(path).map_err(|_| "unreadable")?;
    match ext {
        "json" => serde_json::from_str(&text).map_err(|_| "JSON parse error"),
        "yaml" | "yml" => formats::yaml(&text).map_err(|e| match e {
            YamlError::MultiDocument => "multi-document YAML",
            YamlError::Invalid => "YAML parse error",
        }),
        "toml" => match formats::toml(&text) {
            Ok((v, n)) => {
                *datetimes += n;
                Ok(v)
            }
            Err(_) => Err("TOML parse error"),
        },
        _ => Err("unsupported extension"),
    }
}

/// A group description: the schema's `title` with whitespace collapsed, or
/// the file name without `.json`.
fn description(schema: &Value, stem: &str) -> String {
    let title = schema.get("title").and_then(Value::as_str).unwrap_or_default();
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() { stem.to_string() } else { title }
}

/// `n reason, n reason` from counts, or `none`.
fn counts(map: &BTreeMap<&str, usize>) -> String {
    if map.is_empty() {
        return "none".to_string();
    }
    map.iter().map(|(reason, n)| format!("{n} {reason}")).collect::<Vec<_>>().join(", ")
}

/// Load every schema under `root` (a SchemaStore checkout) that has an
/// instance, in file name order.
pub fn load(root: &Path) -> Result<Loaded> {
    let src = root.join("src");
    let validation = Validation::load(&src.join("schema-validation.jsonc"))?;
    let store = Store::load(&src.join("schemas").join("json"))?;

    let mut groups = Vec::new();
    let mut without_instances = 0;
    let mut skipped_schemas: BTreeMap<&str, usize> = BTreeMap::new();
    let mut skipped_files: BTreeMap<&str, usize> = BTreeMap::new();
    let mut files = 0;
    let mut datetimes = 0;
    for (name, schema) in &store.docs {
        // SchemaStore's runner names test directories this way, replacing
        // the first `.json` only.
        let stem = name.replacen(".json", "", 1);
        let mut instances = Vec::new();
        for (dir, valid) in [("test", true), ("negative_test", false)] {
            for file in instance_files(&src.join(dir).join(&stem))? {
                instances.push((format!("{dir}/{stem}/{file}"), valid));
            }
        }
        if instances.is_empty() {
            without_instances += 1;
            continue;
        }
        let draft = match dialect(schema) {
            _ if validation.skiptest.contains(name) => Err("skiptest"),
            d => d,
        };
        let draft = match draft {
            Ok(d) => d,
            Err(reason) => {
                *skipped_schemas.entry(reason).or_default() += 1;
                continue;
            }
        };
        let mut cases = Vec::new();
        for (rel, valid) in instances {
            files += 1;
            match instance(&src.join(&rel), &mut datetimes) {
                Ok(data) => cases.push(Case { description: rel, data, valid }),
                Err(reason) => *skipped_files.entry(reason).or_default() += 1,
            }
        }
        if cases.is_empty() {
            *skipped_schemas.entry("no instance loaded").or_default() += 1;
            continue;
        }
        let registered = validation.external.get(name).map(Vec::as_slice).unwrap_or_default();
        groups.push(Group {
            draft: draft.to_string(),
            file: format!("schemastore/{name}"),
            tier: Tier::SchemaStore,
            description: description(schema, &stem),
            schema: schema.clone(),
            external_schemas: store.externals(name, registered),
            cases,
        });
    }
    let loaded_files: usize = groups.iter().map(|g| g.cases.len()).sum();
    let mut summary = format!(
        "schemastore: {} groups from {} schemas with instances ({} without, not loaded); schemas skipped: {}; \
         {loaded_files} of {files} instance files loaded, skipped: {}",
        groups.len(),
        groups.len() + skipped_schemas.values().sum::<usize>(),
        without_instances,
        counts(&skipped_schemas),
        counts(&skipped_files),
    );
    if datetimes > 0 {
        summary.push_str(&format!("; {datetimes} TOML datetimes as strings"));
    }
    Ok(Loaded { groups, summary })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    /// A scratch SchemaStore checkout with the given (path under `src/`,
    /// contents) pairs and a `schema-validation.jsonc` unless one is given.
    fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("bakeoff-schemastore-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src/schemas/json")).unwrap();
        std::fs::write(root.join("src/schema-validation.jsonc"), "{\"skiptest\": []}").unwrap();
        for (rel, text) in files {
            let path = root.join("src").join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        root
    }

    fn schema(id: &str, rest: &str) -> String {
        format!(r#"{{"$schema": "http://json-schema.org/draft-07/schema#", "$id": "{id}"{rest}}}"#)
    }

    #[test]
    fn dialects() {
        let d = |s: &str| dialect(&json!({"$schema": s}));
        assert_eq!(d("http://json-schema.org/draft-04/schema#"), Ok("draft4"));
        assert_eq!(d("https://json-schema.org/draft-06/schema"), Ok("draft6"));
        assert_eq!(d("http://json-schema.org/draft-07/schema"), Ok("draft7"));
        assert_eq!(d("https://json-schema.org/draft/2019-09/schema"), Ok("draft2019-09"));
        assert_eq!(d("http://json-schema.org/draft/2020-12/schema#"), Ok("draft2020-12"));
        assert_eq!(d("http://json-schema.org/draft-03/schema#"), Err("draft 3"));
        assert_eq!(d("https://example.com/meta"), Err("unrecognized $schema"));
        assert_eq!(dialect(&json!({})), Err("no $schema"));
    }

    #[test]
    fn groups_cases_and_skips() {
        let root = tree(
            "groups",
            &[
                ("schemas/json/a.json", &schema("https://json.schemastore.org/a.json", r##", "title": "The\n  A""##)),
                ("schemas/json/b.json", &schema("https://json.schemastore.org/b.json", "")),
                ("schemas/json/c.json", r#"{"$schema": "http://json-schema.org/draft-03/schema#"}"#),
                ("schemas/json/d.json", &schema("https://json.schemastore.org/d.json", "")),
                ("schemas/json/e.json", &schema("https://json.schemastore.org/e.json", "")),
                ("test/a/one.json", "1.000000000000000000001"),
                ("test/a/two.yaml", "x: yes\n"),
                ("test/a/three.toml", "x = 1979-05-27\n"),
                ("test/a/#lock", "junk"),
                ("negative_test/a/bad.yml", "a: 1\n---\nb: 2\n"),
                ("negative_test/a/worse.json", "[1"),
                ("negative_test/a/odd.txt", "1"),
                ("negative_test/a/neg.json", "{}"),
                ("test/c/one.json", "1"),
                ("test/d/one.json", "{"),
                ("schema-validation.jsonc", "{\"skiptest\": [\n  // why\n  \"e.json\",\n]}"),
                ("test/e/one.json", "1"),
            ],
        );
        let loaded = load(&root).unwrap();
        assert_eq!(loaded.groups.len(), 1);
        let g = &loaded.groups[0];
        assert_eq!(g.id(), "schemastore/a.json::The A");
        assert_eq!((g.draft.as_str(), g.tier), ("draft7", Tier::SchemaStore));
        let cases: Vec<(&str, bool)> = g.cases.iter().map(|c| (c.description.as_str(), c.valid)).collect();
        assert_eq!(
            cases,
            [("test/a/one.json", true), ("test/a/three.toml", true), ("test/a/two.yaml", true), ("negative_test/a/neg.json", false)]
        );
        assert_eq!(g.cases[0].data.to_string(), "1.000000000000000000001");
        assert_eq!(g.cases[1].data, json!({"x": "1979-05-27"}));
        assert_eq!(g.cases[2].data, json!({"x": "yes"}));
        assert!(g.matches("schemastore/a"));
        assert_eq!(
            loaded.summary,
            "schemastore: 1 groups from 4 schemas with instances (1 without, not loaded); schemas skipped: \
             1 draft 3, 1 no instance loaded, 1 skiptest; 4 of 8 instance files loaded, skipped: \
             2 JSON parse error, 1 multi-document YAML, 1 unsupported extension; 1 TOML datetimes as strings"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn external_schemas_follow_references() {
        let root = tree(
            "externals",
            &[
                // Root: a hosted absolute ref, a relative ref resolved
                // against `$id`, a ref to itself, a ref outside SchemaStore,
                // and a ref inside `default` that isn't one.
                (
                    "schemas/json/root.json",
                    &schema(
                        "https://json.schemastore.org/root.json",
                        r##", "properties": {
                            "a": {"$ref": "https://www.schemastore.org/a.json#/definitions/x"},
                            "b": {"$ref": "b"},
                            "self": {"$ref": "root.json#/properties/a"},
                            "out": {"$ref": "https://example.com/out.json"},
                            "data": {"default": {"$ref": "nowhere.json"}}
                        }"##,
                    ),
                ),
                // Retrieved as www, declares the json host; its relative ref
                // resolves against that.
                ("schemas/json/a.json", &schema("https://json.schemastore.org/a.json", r#", "$ref": "c.json""#)),
                // Known by its `$id` alone, and embedding an id that a ref
                // inside it uses.
                (
                    "schemas/json/b-file.json",
                    &schema(
                        "https://json.schemastore.org/b",
                        r#", "definitions": {"p": {"$id": "inner", "type": "string"}}, "$ref": "inner""#,
                    ),
                ),
                ("schemas/json/c.json", &schema("https://json.schemastore.org/c.json", "")),
                // Two files share an `$id`; the root's registration picks.
                ("schemas/json/d1.json", &schema("https://example.org/d.json", "")),
                ("schemas/json/d2.json", &schema("https://example.org/d.json", "")),
                ("schemas/json/e.json", &schema("https://json.schemastore.org/e.json", r#", "$ref": "https://example.org/d.json""#)),
                ("test/root/one.json", "1"),
                ("test/e/one.json", "1"),
                ("schema-validation.jsonc", r#"{"skiptest": [], "options": {"e.json": {"externalSchema": ["d2.json"]}}}"#),
            ],
        );
        let loaded = load(&root).unwrap();
        let keys = |i: usize| loaded.groups[i].external_schemas.keys().cloned().collect::<Vec<_>>();
        assert_eq!(loaded.groups[1].file, "schemastore/root.json");
        assert_eq!(
            keys(1),
            ["https://json.schemastore.org/b", "https://json.schemastore.org/c.json", "https://www.schemastore.org/a.json"]
        );
        assert_eq!(loaded.groups[0].file, "schemastore/e.json");
        assert_eq!(keys(0), ["https://example.org/d.json"]);
        assert_eq!(loaded.groups[0].external_schemas["https://example.org/d.json"], store_doc(&root, "d2.json"));
        let _ = std::fs::remove_dir_all(&root);
    }

    fn store_doc(root: &Path, name: &str) -> Value {
        serde_json::from_str(&std::fs::read_to_string(root.join("src/schemas/json").join(name)).unwrap()).unwrap()
    }
}
