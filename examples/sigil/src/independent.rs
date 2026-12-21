//! An independent reader over exported catalog data. It implements `nexus::association::Discovery` from
//! the portable JSON alone and links only NEXUS (for the trait, the types and the canonical parser). It is what a
//! game's own code, a script, or a tool in another language would do: read the data, answer the same questions.
//!
//! It deliberately knows nothing about `sigil`. A catalog is a list of registered references and a list of
//! contributions `(reference, scope, symbol)`. An answer is the distinct set of visible active references carrying
//! a symbol, or the distinct visible symbols a reference carries, each in NEXUS's stable order.
use nexus::association::Discovery;
use nexus::{json, ErrorCode, NexusError, RecordRef, Result, SymbolKind, Value};
use std::collections::{BTreeMap, BTreeSet};

type Key = (SymbolKind, String);

fn invalid(m: impl Into<String>) -> NexusError {
    NexusError::new(ErrorCode::InvalidSchema, m)
}
fn strict(v: &Value, allowed: &[&str]) -> Result<()> {
    let m = v.as_map().ok_or_else(|| invalid("expected object"))?;
    if m.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err(invalid("unexpected field"));
    }
    Ok(())
}
fn unknown(_at: &str) -> NexusError {
    NexusError::new(ErrorCode::UnknownReference, "unknown endpoint")
}

#[derive(Default)]
struct Registration {
    owner: Option<String>,
    retired: bool,
    /// symbol -> contributing scopes
    edges: BTreeMap<Key, BTreeSet<String>>,
}

/// A read-only catalog over the portable `blackaxiom.sigil` v1 data.
pub struct IndependentCatalog {
    package: String,
    version: String,
    /// Declared marks, plus every symbol the imports define, as `(kind, id)`.
    symbols: BTreeSet<Key>,
    /// Scopes withheld from public views.
    private: BTreeSet<String>,
    refs: BTreeMap<RecordRef, Registration>,
}

impl IndependentCatalog {
    /// Parses and validates the source. Unknown fields, duplicate references, duplicate same-scope edges, an
    /// association to an undeclared symbol or an unregistered reference are refused: this reader is strict, so a
    /// pack that loads here loads in SIGIL.
    pub fn parse(text: &str) -> Result<Self> {
        let v = json::parse(text)?;
        let fields: BTreeSet<&str> = [
            "format",
            "format_version",
            "package_id",
            "version",
            "marks",
            "imports",
            "private_scopes",
            "references",
            "associations",
        ]
        .into_iter()
        .collect();
        if let Value::Map(m) = &v {
            for k in m.keys() {
                if !fields.contains(k.as_str()) {
                    return Err(invalid(format!("unexpected field {k}")));
                }
            }
        }
        let str_of = |k: &str| {
            v.get(k)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| invalid(format!("{k} must be a string")))
        };
        if str_of("format")? != "blackaxiom.sigil"
            || v.get("format_version").and_then(Value::as_int) != Some(1)
        {
            return Err(NexusError::new(
                ErrorCode::IncompatibleVersion,
                "expected blackaxiom.sigil v1",
            ));
        }
        let package = str_of("package_id")?;
        nexus::QualifiedId::parse(&package)?;
        let version = str_of("version")?;
        for key in [
            "marks",
            "references",
            "associations",
            "private_scopes",
            "imports",
        ] {
            if v.get(key).is_none() && matches!(key, "private_scopes" | "imports") {
                continue;
            }
            if v.get(key).and_then(Value::as_list).is_none() {
                return Err(invalid(format!("expected array {key}")));
            }
        }
        if version.is_empty() {
            return Err(invalid("empty version"));
        }
        let list = |k: &str| {
            v.get(k)
                .and_then(Value::as_list)
                .map(<[Value]>::to_vec)
                .unwrap_or_default()
        };

        // Symbols: every kind and id the embedded symbol files define, in their pinned copies.
        let mut symbols = BTreeSet::new();
        let mut packages = BTreeSet::from([package.clone()]);
        let mut vocabulary = nexus::Vocabulary::new();
        for file in list("imports") {
            let mut part = nexus::Vocabulary::new();
            part.add_file(&file)?;
            let owner = nexus::message::req_str(&file, "package_id")?;
            nexus::QualifiedId::parse(&owner)?;
            if !packages.insert(owner)
                || nexus::message::req_str(&file, "version")?.is_empty()
                || nexus::message::req_str(&file, "hash")? != part.hash()
                || file
                    .get("symbols")
                    .and_then(Value::as_list)
                    .map(|v| v.len())
                    != Some(part.len())
            {
                return Err(invalid("duplicate or unpinned import"));
            }
            for s in part.symbols() {
                if let Some(old) = vocabulary.get(s.kind, &s.id) {
                    if old.owner != s.owner || old.version != s.version || old.hash != s.hash {
                        return Err(NexusError::new(
                            ErrorCode::IncompatibleVersion,
                            "conflicting import",
                        ));
                    }
                }
                vocabulary.define(s.clone())?;
                symbols.insert((s.kind, s.id.clone()));
            }
        }
        for m in list("marks") {
            let id = m.as_str().ok_or_else(|| invalid("marks must be strings"))?;
            nexus::QualifiedId::parse(id)?;
            if !symbols.insert((SymbolKind::Mark, id.to_owned())) {
                return Err(NexusError::new(
                    ErrorCode::DuplicateConflict,
                    format!("duplicate mark {id}"),
                ));
            }
        }
        for (kind, id) in &symbols {
            if *kind == SymbolKind::Mark && !vocabulary.contains(*kind, id) {
                vocabulary.define(nexus::Symbol::new(
                    *kind,
                    id,
                    &package,
                    &version,
                    Value::map([]),
                )?)?;
            }
        }
        if !vocabulary.unresolved_in_definitions().is_empty() {
            return Err(unknown("imports"));
        }
        let mut private = BTreeSet::new();
        for p in list("private_scopes") {
            let p = p
                .as_str()
                .ok_or_else(|| invalid("private_scopes must be strings"))?;
            nexus::QualifiedId::parse(p)?;
            if !private.insert(p.to_owned()) {
                return Err(invalid("repeated private scope"));
            }
        }

        let mut refs: BTreeMap<RecordRef, Registration> = BTreeMap::new();
        let mut domains = BTreeMap::new();
        for (i, r) in list("references").iter().enumerate() {
            strict(
                r,
                &["instance_id", "namespace", "local_id", "scope", "retired"],
            )?;
            let key = RecordRef::from_value(r)?;
            let scope = r
                .get("scope")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid("reference needs a scope"))?;
            nexus::QualifiedId::parse(scope)?;
            if key
                .instance_id
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
                || key.instance_id.len() + key.namespace.len() + key.local_id.len() > 4096
            {
                return Err(invalid("invalid reference"));
            }
            if domains
                .insert(
                    (key.instance_id.clone(), key.namespace.clone()),
                    scope.to_owned(),
                )
                .is_some_and(|existing| existing != scope)
            {
                return Err(NexusError::new(
                    ErrorCode::DuplicateConflict,
                    "conflicting domain owner",
                ));
            }
            let retired = match r.get("retired") {
                None => false,
                Some(Value::Bool(b)) => *b,
                Some(_) => return Err(invalid("retired must be boolean")),
            };
            if refs.contains_key(&key) {
                return Err(NexusError::new(
                    ErrorCode::DuplicateConflict,
                    format!("references/{i}: duplicate {key}"),
                ));
            }
            refs.insert(
                key,
                Registration {
                    owner: Some(scope.to_owned()),
                    retired,
                    edges: BTreeMap::new(),
                },
            );
        }
        for (i, a) in list("associations").iter().enumerate() {
            let r = a
                .get("reference")
                .ok_or_else(|| invalid("association needs a reference"))?;
            let key = RecordRef::from_value(r)?;
            let scope = a
                .get("scope")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid("association needs a scope"))?;
            nexus::QualifiedId::parse(scope)?;
            strict(a, &["scope", "reference", "symbol"])?;
            strict(r, &["instance_id", "namespace", "local_id"])?;
            strict(nexus::message::req(a, "symbol")?, &["kind", "id"])?;
            let kind = SymbolKind::parse(
                a.get("symbol")
                    .and_then(|s| s.get("kind"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("symbol needs a kind"))?,
            )
            .ok_or_else(|| invalid("unknown symbol kind"))?;
            let id = a
                .get("symbol")
                .and_then(|s| s.get("id"))
                .and_then(Value::as_str)
                .ok_or_else(|| invalid("symbol needs an id"))?
                .to_owned();
            if !symbols.contains(&(kind, id.clone())) {
                return Err(unknown(&format!("associations/{i}/symbol")));
            }
            let reg = refs
                .get_mut(&key)
                .ok_or_else(|| unknown(&format!("associations/{i}/reference")))?;
            if !reg
                .edges
                .entry((kind, id))
                .or_default()
                .insert(scope.to_owned())
            {
                return Err(NexusError::new(
                    ErrorCode::DuplicateConflict,
                    format!("associations/{i}: duplicate edge"),
                ));
            }
        }
        Ok(IndependentCatalog {
            package,
            version,
            symbols,
            private,
            refs,
        })
    }

    pub fn package_id(&self) -> &str {
        &self.package
    }
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The public projection: references owned by a private scope and contributions from private scopes are
    /// omitted, exactly as SIGIL's `public()` omits them.
    pub fn public(&self) -> IndependentCatalog {
        let mut refs = BTreeMap::new();
        for (k, r) in &self.refs {
            if r.retired || r.owner.as_ref().is_some_and(|o| self.private.contains(o)) {
                continue;
            }
            let mut edges = BTreeMap::new();
            for (sym, scopes) in &r.edges {
                let visible: BTreeSet<String> = scopes
                    .iter()
                    .filter(|s| !self.private.contains(*s))
                    .cloned()
                    .collect();
                if !visible.is_empty() {
                    edges.insert(sym.clone(), visible);
                }
            }
            refs.insert(
                k.clone(),
                Registration {
                    owner: r.owner.clone(),
                    retired: r.retired,
                    edges,
                },
            );
        }
        IndependentCatalog {
            package: self.package.clone(),
            version: self.version.clone(),
            symbols: self.symbols.clone(),
            private: BTreeSet::new(),
            refs,
        }
    }

    fn visible(&self, r: &RecordRef) -> Result<&Registration> {
        self.refs
            .get(r)
            .filter(|g| !g.retired)
            .ok_or_else(|| unknown("labels/reference"))
    }
}

impl Discovery for IndependentCatalog {
    fn find(&self, kind: SymbolKind, id: &str) -> Result<Vec<RecordRef>> {
        let key = (kind, id.to_owned());
        if !self.symbols.contains(&key) {
            return Err(unknown("find/symbol"));
        }
        // BTreeMap iteration is already the three-field order, and distinct by construction.
        Ok(self
            .refs
            .iter()
            .filter(|(_, g)| !g.retired && g.edges.contains_key(&key))
            .map(|(r, _)| r.clone())
            .collect())
    }

    fn labels(&self, reference: &RecordRef) -> Result<Vec<Key>> {
        let g = self.visible(reference)?;
        // Serialized kind order then id (SG01): the UTF-8 order of the kind's name, `action` < `attribute` < … <
        // `unit`. That is not the enum's declaration order (`entity_type` is declared first and sorts late), so sort
        // by `as_str`, never by the discriminant.
        let mut out: Vec<Key> = g.edges.keys().cloned().collect();
        out.sort_by(|a, b| (a.0.as_str(), &a.1).cmp(&(b.0.as_str(), &b.1)));
        out.dedup();
        Ok(out)
    }
}
