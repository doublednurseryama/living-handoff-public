//! C5-A portable documentation view (schema v1). Read-only and opt-in.
//!
//! The manifest selects fields from a fixed catalog. Mandatory safety fields are
//! always present. Values are leaves extracted from the single C4 state v1
//! evaluation; this module never re-evaluates continuation state. Output goes
//! to stdout only. Diagnostics never echo private binding values or journal text.
use crate::Result;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Component, Path},
};
use uuid::Uuid;

pub(crate) const BEGIN: &str = "<!-- lh:portable v1 begin -->";
pub(crate) const END: &str = "<!-- lh:portable v1 end -->";
const MANIFEST_MAX: u64 = 65_536;
const BINDING_MAX: u64 = 4_096;
const FREE_TEXT_MAX: usize = 512;
const PATH_MAX: usize = 255;
const PATH_COMPONENTS_MAX: usize = 16;
const LABEL_MAX: usize = 64;
/// Fixed private binding location under the ignored journal directory.
pub(crate) const BINDING_PATH: &str = ".handoff/portable-binding.json";

fn fail(code: &str, message: &str) -> Box<dyn std::error::Error> {
    format!("{code}: {message}").into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Mandatory,
    FreeText,
}

/// The complete v1 catalog. A manifest cannot add entries.
const CATALOG: &[(&str, Class)] = &[
    ("identity", Class::Mandatory),
    ("source_observation", Class::Mandatory),
    ("lifecycle", Class::Mandatory),
    ("blockers", Class::Mandatory),
    ("execution_tracking", Class::Mandatory),
    ("evidence_applicability", Class::Mandatory),
    ("journal_integrity", Class::Mandatory),
    ("unknowns", Class::Mandatory),
    ("permission_limits", Class::Mandatory),
    ("task", Class::FreeText),
    ("next_action", Class::FreeText),
    ("checkpoint_note", Class::FreeText),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Audience {
    Repository,
    Public,
}

impl Audience {
    fn label(self) -> &'static str {
        match self {
            Self::Repository => "repository",
            Self::Public => "public",
        }
    }
}

pub(crate) struct Manifest {
    pub(crate) project_id: String,
    project_label: String,
    audience: Audience,
    free_text: Vec<&'static str>,
    markdown: String,
    snapshot: String,
    digest: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    portable_manifest: u32,
    project_id: String,
    project_label: String,
    audience: String,
    fields: Vec<String>,
    output: RawOutput,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOutput {
    markdown: String,
    snapshot: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBinding {
    portable_binding: u32,
    project_id: String,
    journal_init_id: String,
}

fn canonical_uuid(value: &str) -> bool {
    Uuid::parse_str(value).is_ok_and(|parsed| !parsed.is_nil() && parsed.to_string() == value)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Reads at most `max + 1` bytes of a file the caller has already checked.
fn read_bounded(path: &Path, max: u64) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(max + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// A repository-relative path made only of normal components, outside private
/// and Git metadata directories, with no symlink along any existing prefix.
fn safe_relative(root: &Path, value: &str, extension: &str) -> Result<()> {
    let bad = || {
        fail(
            "PORTABLE_OUTPUT_PATH_UNSAFE",
            "output paths must be safe repository-relative paths",
        )
    };
    if value.is_empty()
        || value.len() > PATH_MAX
        || value.starts_with('/')
        || value.ends_with('/')
        || !value.ends_with(extension)
        || value.bytes().any(|b| b == b'\\' || b < 0x20 || b == 0x7f)
    {
        return Err(bad());
    }
    let parts: Vec<&str> = value.split('/').collect();
    if parts.len() > PATH_COMPONENTS_MAX || !parts.iter().all(|p| portable_component(p)) {
        return Err(bad());
    }
    let relative = Path::new(value);
    if !relative
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(bad());
    }
    let mut current = root.to_path_buf();
    for part in &parts {
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(meta) if meta.file_type().is_symlink() => return Err(bad()),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(_) => return Err(bad()),
        }
    }
    if let Ok(meta) = fs::symlink_metadata(&current) {
        if current == root.join(relative) && !meta.is_file() {
            return Err(bad());
        }
    }
    Ok(())
}

/// One path component valid identically on Unix and Windows: no traversal,
/// private directory, drive or stream separator, Windows-reserved character or
/// device name, and no trailing dot or space.
fn portable_component(part: &str) -> bool {
    const RESERVED: &[&str] = &[
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let stem = part.split('.').next().unwrap_or("").trim_end();
    !part.is_empty()
        && !matches!(part, "." | "..")
        // Case-insensitive, as in task_contract.rs: on case-insensitive file
        // systems `.GIT` and `.Handoff` name the private directories.
        && !part.eq_ignore_ascii_case(".git")
        && !part.eq_ignore_ascii_case(".handoff")
        && !part.ends_with('.')
        && !part.ends_with(' ')
        && part.is_ascii()
        && !part.bytes().any(|b| {
            b < 0x20
                || matches!(
                    b,
                    0x7f | b'\\' | b':' | b'<' | b'>' | b'"' | b'|' | b'?' | b'*'
                )
        })
        && !RESERVED.iter().any(|r| r.eq_ignore_ascii_case(stem))
}

fn label_ok(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= LABEL_MAX
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'.' | b'_' | b'-'))
        && !value.starts_with(' ')
        && !value.ends_with(' ')
}

/// Loads the manifest as recorded in the subject commit. The working-tree file
/// must exist at a safe path inside the repository and be tracked at
/// `subject_commit`; its committed blob bytes (not working-tree bytes, which Git
/// filters may alter per platform) are digested and parsed.
pub(crate) fn load_manifest(root: &Path, path: &Path, subject_commit: &str) -> Result<Manifest> {
    let path_error = || {
        fail(
            "PORTABLE_MANIFEST_PATH",
            "manifest must be a regular file inside the repository, outside .handoff and .git",
        )
    };
    let meta = fs::symlink_metadata(path).map_err(|_| path_error())?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(path_error());
    }
    let canonical = path.canonicalize().map_err(|_| path_error())?;
    let relative = canonical.strip_prefix(root).map_err(|_| path_error())?;
    let mut parts = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(name) => match name.to_str() {
                Some(part) if portable_component(part) => parts.push(part),
                _ => return Err(path_error()),
            },
            _ => return Err(path_error()),
        }
    }
    if parts.is_empty() || parts.len() > PATH_COMPONENTS_MAX {
        return Err(path_error());
    }
    if meta.len() > MANIFEST_MAX {
        return Err(fail("PORTABLE_MANIFEST_INVALID", "manifest exceeds 64 KiB"));
    }
    let bytes = crate::task_contract::subject_blob(root, subject_commit, &parts.join("/"))
        .map_err(|_| {
            fail(
                "PORTABLE_MANIFEST_NOT_IN_SUBJECT",
                "manifest must be a tracked regular file in the subject commit (ignored or untracked manifests are refused)",
            )
        })?;
    if bytes.len() as u64 > MANIFEST_MAX {
        return Err(fail("PORTABLE_MANIFEST_INVALID", "manifest exceeds 64 KiB"));
    }
    let digest = hex(&Sha256::digest(&bytes));
    // Parser messages can quote input values; report only the position.
    let unique = crate::task_contract::unique_json(&bytes).map_err(|e| {
        fail(
            "PORTABLE_MANIFEST_INVALID",
            &format!(
                "manifest is not bounded JSON with unique keys (line {}, column {})",
                e.line(),
                e.column()
            ),
        )
    })?;
    let raw: RawManifest = serde_json::from_value(unique).map_err(|_| {
        fail(
            "PORTABLE_MANIFEST_INVALID",
            "manifest fields do not match portable_manifest v1 (names, types or unknown fields)",
        )
    })?;
    if raw.portable_manifest != 1 {
        return Err(fail(
            "PORTABLE_MANIFEST_INVALID",
            "unsupported portable_manifest version",
        ));
    }
    if !canonical_uuid(&raw.project_id) {
        return Err(fail(
            "PORTABLE_MANIFEST_INVALID",
            "project_id must be a canonical non-nil UUID",
        ));
    }
    if !label_ok(&raw.project_label) {
        return Err(fail(
            "PORTABLE_MANIFEST_INVALID",
            "project_label must be 1-64 ASCII letters, digits, spaces, '.', '_' or '-'",
        ));
    }
    let audience = match raw.audience.as_str() {
        "repository" => Audience::Repository,
        "public" => Audience::Public,
        _ => {
            return Err(fail(
                "PORTABLE_MANIFEST_INVALID",
                "audience must be repository or public",
            ))
        }
    };
    let mut seen: Vec<&'static str> = Vec::new();
    for name in &raw.fields {
        let Some(&(entry, class)) = CATALOG.iter().find(|(n, _)| n == name) else {
            return Err(fail(
                "PORTABLE_FIELD_UNKNOWN",
                "manifest selects a field outside the v1 catalog",
            ));
        };
        if seen.contains(&entry) {
            return Err(fail(
                "PORTABLE_MANIFEST_INVALID",
                "duplicate field selection",
            ));
        }
        if class == Class::FreeText && audience == Audience::Public {
            return Err(fail(
                "PORTABLE_FIELD_NOT_PERMITTED",
                "public audience cannot select journal free text",
            ));
        }
        seen.push(entry);
    }
    let free_text = CATALOG
        .iter()
        .filter(|(n, c)| *c == Class::FreeText && seen.contains(n))
        .map(|(n, _)| *n)
        .collect();
    safe_relative(root, &raw.output.markdown, ".md")?;
    safe_relative(root, &raw.output.snapshot, ".json")?;
    if raw.output.markdown == raw.output.snapshot {
        return Err(fail(
            "PORTABLE_OUTPUT_PATH_UNSAFE",
            "markdown and snapshot outputs must differ",
        ));
    }
    Ok(Manifest {
        project_id: raw.project_id,
        project_label: raw.project_label,
        audience,
        free_text,
        markdown: raw.output.markdown,
        snapshot: raw.output.snapshot,
        digest,
    })
}

/// Validates the private local association between the manifest project and
/// this journal. Association is not authentication or authority.
pub(crate) fn check_binding(root: &Path, manifest: &Manifest, journal_init_id: &str) -> Result<()> {
    let path = root.join(BINDING_PATH);
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(fail(
                "PORTABLE_BINDING_MISSING",
                "no private portable binding for this journal",
            ))
        }
        Err(_) => {
            return Err(fail(
                "PORTABLE_BINDING_INVALID",
                "private binding is unreadable",
            ))
        }
    };
    let invalid = || {
        fail(
            "PORTABLE_BINDING_INVALID",
            "private binding is malformed or unsafe",
        )
    };
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(invalid());
    }
    let bytes = read_bounded(&path, BINDING_MAX).map_err(|_| invalid())?;
    if bytes.len() as u64 > BINDING_MAX {
        return Err(invalid());
    }
    // Parser messages are discarded: they could quote private values.
    let unique = crate::task_contract::unique_json(&bytes).map_err(|_| invalid())?;
    let raw: RawBinding = serde_json::from_value(unique).map_err(|_| invalid())?;
    if raw.portable_binding != 1
        || !canonical_uuid(&raw.project_id)
        || !canonical_uuid(&raw.journal_init_id)
    {
        return Err(invalid());
    }
    if raw.project_id != manifest.project_id || raw.journal_init_id != journal_init_id {
        return Err(fail(
            "PORTABLE_BINDING_MISMATCH",
            "private binding does not match the manifest project and this journal",
        ));
    }
    Ok(())
}

/// Journal free text available for explicit opt-in. Never included by default.
pub(crate) struct FreeText<'a> {
    pub(crate) task: Option<&'a str>,
    pub(crate) next_action: &'a str,
    pub(crate) checkpoint_note: &'a str,
}

fn shape() -> Box<dyn std::error::Error> {
    fail(
        "PORTABLE_STATE_SHAPE",
        "unexpected state v1 shape; refusing to project",
    )
}

fn text<'a>(value: &'a Value, allowed: &[&str]) -> Result<&'a str> {
    match value.as_str() {
        Some(s) if allowed.is_empty() || allowed.contains(&s) => Ok(s),
        _ => Err(shape()),
    }
}

fn commit(value: &Value) -> Result<String> {
    let s = value.as_str().ok_or_else(shape)?;
    if matches!(s.len(), 40 | 64) && s.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(s.to_owned())
    } else {
        Err(shape())
    }
}

fn boolean(value: &Value) -> Result<bool> {
    value.as_bool().ok_or_else(shape)
}

fn optional_text(value: &Value, allowed: &[&str]) -> Result<Value> {
    if value.is_null() {
        Ok(Value::Null)
    } else {
        Ok(json!(text(value, allowed)?))
    }
}

const BLOCKERS: &[&str] = &[
    "REVISION_CHANGED",
    "DIRTY_WORKTREE",
    "PROJECT_PARKED",
    "NO_NEXT_ACTION",
    "EXECUTION_PENDING",
];
const APPLICABILITY: &[&str] = &["observed_revision", "historical", "unknown"];
const REASONS: &[&str] = &[
    "source_endpoints_changed",
    "dirty_observed_revision",
    "source_changed_during_check",
    "dirty_evidence_revision",
    "no_recorded_outcome",
];

fn free(value: &str) -> Value {
    if value.len() > FREE_TEXT_MAX {
        json!({"omitted": "over_limit", "bytes": value.len()})
    } else {
        json!({"text": value})
    }
}

/// Builds the v1 snapshot from leaves of one state v1 value. `state` must be the
/// output of `state_view::project` for a clean, stable observation.
pub(crate) fn snapshot(manifest: &Manifest, state: &Value, notes: &FreeText<'_>) -> Result<Value> {
    let observed = &state["observed"];
    let subject = commit(&observed["commit"])?;
    if boolean(&observed["dirty"])?
        || text(
            &state["source_observation"]["status"],
            &["matching_endpoints"],
        )? != "matching_endpoints"
    {
        return Err(shape());
    }
    let anchor = &state["source_checkpoint"];
    let anchor_commit = commit(&anchor["commit"])?;
    let anchor_dirty = boolean(&anchor["dirty"])?;
    let lifecycle = text(
        &state["lifecycle"]["kind"],
        &["init", "start", "checkpoint", "park", "resume"],
    )?;
    let blockers = state["blockers"]
        .as_array()
        .ok_or_else(shape)?
        .iter()
        .map(|b| {
            Ok(json!({
                "code": text(&b["code"], BLOCKERS)?,
                "suggestion": text(&b["suggestion"], &[])?,
            }))
        })
        .collect::<Result<Vec<_>>>()?;
    let integrity = &state["integrity"];
    let tracked = text(&integrity["intent_tracking"], &["untracked", "tracked"])?;
    let execution_tracking = match (tracked, state["pending_intent"].is_null()) {
        ("untracked", true) => "untracked",
        ("tracked", true) => "clear",
        ("tracked", false) => "pending_unknown",
        _ => return Err(shape()),
    };
    let chain = match &integrity["chain"] {
        Value::Null => json!({"state": "absent"}),
        Value::Object(chain) => {
            let legacy = chain
                .get("unchained_legacy_events")
                .and_then(Value::as_u64)
                .ok_or_else(shape)?;
            let started = !chain.get("chained_from_seq").ok_or_else(shape)?.is_null();
            json!({"state": if started { "present" } else { "not_started" }, "unchained_legacy_events": legacy})
        }
        _ => return Err(shape()),
    };
    // Task-check evidence declares the contract's project. Evidence for any other
    // project is never presented as local; only its count is kept. Blockers come
    // from the state evaluation unchanged, so a pending intent still blocks.
    let mut other_project_omitted = 0u64;
    let mut evidence = Vec::new();
    for e in state["evidence"].as_array().ok_or_else(shape)? {
        let (kind, evidence_commit) = if e.get("intent_id").is_some() {
            let declared = text(&e["check"]["project_id"], &[])?;
            if !canonical_uuid(declared) {
                return Err(shape());
            }
            if declared != manifest.project_id {
                other_project_omitted += 1;
                continue;
            }
            ("task_check", commit(&e["revision"]["commit"])?)
        } else {
            ("fixed_check", commit(&e["commit"])?)
        };
        evidence.push((kind, evidence_commit, e));
    }
    let evidence = evidence
        .into_iter()
        .map(|(kind, evidence_commit, e)| {
            let success = match &e["effective_success"] {
                Value::Null => Value::Null,
                v => json!(boolean(v)?),
            };
            Ok(json!({
                "kind": kind,
                "commit": evidence_commit,
                "effective_success": success,
                "applicability": text(&e["applicability"], APPLICABILITY)?,
                "applicability_reason": optional_text(&e["applicability_reason"], REASONS)?,
            }))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut limits: Vec<Value> = vec![
        json!("This view grants no permission to execute, merge, publish, resume or release."),
        json!("Project association is a private local binding, not authentication."),
    ];
    for limit in state["limitations"].as_array().ok_or_else(shape)? {
        limits.push(json!(text(limit, &[])?));
    }
    let mut selected = Map::new();
    for name in &manifest.free_text {
        let value = match *name {
            "task" => notes.task.map(free).unwrap_or(json!({"absent": true})),
            "next_action" => free(notes.next_action),
            "checkpoint_note" => free(notes.checkpoint_note),
            _ => return Err(shape()),
        };
        selected.insert((*name).into(), value);
    }
    Ok(json!({
        "portable_view": 1,
        "audience": manifest.audience.label(),
        "manifest_digest": {"algorithm": "sha256", "value": manifest.digest},
        "identity": {"project_id": manifest.project_id, "project_label": manifest.project_label},
        "source_observation": {
            "subject_commit": subject,
            "subject_dirty": false,
            "stability": "matching_endpoints",
            "anchor_commit": anchor_commit,
            "anchor_dirty": anchor_dirty,
            "reconciled": anchor_commit == subject,
        },
        "lifecycle": lifecycle,
        "blockers": blockers,
        "execution_tracking": execution_tracking,
        "evidence_applicability": evidence,
        "evidence_other_project_omitted": other_project_omitted,
        "journal_integrity": {
            "journal_format": state["integrity"]["journal_format"].as_u64().filter(|f| matches!(f, 1 | 2)).ok_or_else(shape)?,
            "structure": text(&integrity["structure"], &["verified"])?,
            "authenticity": text(&integrity["authenticity"], &["unknown"])?,
            "chain": chain,
            "writer_guard_installed": boolean(&integrity["writer_guard_installed"])?,
        },
        "unknowns": {
            "basic_continuation": text(&state["basic_continuation"], &["verified", "blocked", "unknown"])?,
            "execution_readiness": text(&state["execution_readiness"], &["unknown", "blocked"])?,
            "authorization": text(&state["authorization"], &["unknown"])?,
        },
        "permission_limits": limits,
        "selected_free_text": selected,
    }))
}

/// JSON string with non-printable-ASCII characters and `<`, `>`, `&` escaped,
/// rendered inside an indented code block: free text cannot form markers,
/// HTML or terminal controls.
fn inert(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ' '..='~' if !matches!(c, '<' | '>' | '&') => out.push(c),
            _ => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
        }
    }
    out.push('"');
    out
}

fn yes(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}

/// Renders the Markdown region from the snapshot alone.
pub(crate) fn region(snapshot: &Value) -> Result<String> {
    let s = snapshot;
    let src = &s["source_observation"];
    let digest = hex(&Sha256::digest(serde_json::to_vec(s)?));
    let mut out = format!("{BEGIN}\n## Current state (generated)\n\nGenerated by `handoff docs --portable` (portable view v1, audience {}). Do not edit between the markers. This view grants no permission.\n\n", text(&s["audience"], &["repository", "public"])?);
    out.push_str(&format!(
        "- Project: {} (`{}`)\n",
        text(&s["identity"]["project_label"], &[])?,
        text(&s["identity"]["project_id"], &[])?
    ));
    out.push_str(&format!(
        "- Subject revision: `{}` (clean)\n",
        text(&src["subject_commit"], &[])?
    ));
    out.push_str(&format!(
        "- Source checkpoint: `{}` (dirty: {}) · reconciled: {}\n",
        text(&src["anchor_commit"], &[])?,
        yes(boolean(&src["anchor_dirty"])?),
        yes(boolean(&src["reconciled"])?)
    ));
    out.push_str(&format!("- Lifecycle: {}\n", text(&s["lifecycle"], &[])?));
    out.push_str(&format!(
        "- Execution tracking: {}\n",
        text(&s["execution_tracking"], &[])?
    ));
    let u = &s["unknowns"];
    out.push_str(&format!(
        "- Basic continuation: {} · execution readiness: {} · authorization: {}\n",
        text(&u["basic_continuation"], &[])?,
        text(&u["execution_readiness"], &[])?,
        text(&u["authorization"], &[])?
    ));
    let j = &s["journal_integrity"];
    out.push_str(&format!(
        "- Journal: format {} · structure {} · authenticity {} · chain {} · legacy unchained events {} · writer guard installed {}\n\n",
        j["journal_format"].as_u64().ok_or_else(shape)?,
        text(&j["structure"], &[])?,
        text(&j["authenticity"], &[])?,
        text(&j["chain"]["state"], &[])?,
        j["chain"]["unchained_legacy_events"]
            .as_u64()
            .map_or_else(|| "not applicable".to_owned(), |n| n.to_string()),
        yes(boolean(&j["writer_guard_installed"])?)
    ));
    out.push_str("### Blockers\n\n");
    let blockers = s["blockers"].as_array().ok_or_else(shape)?;
    if blockers.is_empty() {
        out.push_str("None recorded by the state evaluation.\n\n");
    } else {
        for b in blockers {
            out.push_str(&format!(
                "- `{}` — {}\n",
                text(&b["code"], &[])?,
                text(&b["suggestion"], &[])?
            ));
        }
        out.push('\n');
    }
    out.push_str("### Evidence applicability\n\n");
    let omitted = s["evidence_other_project_omitted"]
        .as_u64()
        .ok_or_else(shape)?;
    if omitted > 0 {
        out.push_str(&format!("{omitted} task-check record(s) declaring another project omitted; not local evidence.\n\n"));
    }
    let evidence = s["evidence_applicability"].as_array().ok_or_else(shape)?;
    if evidence.is_empty() {
        out.push_str("No recorded evidence in the window.\n\n");
    } else {
        out.push_str("| Kind | Commit | Effective success | Applicability | Reason |\n| --- | --- | --- | --- | --- |\n");
        for e in evidence {
            let success = match &e["effective_success"] {
                Value::Bool(b) => yes(*b),
                _ => "unknown",
            };
            let reason = e["applicability_reason"].as_str().unwrap_or("—");
            out.push_str(&format!(
                "| {} | `{}` | {} | {} | {} |\n",
                text(&e["kind"], &[])?,
                text(&e["commit"], &[])?,
                success,
                text(&e["applicability"], &[])?,
                reason
            ));
        }
        out.push('\n');
    }
    let selected = s["selected_free_text"].as_object().ok_or_else(shape)?;
    if !selected.is_empty() {
        out.push_str("### Selected journal text (inert, unverified)\n\n");
        for (name, value) in selected {
            out.push_str(&format!("- {name}:\n\n"));
            if let Some(t) = value["text"].as_str() {
                out.push_str(&format!("      {}\n\n", inert(t)));
            } else if let Some(bytes) = value["bytes"].as_u64() {
                out.push_str(&format!("      (omitted: over limit, {bytes} bytes)\n\n"));
            } else {
                out.push_str("      (absent)\n\n");
            }
        }
    }
    out.push_str("### Limits\n\n");
    for limit in s["permission_limits"].as_array().ok_or_else(shape)? {
        out.push_str(&format!("- {}\n", text(limit, &[])?));
    }
    out.push_str(&format!("\nSnapshot sha256: `{digest}`\n{END}\n"));
    Ok(out)
}

/// Single versioned stdout envelope.
pub(crate) fn envelope(manifest: &Manifest, snapshot: Value) -> Result<Value> {
    let markdown = region(&snapshot)?;
    Ok(json!({
        "portable_output": 1,
        "targets": {"markdown": manifest.markdown, "snapshot": manifest.snapshot},
        "snapshot": snapshot,
        "markdown_region": markdown,
    }))
}

/// Serializes the envelope with every non-ASCII character escaped. Structure
/// and keys are ASCII, so this changes only string contents and keeps bidi or
/// other invisible characters out of terminals.
pub(crate) fn render_envelope(envelope: &Value) -> Result<String> {
    let pretty = serde_json::to_string_pretty(envelope)?;
    let mut out = String::with_capacity(pretty.len() + 1);
    for c in pretty.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out.push('\n');
    Ok(out)
}
