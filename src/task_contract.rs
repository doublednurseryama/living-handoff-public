//! Read-only task specifications. These are declarations, never execution grants.
use crate::Result;
use clap::Args;
use serde::{
    de::{self, MapAccess, SeqAccess, Visitor},
    Deserialize, Deserializer, Serialize,
};
use serde_json::{Map, Value};
use std::{
    collections::HashSet,
    fmt,
    hash::Hash,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
};
use uuid::Uuid;
mod readiness;

pub(crate) use readiness::Assessment;

/// C3-B toolchain preflight for the fixed `cargo test --offline --locked` recipe
/// launched through GNU `timeout`.
pub(crate) fn fixed_recipe_toolchain(root: &Path) -> Vec<Value> {
    readiness::probe_tools(root, &["GNU timeout", "cargo", "rustc"])
}

pub const MAX_BYTES: usize = 65_536;
const MAX_STRING: usize = 4096;
const MAX_ITEMS: usize = 32;
const MAX_COMPONENTS: usize = 32;
const MAX_TREE_BYTES: usize = 1_048_576;
const MAX_CHAIN_BYTES: usize = 8 * MAX_TREE_BYTES;
const MAX_TREE_ENTRIES: usize = 16_384;

#[derive(Args)]
pub struct Selection {
    #[arg(long, requires = "contract_commit")]
    task_contract: Option<String>,
    #[arg(long, requires = "task_contract")]
    contract_commit: Option<String>,
    /// Compare declared identity with an explicitly supplied expectation, not ownership.
    #[arg(long, requires = "task_contract")]
    expected_project_id: Option<String>,
}

// Every nested object rejects unknown fields. A separate recursive visitor below
// rejects duplicate keys before conversion to these types (Value alone does not).
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Contract {
    schema: u32,
    project_id: String,
    task_id: String,
    objective: String,
    source: Source,
    inputs: Vec<String>,
    prerequisites: Prerequisites,
    outputs: Vec<Output>,
    checks: Vec<Check>,
    acceptance: Vec<Criterion>,
    requested_scope: Scope,
    evidence_refs: Vec<EvidenceRef>,
    continuation: Continuation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    supersedes: Option<Reference>,
}

pub(crate) struct SelectedContract<'a> {
    commit: &'a str,
    document: &'a str,
    oid: String,
    specification: Contract,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    base: Baseline,
    require_clean_start: bool,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Baseline {
    SelectedContractCommit,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Prerequisites {
    os: String,
    tools: Vec<String>,
    network_required: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Output {
    SourceChange {
        id: String,
        path: String,
    },
    TextFile {
        id: String,
        path: String,
        expected_utf8: String,
    },
}
impl Output {
    fn id(&self) -> &str {
        match self {
            Self::SourceChange { id, .. } | Self::TextFile { id, .. } => id,
        }
    }
    fn path(&self) -> &str {
        match self {
            Self::SourceChange { path, .. } | Self::TextFile { path, .. } => path,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Check {
    id: String,
    recipe: Recipe,
    expected_exit: i32,
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub(crate) enum Recipe {
    #[serde(rename = "cargo-test-offline-locked")]
    CargoTestOfflineLocked,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Criterion {
    id: String,
    description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    check_refs: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    output_refs: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    operations: Vec<Operation>,
    allowed_tracked_edits: Vec<String>,
    generated_paths: Vec<String>,
    forbidden: Vec<Restriction>,
}
#[derive(Deserialize, Serialize, Eq, PartialEq, Hash)]
#[serde(rename_all = "snake_case")]
enum Operation {
    ReadProject,
    EditListedSource,
    CommitSyntheticChange,
    Checkpoint,
    RequestFixedCheck,
}
#[derive(Deserialize, Serialize, Eq, PartialEq, Hash)]
#[serde(rename_all = "snake_case")]
enum Restriction {
    NetworkAccess,
    DependencyChanges,
    TestChanges,
    ContractChanges,
    RemoteChanges,
    PrivilegedOperations,
    Deployment,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum EvidenceRef {
    RepositoryFile {
        id: String,
        commit: String,
        path: String,
    },
    JournalEvent {
        id: String,
        event_id: String,
    },
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    commit: String,
    path: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Continuation {
    steps: Vec<String>,
    stop_if: Vec<String>,
}

// Recursive JSON duplicate-key detection, including decoded/escaped keys.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct JsonVisitor;
        impl<'de> Visitor<'de> for JsonVisitor {
            type Value = Unique;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("bounded JSON with unique keys")
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                mut access: M,
            ) -> std::result::Result<Unique, M::Error> {
                let mut map = Map::new();
                while let Some(key) = access.next_key::<String>()? {
                    if key.len() > MAX_STRING || map.len() >= MAX_ITEMS {
                        return Err(de::Error::custom("object limit exceeded"));
                    }
                    if map.contains_key(&key) {
                        return Err(de::Error::custom("duplicate JSON key"));
                    }
                    map.insert(key, access.next_value::<Unique>()?.0);
                }
                Ok(Unique(Value::Object(map)))
            }
            fn visit_seq<S: SeqAccess<'de>>(
                self,
                mut access: S,
            ) -> std::result::Result<Unique, S::Error> {
                let mut values = Vec::new();
                while let Some(value) = access.next_element::<Unique>()? {
                    if values.len() >= MAX_ITEMS {
                        return Err(de::Error::custom("collection limit exceeded"));
                    }
                    values.push(value.0);
                }
                Ok(Unique(Value::Array(values)))
            }
            fn visit_str<E: de::Error>(self, s: &str) -> std::result::Result<Unique, E> {
                if s.len() > MAX_STRING {
                    return Err(E::custom("string limit exceeded"));
                }
                Ok(Unique(Value::String(s.into())))
            }
            fn visit_string<E: de::Error>(self, s: String) -> std::result::Result<Unique, E> {
                self.visit_str(&s)
            }
            fn visit_bool<E: de::Error>(self, b: bool) -> std::result::Result<Unique, E> {
                Ok(Unique(Value::Bool(b)))
            }
            fn visit_i64<E: de::Error>(self, n: i64) -> std::result::Result<Unique, E> {
                Ok(Unique(n.into()))
            }
            fn visit_u64<E: de::Error>(self, n: u64) -> std::result::Result<Unique, E> {
                Ok(Unique(n.into()))
            }
            fn visit_f64<E: de::Error>(self, n: f64) -> std::result::Result<Unique, E> {
                serde_json::Number::from_f64(n)
                    .map(|v| Unique(v.into()))
                    .ok_or_else(|| E::custom("invalid number"))
            }
            fn visit_unit<E: de::Error>(self) -> std::result::Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
        }
        d.deserialize_any(JsonVisitor)
    }
}

/// Raw bytes of a regular blob at `document` in `commit`, read through the same
/// verified commit/tree/blob chain as contract selection (no filters, fetch or
/// working-tree access). Fails for absent, ignored, untracked or non-regular paths.
pub(crate) fn subject_blob(root: &Path, commit: &str, document: &str) -> Result<Vec<u8>> {
    commit_id(commit)?;
    path(document)?;
    let hash_len = match git(root, &["rev-parse", "--show-object-format"])?.as_str() {
        "sha1" => 40,
        "sha256" => 64,
        _ => return Err("unsupported Git object hash format".into()),
    };
    require(
        commit.len() == hash_len,
        "commit identity does not match object format",
    )?;
    Ok(selected_blob(root, commit, document, hash_len)?.1)
}

/// Bounded JSON parse that rejects duplicate keys at every nesting level.
pub(crate) fn unique_json(bytes: &[u8]) -> std::result::Result<Value, serde_json::Error> {
    serde_json::from_slice::<Unique>(bytes).map(|document| document.0)
}

fn require(condition: bool, message: &str) -> Result<()> {
    if !condition {
        return Err(format!("task contract: {message}").into());
    }
    Ok(())
}
pub(crate) fn uuid(value: &str) -> Result<()> {
    let parsed = Uuid::parse_str(value).map_err(|_| "task contract: invalid UUID")?;
    require(
        !parsed.is_nil() && parsed.to_string() == value,
        "noncanonical or nil UUID",
    )
}
pub(crate) fn commit_id(value: &str) -> Result<()> {
    require(
        matches!(value.len(), 40 | 64)
            && value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "full lowercase commit identity required",
    )
}
pub(crate) fn path(value: &str) -> Result<()> {
    require(
        !value.is_empty() && value.len() <= 1024,
        "invalid path length",
    )?;
    require(
        value.split('/').count() <= MAX_COMPONENTS,
        "path component limit exceeded",
    )?;
    for part in value.split('/') {
        require(
            !part.is_empty()
                && part.len() <= 255
                && part != "."
                && part != ".."
                && !part.eq_ignore_ascii_case(".git")
                && !part.eq_ignore_ascii_case(".handoff")
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)),
            "invalid or escaping path",
        )?;
    }
    Ok(())
}
fn nonempty(values: &[String]) -> Result<()> {
    require(
        !values.is_empty() && values.iter().all(|s| !s.trim().is_empty()),
        "nonempty strings required",
    )
}
fn unique<T: Eq + Hash>(values: &[T]) -> Result<()> {
    require(
        values.iter().collect::<HashSet<_>>().len() == values.len(),
        "duplicate collection entry",
    )
}
pub(crate) fn validate_identifier(id: &str) -> Result<()> {
    require(
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)),
        "invalid identifier",
    )
}

fn identifier<'a>(ids: &mut HashSet<&'a str>, id: &'a str) -> Result<()> {
    validate_identifier(id)?;
    require(ids.insert(id), "duplicate identifier")
}

fn parse(bytes: &[u8]) -> Result<Contract> {
    require(bytes.len() <= MAX_BYTES, "document exceeds 64 KiB")?;
    // Debug-escape parser diagnostics: unknown keys/enum values are untrusted
    // strings and must not emit terminal control sequences through stderr.
    let document: Unique = serde_json::from_slice(bytes)
        .map_err(|e| format!("task contract JSON error: {:?}", e.to_string()))?;
    let c: Contract = serde_json::from_value(document.0)
        .map_err(|e| format!("task contract field error: {:?}", e.to_string()))?;
    require(c.schema == 1, "unsupported contract schema")?;
    uuid(&c.project_id)?;
    uuid(&c.task_id)?;
    require(!c.objective.trim().is_empty(), "objective required")?;
    require(
        c.source.require_clean_start
            && !c.prerequisites.network_required
            && c.prerequisites.os == "linux",
        "version 1 requires clean-start offline Linux",
    )?;
    nonempty(&c.prerequisites.tools)?;
    unique(&c.prerequisites.tools)?;
    nonempty(&c.inputs)?;
    unique(&c.inputs)?;
    for input in &c.inputs {
        path(input)?;
    }
    let scope = &c.requested_scope;
    require(
        !scope.operations.is_empty(),
        "requested operations required",
    )?;
    unique(&scope.operations)?;
    unique(&scope.forbidden)?;
    nonempty(&scope.allowed_tracked_edits)?;
    unique(&scope.allowed_tracked_edits)?;
    for edit in &scope.allowed_tracked_edits {
        path(edit)?;
    }
    unique(&scope.generated_paths)?;
    for dir in &scope.generated_paths {
        require(
            dir.ends_with('/'),
            "generated directory must end with slash",
        )?;
        path(&dir[..dir.len() - 1])?;
    }
    require(
        !c.outputs.is_empty() && !c.checks.is_empty() && !c.acceptance.is_empty(),
        "outputs, checks and acceptance required",
    )?;
    let mut ids = HashSet::new();
    let mut output_paths = HashSet::new();
    for output in &c.outputs {
        identifier(&mut ids, output.id())?;
        path(output.path())?;
        require(output_paths.insert(output.path()), "duplicate output path")?;
        match output {
            Output::SourceChange { path, .. } => require(
                scope.allowed_tracked_edits.contains(path),
                "source output outside allowed edits",
            )?,
            Output::TextFile { path, .. } => require(
                scope
                    .generated_paths
                    .iter()
                    .any(|dir| path.starts_with(dir)),
                "artifact outside generated directories",
            )?,
        }
    }
    for check in &c.checks {
        identifier(&mut ids, &check.id)?;
        require(
            check.expected_exit == 0,
            "acceptance recipe must expect exit zero",
        )?;
    }
    for criterion in &c.acceptance {
        identifier(&mut ids, &criterion.id)?;
        require(
            !criterion.description.trim().is_empty()
                && !(criterion.check_refs.is_empty() && criterion.output_refs.is_empty()),
            "criterion description and references required",
        )?;
        unique(&criterion.check_refs)?;
        unique(&criterion.output_refs)?;
        for r in &criterion.check_refs {
            require(
                c.checks.iter().any(|check| &check.id == r),
                "dangling check reference",
            )?;
        }
        for r in &criterion.output_refs {
            require(
                c.outputs.iter().any(|output| output.id() == r),
                "dangling output reference",
            )?;
        }
    }
    for evidence in &c.evidence_refs {
        match evidence {
            EvidenceRef::RepositoryFile {
                id,
                commit,
                path: p,
            } => {
                identifier(&mut ids, id)?;
                commit_id(commit)?;
                path(p)?;
            }
            EvidenceRef::JournalEvent { id, event_id } => {
                identifier(&mut ids, id)?;
                uuid(event_id)?;
            }
        }
    }
    nonempty(&c.continuation.steps)?;
    nonempty(&c.continuation.stop_if)?;
    if let Some(r) = &c.supersedes {
        commit_id(&r.commit)?;
        path(&r.path)?;
    }
    Ok(c)
}

fn command(root: &Path) -> Command {
    let mut c = Command::new("git");
    c.args([
        "--no-replace-objects",
        "--literal-pathspecs",
        "-c",
        "protocol.allow=never",
        "-c",
        "core.fsmonitor=false",
        "-C",
    ])
    .arg(root)
    .env("GIT_NO_LAZY_FETCH", "1")
    .env("GIT_TERMINAL_PROMPT", "0")
    .env("GIT_OPTIONAL_LOCKS", "0");
    c
}
fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = command(root).args(args).output()?;
    require(
        output.status.success(),
        "local Git object lookup failed; no fetch or fallback",
    )?;
    Ok(String::from_utf8(output.stdout)?.trim().into())
}
fn read_child(mut child: std::process::Child, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let read = child
        .stdout
        .take()
        .ok_or("missing Git stdout")?
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes);
    if read.is_err() || bytes.len() > limit {
        let _ = child.kill();
    }
    let status = child.wait()?;
    require(
        read.is_ok() && status.success() && bytes.len() <= limit,
        "integrity: bounded Git read failed",
    )?;
    Ok(bytes)
}

// Git computes the repository-format hash of exactly this owned buffer. No -w,
// path, filters, working-tree fallback or second object read is involved.
fn verify_hash(root: &Path, kind: &str, oid: &str, bytes: &[u8]) -> Result<()> {
    let mut child = command(root)
        .args(["hash-object", "-t", kind, "--no-filters", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let write = child
        .stdin
        .take()
        .ok_or("missing Git stdin")?
        .write_all(bytes);
    if write.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return Err("task contract: integrity: Git raw-object hashing failed".into());
    }
    let output = read_child(child, 128)?;
    let actual = std::str::from_utf8(&output)?.trim();
    require(
        actual == oid,
        &format!("integrity: {kind} content identity mismatch for {oid}"),
    )
}

fn verified_object(
    root: &Path,
    oid: &str,
    kind: &str,
    hash_len: usize,
    budget: &mut usize,
) -> Result<Vec<u8>> {
    commit_id(oid)?;
    require(
        oid.len() == hash_len,
        "integrity: object identity has wrong hash format",
    )?;
    require(
        git(root, &["cat-file", "-t", oid])? == kind,
        "integrity: unexpected Git object type",
    )?;
    let limit = if kind == "tree" {
        MAX_TREE_BYTES
    } else {
        MAX_BYTES
    };
    let size: usize = git(root, &["cat-file", "-s", oid])?.parse()?;
    require(
        size <= limit,
        if kind == "tree" {
            "integrity: tree exceeds 1 MiB"
        } else {
            "object exceeds 64 KiB"
        },
    )?;
    require(
        size <= *budget,
        "integrity: selected object chain exceeds 8 MiB",
    )?;
    *budget -= size;
    let child = command(root)
        .args(["cat-file", kind, oid])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let bytes = read_child(child, size)?;
    require(
        bytes.len() == size,
        "integrity: Git object size changed while reading",
    )?;
    verify_hash(root, kind, oid, &bytes)?;
    Ok(bytes)
}

fn root_tree(commit: &[u8], hash_len: usize) -> Result<String> {
    let mut headers = commit
        .split(|b| *b == b'\n')
        .take_while(|line| !line.is_empty());
    let first = headers
        .next()
        .ok_or("integrity: missing commit tree header")?;
    let oid = std::str::from_utf8(
        first
            .strip_prefix(b"tree ")
            .ok_or("integrity: malformed commit tree header")?,
    )?;
    commit_id(oid)?;
    require(
        oid.len() == hash_len && !headers.any(|line| line.starts_with(b"tree ")),
        "integrity: invalid or duplicate commit tree header",
    )?;
    Ok(oid.into())
}

// Interpret the very bytes whose tree identity was verified, not a second ls-tree
// lookup. Other entries are bounded/parsed but their child objects are not read.
fn tree_entry(
    bytes: &[u8],
    component: &str,
    hash_len: usize,
    final_component: bool,
) -> Result<String> {
    let mut rest = bytes;
    let mut names = HashSet::new();
    let mut selected = None;
    while !rest.is_empty() {
        require(
            names.len() < MAX_TREE_ENTRIES,
            "integrity: tree entry limit exceeded",
        )?;
        let space = rest
            .iter()
            .position(|b| *b == b' ')
            .ok_or("integrity: malformed tree mode")?;
        let mode = &rest[..space];
        rest = &rest[space + 1..];
        let nul = rest
            .iter()
            .position(|b| *b == 0)
            .ok_or("integrity: malformed tree name")?;
        let name = &rest[..nul];
        rest = &rest[nul + 1..];
        require(
            !name.is_empty()
                && !name.contains(&b'/')
                && name != b"."
                && name != b".."
                && names.insert(name),
            "integrity: invalid or duplicate tree name",
        )?;
        let raw_len = hash_len / 2;
        require(
            rest.len() >= raw_len,
            "integrity: truncated tree object identity",
        )?;
        let oid = &rest[..raw_len];
        rest = &rest[raw_len..];
        if name == component.as_bytes() {
            require(
                if final_component {
                    mode == b"100644" || mode == b"100755"
                } else {
                    mode == b"40000" || mode == b"040000"
                },
                if final_component {
                    "document must be a regular tracked file"
                } else {
                    "intermediate component must be a Git tree"
                },
            )?;
            selected = Some(oid.iter().map(|b| format!("{b:02x}")).collect());
        }
    }
    selected.ok_or_else(|| "task contract: missing tracked path".into())
}

fn selected_blob(
    root: &Path,
    commit: &str,
    document: &str,
    hash_len: usize,
) -> Result<(String, Vec<u8>)> {
    let mut budget = MAX_CHAIN_BYTES;
    selected_blob_budget(root, commit, document, hash_len, &mut budget)
}

fn selected_blob_budget(
    root: &Path,
    commit: &str,
    document: &str,
    hash_len: usize,
    budget: &mut usize,
) -> Result<(String, Vec<u8>)> {
    let commit_bytes = verified_object(root, commit, "commit", hash_len, budget)?;
    let mut oid = root_tree(&commit_bytes, hash_len)?;
    let parts: Vec<_> = document.split('/').collect();
    for (index, part) in parts.iter().enumerate() {
        let bytes = verified_object(root, &oid, "tree", hash_len, budget)?;
        oid = tree_entry(&bytes, part, hash_len, index + 1 == parts.len())?;
    }
    let bytes = verified_object(root, &oid, "blob", hash_len, budget)?;
    Ok((oid, bytes))
}

impl Selection {
    pub(crate) fn fixed_check(
        &self,
        root: &Path,
        observed_commit: &str,
        check_id: String,
    ) -> Result<crate::execution::CheckIdentity> {
        let selected = self
            .load(root, observed_commit)?
            .ok_or("select a contract with --task-contract and --contract-commit")?;
        let specification = selected.specification;
        require(
            specification
                .requested_scope
                .operations
                .contains(&Operation::RequestFixedCheck),
            "contract does not request a fixed check",
        )?;
        let check = specification
            .checks
            .iter()
            .find(|check| check.id == check_id)
            .ok_or("check ID is not declared by the selected contract")?;
        Ok(crate::execution::CheckIdentity {
            project_id: specification.project_id,
            task_id: specification.task_id,
            selected_commit: selected.commit.to_owned(),
            document_path: selected.document.to_owned(),
            blob_id: selected.oid,
            check_id,
            recipe: check.recipe,
        })
    }

    pub(crate) fn load(
        &self,
        root: &Path,
        observed_commit: &str,
    ) -> Result<Option<SelectedContract<'_>>> {
        let Some(document) = &self.task_contract else {
            return Ok(None);
        };
        let commit = self
            .contract_commit
            .as_deref()
            .ok_or("contract commit required")?;
        commit_id(commit)?;
        path(document)?;
        let format = git(root, &["rev-parse", "--show-object-format"])?;
        let hash_len = match format.as_str() {
            "sha1" => 40,
            "sha256" => 64,
            _ => return Err("task contract: unsupported Git object hash format".into()),
        };
        require(
            commit.len() == hash_len,
            "commit identity does not match repository object format",
        )?;
        let (oid, bytes) = selected_blob(root, commit, document, hash_len)?;
        // Selection policy only: this trusts Git's other ancestry objects and
        // auxiliary graph metadata. It is not authenticated/verified lineage.
        require(command(root).args(["merge-base", "--is-ancestor", commit, observed_commit]).status()?.success(), "selected commit is not an ancestor of observed source; project selection must be reconciled explicitly")?;
        let specification = parse(&bytes)?;
        if let Some(expected) = &self.expected_project_id {
            uuid(expected)?;
            require(
                expected == &specification.project_id,
                "declared project UUID differs from explicit expectation",
            )?;
        }
        require(
            !specification
                .requested_scope
                .allowed_tracked_edits
                .contains(document),
            "selected contract cannot be an allowed edit",
        )?;
        if let Some(r) = &specification.supersedes {
            require(
                r.commit != commit || r.path != *document,
                "contract cannot supersede itself",
            )?;
        }
        Ok(Some(SelectedContract {
            commit,
            document,
            oid,
            specification,
        }))
    }
}

impl SelectedContract<'_> {
    pub(crate) fn legacy_context(&self) -> Value {
        let Self {
            commit,
            document,
            oid,
            specification,
        } = self;
        serde_json::json!({
            "schema": 1, "project_id": specification.project_id, "task_id": specification.task_id,
            "selected_commit": commit, "document_path": document, "blob_id": oid,
            "source_baseline": commit, "specification": specification,
            "content_identity": "verified_selected_commit_tree_blob_chain",
            "journal_binding": "not_established", "ownership": "declared_not_authenticated",
            "authorization": "Requested operations grant no execution permissions.",
            "readiness": "not_evaluated", "evidence_verification": "structural_only",
            "supersession_freshness": "unknown"
        })
    }

    pub(crate) fn assess(
        &self,
        root: &Path,
        observed: &crate::Revision,
        core: &crate::state::State<'_>,
        recent: &[crate::ExecutionEvidence],
    ) -> Result<Assessment> {
        readiness::assess(root, observed, core, recent, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../tests/fixtures/task-contract-v1.json");

    fn example() -> Value {
        serde_json::from_str(EXAMPLE).unwrap()
    }
    fn valid(v: &Value) -> bool {
        parse(&serde_json::to_vec(v).unwrap()).is_ok()
    }

    #[test]
    fn subprocess_reads_enforce_actual_limits_and_reject_failed_exits() {
        let root = std::env::temp_dir();
        let version = || {
            command(&root)
                .arg("--version")
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .unwrap()
        };
        assert!(read_child(version(), 128)
            .unwrap()
            .starts_with(b"git version "));
        // The byte stream is longer than these limits regardless of metadata.
        assert!(read_child(version(), 2).is_err());
        assert!(read_child(version(), 0).is_err());
        let failed = command(&root)
            .arg("--handoff-review-invalid-option")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        assert!(read_child(failed, 128).is_err());
    }

    #[test]
    fn raw_hashing_uses_exact_bytes_without_filters_or_object_writes() {
        for (format, blob_id, tree_id, commit_id) in [
            (
                "sha1",
                "5d6f323f46a5c09ea128ba6e85fa409bb23f95cf",
                "a77a3856cb7ced77ada9381c8a7e2d02e5747315",
                "6786d75b799f5075782f3900e9584519b0831ee5",
            ),
            (
                "sha256",
                "0d5d3dc275bef571aa0fe5db165f5128986c87f47c8f58daf51d7bdf0e358fbc",
                "9a703517e93cba3a1b478e2679ea5b4d841824f7142468fba63f4b3999471250",
                "d6d0493146c6a23270dc5e2c6a1385ca3913fd30854c83a67719b29a6120fd03",
            ),
        ] {
            let root = std::env::temp_dir().join(format!("handoff-raw-hash-{}", Uuid::new_v4()));
            std::fs::create_dir(&root).unwrap();
            git(&root, &["init", "-q", "--object-format", format]).unwrap();
            let marker = root.join("FILTER-RAN");
            std::fs::write(
                root.join(".gitattributes"),
                "* filter=integrity text eol=lf\n",
            )
            .unwrap();
            git(
                &root,
                &[
                    "config",
                    "filter.integrity.clean",
                    &format!("touch '{}'; cat", marker.display()),
                ],
            )
            .unwrap();
            let blob = b"raw\r\nbytes\0unchanged\n";
            let mut tree = b"100644 file.txt\0".to_vec();
            tree.extend(
                blob_id
                    .as_bytes()
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()),
            );
            let commit = format!("tree {tree_id}\nauthor Synthetic <fixture@example.invalid> 0 +0000\ncommitter Synthetic <fixture@example.invalid> 0 +0000\n\nraw commit\n");
            // Constants independently cross-checked with hashlib during the
            // pre-implementation experiment, including type/length headers.
            for (kind, oid, bytes) in [
                ("blob", blob_id, blob.as_slice()),
                ("tree", tree_id, tree.as_slice()),
                ("commit", commit_id, commit.as_bytes()),
            ] {
                verify_hash(&root, kind, oid, bytes).unwrap();
            }
            assert!(!marker.exists());
            fn files(dir: &Path) -> usize {
                std::fs::read_dir(dir)
                    .unwrap()
                    .map(|entry| {
                        let p = entry.unwrap().path();
                        if p.is_dir() {
                            files(&p)
                        } else {
                            1
                        }
                    })
                    .sum()
            }
            assert_eq!(files(&root.join(".git/objects")), 0);
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn malformed_chain_structures_nesting_and_traversal_limits_fail_safely() {
        assert!(tree_entry(b"invalid", "task.json", 40, true).is_err());
        assert!(tree_entry(b"100644 task.json\0", "task.json", 40, true).is_err());
        let entry = [b"100644 x\0".as_slice(), &[0; 20]].concat();
        assert!(tree_entry(
            &[entry.as_slice(), entry.as_slice()].concat(),
            "x",
            40,
            true
        )
        .is_err());
        assert!(root_tree(b"not a commit\n", 40).is_err());
        assert!(root_tree(
            format!("tree {}\ntree {}\n\n", "a".repeat(40), "b".repeat(40)).as_bytes(),
            40
        )
        .is_err());
        let mut tree = Vec::new();
        for i in 0..=MAX_TREE_ENTRIES {
            tree.extend_from_slice(format!("100644 f{i:05}\0").as_bytes());
            tree.extend_from_slice(&[0; 20]);
        }
        assert!(tree_entry(&tree, "missing", 40, true)
            .err()
            .unwrap()
            .to_string()
            .contains("entry limit"));
        assert!(path(&vec!["a"; MAX_COMPONENTS].join("/")).is_ok());
        assert!(path(&vec!["a"; MAX_COMPONENTS + 1].join("/")).is_err());
        let nested = "[".repeat(150) + "0" + &"]".repeat(150);
        assert!(parse(nested.as_bytes())
            .err()
            .unwrap()
            .to_string()
            .contains("recursion limit"));
    }

    #[test]
    fn typed_contract_roundtrip_and_local_references() {
        let mut v = example();
        v["evidence_refs"] = serde_json::json!([
            {"kind":"repository_file","id":"baseline","commit":"a".repeat(40),"path":"evidence/baseline.json"},
            {"kind":"journal_event","id":"observation","event_id":"e16d43b4-2230-47cb-911b-f20c9d187e22"}
        ]);
        v["supersedes"] = serde_json::json!({"commit":"b".repeat(40),"path":"tasks/previous.json"});
        let c = parse(&serde_json::to_vec(&v).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(c).unwrap(), v);
    }

    #[test]
    fn duplicate_keys_are_rejected_at_every_nesting_level() {
        for (old, new) in [
            ("\"schema\": 1", "\"schema\": 1, \"schema\": 1"),
            (
                "\"base\": \"selected_contract_commit\"",
                "\"base\": \"selected_contract_commit\", \"base\": \"selected_contract_commit\"",
            ),
            ("\"id\": \"tests\"", "\"id\": \"tests\", \"id\": \"tests\""),
            ("\"schema\": 1", "\"schema\": 1, \"\\u0073chema\": 1"),
        ] {
            let bytes = EXAMPLE.replacen(old, new, 1);
            assert_ne!(bytes, EXAMPLE);
            let error = parse(bytes.as_bytes()).err().unwrap().to_string();
            assert!(error.contains("duplicate JSON key"), "{error}");
        }
    }

    #[test]
    fn required_unknown_and_invalid_fields_are_rejected() {
        let v = example();
        let mut hostile = v.clone();
        hostile
            .as_object_mut()
            .unwrap()
            .insert("\u{1b}]52;clipboard\u{7}".into(), true.into());
        let error = parse(&serde_json::to_vec(&hostile).unwrap())
            .err()
            .unwrap()
            .to_string();
        assert!(!error.contains('\u{1b}') && !error.contains('\u{7}'));
        for key in v.as_object().unwrap().keys() {
            let mut changed = v.clone();
            changed.as_object_mut().unwrap().remove(key);
            assert!(!valid(&changed), "missing {key}");
        }
        for pointer in [
            "",
            "/source",
            "/prerequisites",
            "/outputs/0",
            "/outputs/1",
            "/checks/0",
            "/acceptance/0",
            "/requested_scope",
            "/continuation",
        ] {
            let mut changed = v.clone();
            changed
                .pointer_mut(pointer)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .insert("unknown".into(), true.into());
            assert!(!valid(&changed), "unknown at {pointer}");
        }
        for (pointer, value) in [
            ("/schema", serde_json::json!(2)),
            ("/schema", serde_json::json!(1.0)),
            ("/schema", serde_json::json!("1")),
            ("/objective", Value::Null),
            ("/objective", serde_json::json!(" ")),
            ("/inputs", serde_json::json!("input.txt")),
            ("/checks/0/recipe", serde_json::json!("sh -c arbitrary")),
            ("/checks/0/expected_exit", serde_json::json!(1)),
            ("/source/base", serde_json::json!("HEAD")),
            ("/source/require_clean_start", serde_json::json!(false)),
            (
                "/requested_scope/operations/0",
                serde_json::json!("execute_shell"),
            ),
        ] {
            let mut changed = v.clone();
            *changed.pointer_mut(pointer).unwrap() = value;
            assert!(!valid(&changed), "invalid {pointer}");
        }
    }

    #[test]
    fn identities_references_and_scope_consistency_are_checked() {
        for uuid in [
            "not-a-uuid",
            "C9B083D0-233E-4E36-BBC6-D74188140458",
            "c9b083d0233e4e36bbc6d74188140458",
            "00000000-0000-0000-0000-000000000000",
        ] {
            let mut v = example();
            v["project_id"] = uuid.into();
            assert!(!valid(&v));
            let mut v = example();
            v["task_id"] = uuid.into();
            assert!(!valid(&v));
        }
        for (pointer, value) in [
            ("/checks/0/id", serde_json::json!("implementation")),
            ("/acceptance/0/check_refs/0", serde_json::json!("missing")),
            ("/acceptance/0/output_refs/0", serde_json::json!("missing")),
            ("/outputs/0/path", serde_json::json!("outside.txt")),
            (
                "/outputs/1/path",
                serde_json::json!("target-other/result.txt"),
            ),
            ("/inputs", serde_json::json!(["input.txt", "input.txt"])),
            (
                "/requested_scope/operations",
                serde_json::json!(["read_project", "read_project"]),
            ),
        ] {
            let mut v = example();
            *v.pointer_mut(pointer).unwrap() = value;
            assert!(!valid(&v), "{pointer}");
        }
        for reference in [
            serde_json::json!({"kind":"url","id":"external","url":"https://example.invalid"}),
            serde_json::json!({"kind":"repository_file","id":"external","commit":"HEAD","path":"evidence.json"}),
            serde_json::json!({"kind":"repository_file","id":"external","commit":"a".repeat(40),"path":"../evidence.json"}),
            serde_json::json!({"kind":"journal_event","id":"external","event_id":"invalid"}),
            serde_json::json!({"kind":"journal_event","id":"tests","event_id":"e16d43b4-2230-47cb-911b-f20c9d187e22"}),
            serde_json::json!({"kind":"journal_event","id":"external","event_id":"e16d43b4-2230-47cb-911b-f20c9d187e22","url":"ignored?"}),
        ] {
            let mut v = example();
            v["evidence_refs"] = serde_json::json!([reference]);
            assert!(!valid(&v));
        }
        let mut v = example();
        v["supersedes"] =
            serde_json::json!({"commit":"a".repeat(40),"path":"previous.json","unknown":true});
        assert!(!valid(&v));
    }

    #[test]
    fn document_string_collection_and_portable_path_limits() {
        let mut padded = EXAMPLE.as_bytes().to_vec();
        padded.resize(MAX_BYTES, b' ');
        assert!(parse(&padded).is_ok());
        padded.push(b' ');
        assert!(parse(&padded).is_err());
        assert!(parse(&vec![b' '; MAX_BYTES + 1]).is_err());
        let mut v = example();
        v["objective"] = "x".repeat(MAX_STRING).into();
        v["continuation"]["steps"] = serde_json::json!(vec!["step"; MAX_ITEMS]);
        assert!(valid(&v));
        let mut v = example();
        v["objective"] = "x".repeat(MAX_STRING + 1).into();
        assert!(!valid(&v));
        let mut v = example();
        v["continuation"]["steps"] = serde_json::json!(vec!["step"; MAX_ITEMS + 1]);
        assert!(!valid(&v));
        for p in [
            "",
            "/tmp/task.json",
            "../task.json",
            "a/../task.json",
            "a/./task.json",
            "a//task.json",
            "a/",
            "C:/task.json",
            "a\\task.json",
            ":(glob)*",
            ".git/config",
            "a/.HANDOFF/journal.sqlite3",
            "https://example.invalid/task.json",
        ] {
            assert!(path(p).is_err(), "{p}");
        }
        assert!(path(&"a".repeat(256)).is_err());
        assert!(path(&vec!["a".repeat(255); 5].join("/")).is_err());
        assert!(path("tasks/fixture-v1.json").is_ok());
    }
}
